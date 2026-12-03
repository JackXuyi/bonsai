//! Schema, open/migrate, SCHEMA_VERSION (memory/db split).
//!
//! Plans: docs/zh/plan-memory.md §3–§4 and schema changelog on SCHEMA_VERSION.

use rusqlite::{params, Connection};

use crate::memory::clock;

/// SCHEMA_VERSION = 28（2026-12-03）：`sessions.run_mode`（ask|plan|do，
/// plan-task-delivery M1）；`tool_preset` 由其派生同步。
/// SCHEMA_VERSION = 27（2026-12-02）：`mcp_servers.market_id` / `market_version`
/// （plan-capability-market/v1）。
/// SCHEMA_VERSION = 26（2026-12-02）：`sessions.digest_secondary_upto`
/// （plan-memory-layers M2：C2 防抖水位）。
/// SCHEMA_VERSION = 25（2026-12-01）：会话工具预设 `sessions.tool_preset`
/// （plan-agent-seams M5，只收窄）。
/// SCHEMA_VERSION = 24（2026-12-01）：`model_log` + `sessions.workspace`
/// （plan-agent-seams M1/M2）。模型可见历史不进 events。
/// SCHEMA_VERSION = 23（2026-12-01）：会话统计 TTFT 分母 `turn_trace.ttft_steps`
/// + `idx_turn_trace_session(session_id, id)`。平均 = Σttft_ms / Σttft_steps；
/// 旧行 `ttft_steps` 为空且 `ttft_ms` 非空时按 1 计。
/// SCHEMA_VERSION = 22（2026-11-30）：会话统计 P1（docs/zh/plan-session-stats/v1）——
/// `turn_trace` 补 completion / cache / ttft / decode 列；接通 v15 `prompt_tokens_*` 写入。
/// SCHEMA_VERSION = 21（2026-11-24）：P4-4 能力线（docs/zh/plan-ability-line/v1）——
/// `ability` / `ability_progress` / `ability_log`；`tasks.finished_at` 供日证据重算。
/// SCHEMA_VERSION = 20（2026-11-24）：Autonomy Phase 3
/// （docs/zh/plan-autonomy-phase3/v1）——
/// `tasks` 恢复列（resume_cursor / safe_checkpoint / interrupt_kind）；
/// `tool_calls.idempotency_key`；统一 `jobs` 常驻任务表（P3-5）。
/// SCHEMA_VERSION = 19（2026-11-24）：Intelligence Phase 2 I3
/// （docs/zh/plan-intelligence-phase2/v1）——
/// `memory_evidence.independence_group`：同会话重复提及不无限 bump 置信度。
/// SCHEMA_VERSION = 18（2026-11-24）：Reliability Phase 1
/// （docs/zh/plan-reliability-phase1/v1）——
/// `memory_evidence`（派生记忆统一溯源）+ `proactive_daily_usage`（主动搭话
/// 本地日配额）。Forget Session/Event 经 evidence 级联；无源历史 preference
/// 不假装已溯源。
/// SCHEMA_VERSION = 17（2026-11-24）：失败观测列（docs/zh/plan-retry.md §6）——
/// turn_trace 加 `error_kind`（这一轮为什么失败，可 GROUP BY 出失败分布）
/// 与 `attempts`（重试了几次，含成功前的失败次数）；consolidate_runs 加
/// `error`（夜间作业失败原因，status='error' 从此有话可说）。
/// settings 新 key `job_backoff:*` 存退避状态，不建表。
/// SCHEMA_VERSION = 16（2026-11-23）：检索索引（S2，见 `memory/index.rs`）——
/// `search_docs`（自建 2-gram 的检索文档）+ `search_fts`（FTS5 unicode61，
/// 外部内容指向 search_docs）+ `search_sync`（增量水位线）+ 源表删除级联
/// 触发器。**不用 trigram**：实测对 2 字中文零命中，而中文检索单位就是 2 字词。
///
/// SCHEMA_VERSION = 15（2026-11-23）：上下文管理（docs/zh/plan-context.md §5）——
/// `sessions`（会话索引：标题/时间/归档/摘要指针）+ `events(session_id,id)`
/// 索引（多会话后每个会话都要查，从「可有可无」变成「必须有」）+
/// `turn_trace` 三列观测（估算/实际 prompt tokens、被丢弃轮数）+
/// `tasks.session_id`（遗忘按会话级联时用来定位任务行）。
///
/// SCHEMA_VERSION = 14（2026-11-23）：规划能力（docs/zh/plan-planning.md §4）——
/// `tasks` 增四列：`plan_json`（结构化计划 JSON）、`plan_mode`（none/planned）、
/// `cancel_reason`（user/budget）、`confirm_mode`（auto/manual，D1 默认 auto 直放）。
/// 不新建 plans/plan_steps 表——步骤明细仍由 tool_calls.task_id 承载，
/// 进度状态只存 plan_json + 从 tool_calls 派生，不双写。
///
/// SCHEMA_VERSION = 13（2026-11-23）：用户画像（docs/zh/plan-user-profile.md §4）——
/// `user_profile`（身份 KV，key 白名单在 memory/profile.rs）+
/// `user_profile_history`（被覆盖/删除的旧值归档）。画像 ≠ 事实：facts 是
/// 事件性留痕，画像是可覆盖的身份快照，每轮固定注入 system prompt。
///
/// SCHEMA_VERSION = 12（2026-11-22）：任务卡外壳（plan-task-card v0.2 §8）——
/// `tasks` 表（一次云端工具循环一行）+ `tool_calls.task_id` 关联列。
/// 审计行不进 ACTIVITY_KINDS（自己陪自己防线的延伸）。
/// SCHEMA_VERSION = 11（2026-11-21）：trace_steps 补 user_text 列——当前
/// 输入作为 user message 传给模型（不在 system prompt 里），step 级 trace
/// 此前看不到它（turn 级 turn_trace.user_text 一直有）。
/// SCHEMA_VERSION = 10（2026-11-21）：turn_trace 补 user_text/reply_text 列。
/// 上一版 v9 build 已在旧库建过 turn_trace（无这两列），CREATE TABLE IF NOT
/// EXISTS 不会给已有表加列；v9→v9 不触发 migrate，INSERT 带 user_text 直接
/// 报 "table turn_trace has no column named user_text"。教训：改 SCHEMA 必
/// 须同时 bump 此版本号。
pub(crate) const SCHEMA_VERSION: i64 = 28;

/// 不进会话列表的保留 session id：主动搭话（bubble 照旧实时显示，但不占
/// 用户能切换的对话窗口）。sessions 里**永不建行**（plan-context D6）。
/// 唯一定义在这里，dialogue 侧以 `PROACTIVE_SESSION` 别名引用。
pub const PROACTIVE_SESSION_ID: &str = "proactive";

/// Test-only: materialise the full schema on a bare in-memory connection.
/// Other modules' tests build their own `Connection::open_in_memory()` and
/// need the schema without going through `open()` (which wants a path).
#[cfg(test)]
pub fn init_schema_for_test(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(SCHEMA)
}

/// Writer / migrator connection (plan-store-lock T1)：WAL + FK + busy_timeout。
/// `busy_timeout` 管跨连接文件锁（读池 vs 写者），不是进程内 Mutex 的替代。
pub fn open(path: &std::path::Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    apply_common_pragmas(&conn)?;
    migrate(&conn)?;
    Ok(conn)
}

/// 只读旁路连接（plan-store-lock T3）：同路径、同 pragma，另开 `query_only`，
/// **不**跑 migrate（migrate 只属于 writer）。
pub fn open_reader(path: &std::path::Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    apply_common_pragmas(&conn)?;
    // SQLite 3.8+：阻止这条连接上的写；误写在 API 层失败而非脏写。
    conn.pragma_update(None, "query_only", true)?;
    Ok(conn)
}

fn apply_common_pragmas(conn: &Connection) -> rusqlite::Result<()> {
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    // 5s：与 plan-store-lock §6.4 / A2 对齐。
    conn.busy_timeout(std::time::Duration::from_millis(5_000))?;
    Ok(())
}

/// Full schema for a fresh database (v2).
pub(crate) use super::schema_sql::SCHEMA;

pub(super) fn user_version(conn: &Connection) -> rusqlite::Result<i64> {
    conn.query_row("PRAGMA user_version", [], |r| r.get(0))
}

fn set_user_version(conn: &Connection, v: i64) -> rusqlite::Result<()> {
    conn.execute_batch(&format!("PRAGMA user_version = {v};"))
}

fn add_column_if_missing(
    conn: &Connection,
    table: &str,
    column: &str,
    decl: &str,
) -> rusqlite::Result<()> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let mut rows = stmt.query([])?;
    let mut table_exists = false;
    while let Some(row) = rows.next()? {
        table_exists = true;
        let name: String = row.get(1)?;
        if name == column {
            return Ok(());
        }
    }
    // 表还不存在（PRAGMA 对缺失表返回零行）：跳过。紧接着的 SCHEMA 会按最新
    // 定义把它建出来，列天然就在；硬 ALTER 只会报 "no such table"。
    if !table_exists {
        return Ok(());
    }
    conn.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {column} {decl};"))
}

/// Idempotent migrator. Handles:
/// - fresh DB → full current schema;
/// - v1 DB (scaffold-era, user_version 0 but tables exist) → in-place column
///   additions + audit table (plan §4, "v1 旧库打开 → 升级 → 旧数据无损");
/// - **stamped-but-incomplete DB** (user_version 已是最新但缺表) → 自愈。
///
/// 自愈这条是必须的：版本号只证明「迁移跑过」，不证明「表齐全」。2026-11-23
/// 真机上出现过 user_version=13 而 `user_profile` 不存在的库（建表帧随 WAL
/// 截断丢失，版本号已 checkpoint 落盘），旧实现的「版本够就 return」快路径
/// 把它永久卡死，前端报 `no such table: user_profile`。
pub(crate) fn migrate(conn: &Connection) -> rusqlite::Result<()> {
    let has_events: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'events'",
            [],
            |r| r.get::<_, i64>(0),
        )
        .map(|c| c > 0)?;

    if !has_events {
        conn.execute_batch(SCHEMA)?;
        // 新库：tool_calls 已含 idempotency_key，在此建索引。
        conn.execute_batch(
            "CREATE INDEX IF NOT EXISTS idx_tool_calls_idem ON tool_calls(idempotency_key);",
        )?;
        set_user_version(conn, SCHEMA_VERSION)?;
        return Ok(());
    }

    // 已有库：**先补列再跑 SCHEMA**——SCHEMA 末尾的 idx_events_unconsumed
    // 引用 events.consumed，v1 库里没这列时先建索引会直接报错。
    // 不看版本号决定要不要跑：版本号只证明「迁移跑过」，不证明「表齐全」，
    // 而两步都是幂等的（PRAGMA table_info 探测 / CREATE IF NOT EXISTS），
    // 每次打开跑一遍就是自愈本身，代价只是十几条元数据检查。
    add_column_if_missing(conn, "events", "role", "TEXT")?;
    add_column_if_missing(conn, "events", "session_id", "TEXT")?;
    add_column_if_missing(conn, "events", "consumed", "INTEGER NOT NULL DEFAULT 0")?;
    add_column_if_missing(conn, "facts", "confidence", "REAL NOT NULL DEFAULT 0.6")?;
    add_column_if_missing(conn, "facts", "importance", "INTEGER NOT NULL DEFAULT 3")?;
    add_column_if_missing(
        conn,
        "boundaries",
        "source_fact_id",
        "INTEGER REFERENCES facts(id)",
    )?;

    // IF NOT EXISTS 的 SCHEMA：补出所有缺失的表、索引（含 v13 的画像表），
    // 也顺手修好「版本号够但缺表」的死局。位置必须在下面的补列之前——
    // turn_trace/trace_steps 在 v7 库里还不存在，ALTER 会报 no such table。
    conn.execute_batch(SCHEMA)?;

    // v7 → v8: audit columns for the agent tool pipeline (spec-s2).
    add_column_if_missing(conn, "tool_calls", "params_summary", "TEXT")?;
    add_column_if_missing(conn, "tool_calls", "result_status", "TEXT")?;
    add_column_if_missing(conn, "tool_calls", "prompt_trace", "TEXT")?;
    add_column_if_missing(conn, "tool_calls", "remote", "INTEGER DEFAULT 0")?;
    // v9 trace tables + summary columns (spec-s8; additive on DBs that
    // already created the tables in an earlier v9 build).
    add_column_if_missing(conn, "turn_trace", "user_text", "TEXT")?;
    add_column_if_missing(conn, "turn_trace", "reply_text", "TEXT")?;
    // v11: step 级当前输入（user message 不在 system prompt 里，trace 盲点）
    add_column_if_missing(conn, "trace_steps", "user_text", "TEXT")?;
    // v12: 任务卡外壳（tasks 表由 SCHEMA 的 IF NOT EXISTS 建出）。
    add_column_if_missing(conn, "tool_calls", "task_id", "TEXT")?;
    // v14: 规划能力（docs/zh/plan-planning.md §4）。必须在 SCHEMA 之后——
    // v12 老库的 tasks 表已在 SCHEMA 补出但无新列；顺序颠倒会 no such table。
    add_column_if_missing(conn, "tasks", "plan_json", "TEXT")?;
    add_column_if_missing(conn, "tasks", "plan_mode", "TEXT NOT NULL DEFAULT 'none'")?;
    add_column_if_missing(conn, "tasks", "cancel_reason", "TEXT")?;
    add_column_if_missing(
        conn,
        "tasks",
        "confirm_mode",
        "TEXT NOT NULL DEFAULT 'auto'",
    )?;
    // v15: 上下文管理（docs/zh/plan-context.md §5）。sessions 表由 SCHEMA 的
    // IF NOT EXISTS 建出；这里只补列 + 回填 default 行。
    add_column_if_missing(conn, "tasks", "session_id", "TEXT")?;
    add_column_if_missing(conn, "turn_trace", "prompt_tokens_est", "INTEGER")?;
    add_column_if_missing(conn, "turn_trace", "prompt_tokens_actual", "INTEGER")?;
    add_column_if_missing(conn, "turn_trace", "dropped_turns", "INTEGER")?;
    // v17: 失败观测列（docs/zh/plan-retry.md §6）。改 SCHEMA 必须同时 bump
    // user_version——这条由 SCHEMA_VERSION=17 与 set_user_version_if_behind 共同保证。
    add_column_if_missing(conn, "turn_trace", "error_kind", "TEXT")?;
    add_column_if_missing(conn, "turn_trace", "attempts", "INTEGER")?;
    add_column_if_missing(conn, "consolidate_runs", "error", "TEXT")?;
    backfill_default_session(conn)?;
    // v18：evidence / 配额表由 SCHEMA IF NOT EXISTS 建出；这里只回填可追溯行。
    backfill_memory_evidence(conn)?;
    clear_stale_proactive_reserves(conn)?;
    // v19：independence_group 列（老表 CREATE IF NOT EXISTS 不会加列）。
    add_column_if_missing(conn, "memory_evidence", "independence_group", "TEXT")?;
    backfill_independence_groups(conn)?;
    // v20：Autonomy Phase 3 — 恢复列 / 幂等键；jobs 表由 SCHEMA IF NOT EXISTS 建出。
    add_column_if_missing(conn, "tasks", "resume_cursor", "INTEGER")?;
    add_column_if_missing(conn, "tasks", "safe_checkpoint", "TEXT")?;
    add_column_if_missing(conn, "tasks", "interrupt_kind", "TEXT")?;
    add_column_if_missing(conn, "tool_calls", "idempotency_key", "TEXT")?;
    // 索引必须在补列之后：老库 CREATE TABLE IF NOT EXISTS 不会加列，
    // 若索引写在 SCHEMA 里会先于 add_column 失败。
    conn.execute_batch(
        "CREATE INDEX IF NOT EXISTS idx_tool_calls_idem ON tool_calls(idempotency_key);",
    )?;
    // jobs 种子在 open 后由 `memory::job::seed_builtin_jobs` 调用（避免 schema↔job 循环依赖）。
    // v21：P4-4 能力线 — ability* 表由 SCHEMA IF NOT EXISTS 建出；补 finished_at。
    add_column_if_missing(conn, "tasks", "finished_at", "TEXT")?;
    // v22：会话统计 P1 — 回合级 usage / TTFT / decode（plan-session-stats）。
    add_column_if_missing(conn, "turn_trace", "completion_tokens", "INTEGER")?;
    add_column_if_missing(conn, "turn_trace", "cache_read_tokens", "INTEGER")?;
    add_column_if_missing(conn, "turn_trace", "cache_write_tokens", "INTEGER")?;
    add_column_if_missing(conn, "turn_trace", "ttft_ms", "INTEGER")?;
    add_column_if_missing(conn, "turn_trace", "decode_ms", "INTEGER")?;
    add_column_if_missing(conn, "turn_trace", "decode_tokens", "INTEGER")?;
    // v23：TTFT 分母 + 会话聚合索引（fold 按 session_id 扫 turn_trace）。
    add_column_if_missing(conn, "turn_trace", "ttft_steps", "INTEGER")?;
    conn.execute_batch(
        "CREATE INDEX IF NOT EXISTS idx_turn_trace_session ON turn_trace(session_id, id);",
    )?;
    // v24：模型日志与 workspace。表由 SCHEMA IF NOT EXISTS 建出。
    add_column_if_missing(conn, "sessions", "workspace", "TEXT")?;
    // v25：只收窄的工具预设。
    add_column_if_missing(
        conn,
        "sessions",
        "tool_preset",
        "TEXT NOT NULL DEFAULT 'standard'",
    )?;
    // v26：C2 防抖水位（plan-memory-layers M2）。
    add_column_if_missing(conn, "sessions", "digest_secondary_upto", "INTEGER")?;
    conn.execute_batch(
        "CREATE INDEX IF NOT EXISTS idx_model_log_session ON model_log(session_id, seq);",
    )?;
    // v27：能力目录来源（plan-capability-market/v1）。
    add_column_if_missing(conn, "mcp_servers", "market_id", "TEXT")?;
    add_column_if_missing(conn, "mcp_servers", "market_version", "TEXT")?;
    // v28：个人助手运行模式（plan-task-delivery M1）。
    add_column_if_missing(
        conn,
        "sessions",
        "run_mode",
        "TEXT NOT NULL DEFAULT 'do'",
    )?;
    // 存量 read_only 预设回填为 ask，避免挂载改读 run_mode 后行为回退。
    conn.execute(
        "UPDATE sessions SET run_mode = 'ask' WHERE tool_preset = 'read_only' AND run_mode = 'do'",
        [],
    )?;

    set_user_version_if_behind(conn)?;
    Ok(())
}

/// v19：按 event.session_id 回填 independence_group（空则 event:{id}）。
fn backfill_independence_groups(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE memory_evidence
            SET independence_group = (
                SELECT COALESCE(
                    NULLIF(e.session_id, ''),
                    'event:' || e.id
                )
                FROM events e WHERE e.id = memory_evidence.event_id
            )
          WHERE independence_group IS NULL OR independence_group = ''",
        [],
    )?;
    Ok(())
}

/// v18 回填：能从现有列可靠推出的 evidence 写入；preference 历史无源不造假。
fn backfill_memory_evidence(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO memory_evidence (memory_type, memory_id, event_id, relation, created_at)
         SELECT 'fact', CAST(id AS TEXT), source_event_id, 'extracted', ts
           FROM facts WHERE source_event_id IS NOT NULL",
        [],
    )?;
    // 用 f.ts：极老库的 boundaries 可能缺 ts 列，facts.ts 从 v1 起就有。
    conn.execute(
        "INSERT OR IGNORE INTO memory_evidence (memory_type, memory_id, event_id, relation, created_at)
         SELECT 'boundary', CAST(b.id AS TEXT), f.source_event_id, 'derived', f.ts
           FROM boundaries b
           JOIN facts f ON f.id = b.source_fact_id
          WHERE f.source_event_id IS NOT NULL",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO memory_evidence (memory_type, memory_id, event_id, relation, created_at)
         SELECT 'profile', key, source_event_id, 'extracted', updated_at
           FROM user_profile WHERE source_event_id IS NOT NULL",
        [],
    )?;
    Ok(())
}

/// 启动/迁移时作废未提交的配额预留（崩溃残留），避免吞掉当日额度。
fn clear_stale_proactive_reserves(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute("UPDATE proactive_daily_usage SET reserved = 0", [])?;
    Ok(())
}

/// v15 回填：老库里 `events.session_id='default'` 的对话，在 sessions 里
/// 补一行，否则对话页的会话列表看不到历史。标题取该会话首条用户消息前
/// 24 字（换行折成空格），空则「默认会话」；时间取该会话最早/最晚事件。
/// **不写 digest**（§5.4 第 5 条）：第一次真超预算时才生成，不给老用户
/// 凭空造摘要。`proactive` 不建行（D6）。幂等：已有该行就跳过。
fn backfill_default_session(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO sessions (id, title, created_at, updated_at, message_count)
         SELECT 'default',
                COALESCE(
                    NULLIF(TRIM(SUBSTR(
                        REPLACE(REPLACE(
                            (SELECT content FROM events
                              WHERE session_id = 'default' AND role = 'user'
                              ORDER BY id ASC LIMIT 1), char(10), ' '), char(13), ' ')
                    , 1, 24)), ''),
                    '默认会话'),
                COALESCE((SELECT MIN(ts) FROM events WHERE session_id = 'default'), ?1),
                COALESCE((SELECT MAX(ts) FROM events WHERE session_id = 'default'), ?1),
                (SELECT COUNT(*) FROM events
                  WHERE session_id = 'default' AND kind = 'dialogue')
          WHERE EXISTS (SELECT 1 FROM events WHERE session_id = 'default')
            AND NOT EXISTS (SELECT 1 FROM sessions WHERE id = 'default')",
        params![clock::now_iso()],
    )?;
    Ok(())
}

/// 表面上是一个 `if`，实则守住「版本号只增不减」：表结构由幂等步骤补齐，
/// 版本号只是记录，落后时才写回（也避免无谓的 PRAGMA 写入）。
fn set_user_version_if_behind(conn: &Connection) -> rusqlite::Result<()> {
    if user_version(conn)? < SCHEMA_VERSION {
        set_user_version(conn, SCHEMA_VERSION)?;
    }
    Ok(())
}
