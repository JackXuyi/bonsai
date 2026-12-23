//! Fresh-DB SQL text for [`super::schema`] (plan-line-budget-split).

/// Full schema for a fresh database.
pub(crate) const SCHEMA: &str = r#"
-- Layer 1: raw events. The ground truth everything else traces back to.
CREATE TABLE IF NOT EXISTS events (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    ts         TEXT NOT NULL,
    kind       TEXT NOT NULL,
    content    TEXT NOT NULL,
    role       TEXT,                        -- 'user' | 'assistant' | 'system'; NULL = non-dialogue event
    session_id TEXT,                        -- same dialogue window share one id
    consumed   INTEGER NOT NULL DEFAULT 0   -- consumed by a consolidate run
);

-- Conversation windows (plan-context §5.1, v15). 会话只是「对话窗口的索引」：
-- 记忆（facts / preferences / 画像）仍然全局，切会话不切记忆。
-- `title` 为空串 = 还没被首条用户消息命名（前端显示「新对话」）；这样
-- 自动命名不需要中文字符串哨兵，也不会覆盖用户手动改过的标题。
-- `digest` / `digest_upto_event_id` 是 C1/C2 摘要落点（plan-memory-layers）：
-- upto = 已合并进 digest 的最大 events.id；secondary_upto = 上次成功 C2 时的 upto。
-- `proactive` 不在此表建行（D6）。
CREATE TABLE IF NOT EXISTS sessions (
    id                   TEXT PRIMARY KEY,          -- 'default' | uuid
    title                TEXT NOT NULL DEFAULT '',  -- 首条用户消息前 24 字；'' = 未命名
    created_at           TEXT NOT NULL,
    updated_at           TEXT NOT NULL,             -- 每次落对话事件 touch，列表按它倒序
    archived             INTEGER NOT NULL DEFAULT 0,
    digest               TEXT,
    digest_upto_event_id INTEGER,
    digest_secondary_upto INTEGER,                  -- v26：C2 防抖水位
    message_count        INTEGER NOT NULL DEFAULT 0,
    workspace            TEXT,
    tool_preset          TEXT NOT NULL DEFAULT 'standard',
    run_mode             TEXT NOT NULL DEFAULT 'do'   -- v28：ask | plan | do
);
CREATE INDEX IF NOT EXISTS idx_sessions_updated ON sessions(archived, updated_at DESC);

CREATE TABLE IF NOT EXISTS model_log (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    seq        INTEGER NOT NULL,
    kind       TEXT NOT NULL,
    payload    TEXT NOT NULL,
    ts         TEXT NOT NULL,
    UNIQUE(session_id, seq)
);
CREATE INDEX IF NOT EXISTS idx_model_log_session ON model_log(session_id, seq);

-- Layer 2: extracted facts. Superseded facts are stamped invalid_at (never
-- hard-deleted by the system; hard delete only on user request).
CREATE TABLE IF NOT EXISTS facts (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    ts              TEXT NOT NULL,
    content         TEXT NOT NULL,
    source_event_id INTEGER REFERENCES events(id),
    invalid_at      TEXT,
    confidence      REAL NOT NULL DEFAULT 0.6,  -- rises on repeated mention, gate for preference promotion
    -- importance 未成熟（plan-intelligence-phase2 I3 / D9）：默认 3，禁止当成
    -- 已精排的质量指标对外宣传；排序公式可保留权重，文档预期已降级。
    importance      INTEGER NOT NULL DEFAULT 3  -- 1..5; immature
);

-- Layer 3a: user preferences（like/habit/context；boundary 新写入禁止，见
-- plan-memory-layers M3——边界只进 boundaries；存量 category=boundary 可读）。
CREATE TABLE IF NOT EXISTS preferences (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    ts         TEXT NOT NULL,
    category   TEXT NOT NULL,               -- 新写：'like' | 'habit' | 'context'
    content    TEXT NOT NULL,
    confidence REAL NOT NULL DEFAULT 0.5,
    invalid_at TEXT
);

-- Layer 3b: boundaries — "what it must never do/say". Most valuable kind:
-- respect > recording. Exempt from time decay in retrieval.
CREATE TABLE IF NOT EXISTS boundaries (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    ts             TEXT NOT NULL,
    content        TEXT NOT NULL,
    source_fact_id INTEGER REFERENCES facts(id)
);

-- Consolidation audit (plan §4): what ran, over which window, what it did.
CREATE TABLE IF NOT EXISTS consolidate_runs (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    started_at    TEXT NOT NULL,
    finished_at   TEXT,
    trigger       TEXT NOT NULL,   -- 'nightly' | 'catchup' | 'manual'
    window_start  TEXT NOT NULL,
    window_end    TEXT NOT NULL,
    extracted     INTEGER NOT NULL DEFAULT 0,
    merged        INTEGER NOT NULL DEFAULT 0,
    contradicted  INTEGER NOT NULL DEFAULT 0,
    promoted      INTEGER NOT NULL DEFAULT 0,
    deleted       INTEGER NOT NULL DEFAULT 0,
    consumed      INTEGER NOT NULL DEFAULT 0,
    status        TEXT NOT NULL DEFAULT 'running',  -- 'running' | 'done' | 'failed' | 'error'
    error         TEXT            -- v17：失败原因（plan-retry §6；成功行 NULL）
);

-- Predict-verify loop audit (plan-predict.md §3.4). One row per LOCAL day
-- max (UNIQUE(date)); the row is created on the first scheduling decision of
-- the day and later mutated only by ADDING feedback / asked_at — history is
-- never rewritten (plan invariant 1).
CREATE TABLE IF NOT EXISTS predictions (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    date           TEXT NOT NULL UNIQUE,    -- local calendar day YYYY-MM-DD
    guess          TEXT NOT NULL,
    basis          TEXT NOT NULL,           -- JSON: [{"type":"preference"|"event","id":N}]
    ask_after_hour INTEGER NOT NULL,        -- intended delivery hour (local)
    asked_at       TEXT,                    -- actual delivery; NULL = not asked
    skip_reason    TEXT,                    -- 'no_candidate'|'busy'|'spoke_today'|'backoff'
    feedback       TEXT,                    -- 'hit'|'miss'|'shut_up' (NULL = no reply yet)
    feedback_at    TEXT,
    resolved_at    TEXT                     -- 48h window close (auto-resolve)
);

-- Form-line growth (plan-morph.md §3.2). Single-row state (id = 1):
-- born_at anchors the day count (backfilled from the earliest event so
-- existing users don't restart), stage only ever increases (invariant 1),
-- last_tick_date makes the daily advance idempotent, dormant_since is the
-- reversible "sleeping" marker (report §6.3 decision 1: no death, only rest).
CREATE TABLE IF NOT EXISTS growth (
    id             INTEGER PRIMARY KEY CHECK (id = 1),
    born_at        TEXT NOT NULL,
    stage          INTEGER NOT NULL DEFAULT 0,
    last_tick_date TEXT,
    dormant_since  TEXT
);

-- Growth audit: one row per stage unlock. notified_at makes the
-- window-open announcement idempotent (announced exactly once).
CREATE TABLE IF NOT EXISTS growth_log (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    stage       INTEGER NOT NULL,
    unlocked_at TEXT NOT NULL,
    notified_at TEXT,
    note        TEXT
);

-- Onboarding (plan-onboarding.md §3.1). `settings` is a tiny KV for
-- app-level state (onboarding_done / age_group / crisis_ack). The answers
-- table is the audit trail — SKIPPED answers are recorded too (skipped=1
-- is itself a signal for tuning the questions later).
CREATE TABLE IF NOT EXISTS settings (
    key        TEXT PRIMARY KEY,
    value      TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS onboarding_answers (
    id       INTEGER PRIMARY KEY AUTOINCREMENT,
    question TEXT NOT NULL,                 -- 'q1'..'q5' | 'age' | 'crisis'
    answer   TEXT NOT NULL,
    skipped  INTEGER NOT NULL DEFAULT 0,    -- 1 = user skipped
    ts       TEXT NOT NULL
);

-- Relationship line (plan-relationship.md §3.3). Single-row state (id = 1).
-- No born_at here: the day count reuses growth.born_at so the two timelines
-- share one origin. stage only ever increases; cold_since is the reversible
-- "rusty" marker (never rewinds the stage).
CREATE TABLE IF NOT EXISTS relationship (
    id             INTEGER PRIMARY KEY CHECK (id = 1),
    stage          INTEGER NOT NULL DEFAULT 0,   -- 0 拘谨 | 1 熟络 | 2 会顶嘴
    stage_since    TEXT,                          -- current stage start (7-day "first refusal" window)
    cold_since     TEXT,                          -- NULL = warm
    last_tick_date TEXT                           -- makes the daily advance idempotent
);

-- Daily evidence, RECOMPUTED not accumulated: one UPSERT per day derived from
-- predictions + events. Same source data → same score (replayable, testable).
-- The numeric score is internal only — it never leaves this process.
CREATE TABLE IF NOT EXISTS relationship_progress (
    date          TEXT PRIMARY KEY,               -- local day YYYY-MM-DD
    present       INTEGER NOT NULL DEFAULT 0,
    hits          INTEGER NOT NULL DEFAULT 0,
    misses        INTEGER NOT NULL DEFAULT 0,
    disagreements INTEGER NOT NULL DEFAULT 0,
    shut_ups      INTEGER NOT NULL DEFAULT 0,
    score         INTEGER NOT NULL DEFAULT 0,
    computed_at   TEXT NOT NULL
);

-- Relationship audit: one row per stage unlock (notified_at = announced once).
-- `kind` separates stage promotions from the one-off "first refusal" moment.
CREATE TABLE IF NOT EXISTS relationship_log (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    kind        TEXT NOT NULL DEFAULT 'stage',   -- 'stage' | 'first_refusal'
    stage       INTEGER NOT NULL,
    unlocked_at TEXT NOT NULL,
    notified_at TEXT,
    note        TEXT
);

CREATE INDEX IF NOT EXISTS idx_events_ts ON events(ts);
CREATE INDEX IF NOT EXISTS idx_events_unconsumed ON events(consumed, ts);
-- v15：按会话取历史（dialogue_history / 回放 / 遗忘）从「扫 ts 再过滤」
-- 变成区间扫描；多会话之后每个会话都要查，这条索引是硬需求不是装饰。
CREATE INDEX IF NOT EXISTS idx_events_session ON events(session_id, id);
CREATE INDEX IF NOT EXISTS idx_facts_active ON facts(ts) WHERE invalid_at IS NULL;

-- 用户画像（plan-user-profile.md §4，v13）。身份 KV，key 白名单在
-- memory/profile.rs；覆盖/删除的旧值进 user_profile_history，不静默消失。
-- 与 facts 并存不重复：facts 留事件痕，本表是每轮固定注入的身份快照。
CREATE TABLE IF NOT EXISTS user_profile (
    key             TEXT PRIMARY KEY,           -- 白名单枚举：name/occupation/tools/city/projects/schedule
    value           TEXT NOT NULL,
    source          TEXT NOT NULL,              -- 'rule' | 'model' | 'manual'（manual 不被自动抽取覆盖）
    source_event_id INTEGER REFERENCES events(id),
    confidence      REAL NOT NULL DEFAULT 0.7,
    updated_at      TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS user_profile_history (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    key         TEXT NOT NULL,
    value       TEXT NOT NULL,
    source      TEXT NOT NULL,
    valid_until TEXT NOT NULL                   -- 被替换/删除的时间
);

-- Calendar read cache (plan-calendar.md §3.2). PURE CACHE: whole table is
-- disposable — TTL 5 min, cleared on switch-off / permission loss / forget.
-- Titles live here and ONLY here: they never reach events or facts.
CREATE TABLE IF NOT EXISTS calendar_cache (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    external_id    TEXT NOT NULL,                -- EKEvent.eventIdentifier
    start_at       TEXT NOT NULL,                -- RFC3339 UTC (same clock as events.ts)
    end_at         TEXT NOT NULL,
    title          TEXT NOT NULL,
    calendar_name  TEXT,
    all_day        INTEGER NOT NULL DEFAULT 0,
    attendee_count INTEGER NOT NULL DEFAULT 0,
    declined       INTEGER NOT NULL DEFAULT 0,   -- the current user declined it
    canceled       INTEGER NOT NULL DEFAULT 0,
    availability   TEXT,                         -- 'busy' | 'free' | 'tentative' | 'unavailable'
    reminded_at    TEXT,                         -- one reminder per occurrence
    fetched_at     TEXT NOT NULL,
    -- Recurring instances share an eventIdentifier, so the start time is part
    -- of the identity — without it every occurrence overwrites the last one.
    UNIQUE(external_id, start_at)
);

-- "What did it do" audit (plan-calendar.md §3.2): action + outcome + timing
-- only. No titles, no bodies — this table is safe to show the user.
CREATE TABLE IF NOT EXISTS tool_calls (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    ts          TEXT NOT NULL,
    tool        TEXT NOT NULL,     -- 'calendar' | 'mail' | 'mcp' | 'skill'
    action      TEXT NOT NULL,     -- 'agenda' | 'next' | 'search' | 'remind' | 'digest' | <descriptor name>
    outcome     TEXT NOT NULL,     -- 'ok' | 'denied' | 'unavailable' | 'error'
    detail      TEXT,              -- counts / latency, never content
    duration_ms INTEGER,
    -- agent-pipeline audit columns (spec-s4; v7→v8 upgrades get them via
    -- add_column_if_missing — fresh DBs get them here).
    params_summary TEXT,
    result_status  TEXT,
    prompt_trace   TEXT,
    remote         INTEGER DEFAULT 0,
    -- 任务卡外壳（v12）：本行属于哪次云端工具循环（tasks.id，TEXT uuid）
    task_id        TEXT,
    -- Phase 3 A2：跨进程重入幂等键（索引一律在 migrate 补列后建，避免老库炸）
    idempotency_key TEXT
);

-- 任务卡外壳（plan-task-card v0.2 §8，v12）：一次云端工具循环一行；
-- 步骤明细在 tool_calls（task_id 关联）。审计不进 ACTIVITY_KINDS。
CREATE TABLE IF NOT EXISTS tasks (
    id            TEXT PRIMARY KEY,   -- uuid
    created_at    TEXT NOT NULL,      -- clock::now_iso()
    goal          TEXT NOT NULL,      -- 用户原话前 80 字（人工可读）
    status        TEXT NOT NULL,      -- running / done / failed / canceled / interrupted
    tool_calls    INTEGER NOT NULL DEFAULT 0,
    final_reply   TEXT,
    -- 规划能力（v14，docs/zh/plan-planning.md §4）：NULL = 单步任务，无额外开销
    plan_json     TEXT,                         -- 结构化计划 JSON（steps[] 状态）
    plan_mode     TEXT NOT NULL DEFAULT 'none', -- 'none' | 'planned'
    cancel_reason TEXT,                         -- 'user' | 'budget' | NULL
    confirm_mode  TEXT NOT NULL DEFAULT 'auto', -- D1: 'auto' 直放 | 'manual' 扩展位（本版不阻塞）
    -- 会话归属（v15）：forget_session 要按会话连带清掉任务行（goal 存的是用户原话）
    session_id    TEXT,
    -- Phase 3 A1：恢复检查点（docs/zh/plan-autonomy-phase3/v1）
    resume_cursor   INTEGER,          -- 下一待执行 seq；NULL = 未进入恢复语义
    safe_checkpoint TEXT,             -- 上次检查点提交成功 ISO 时间
    interrupt_kind  TEXT,             -- 'crash' | 'timeout' | 'budget' | 'external' | NULL
    -- P4-4：结算时间（日证据重算用；running 时为 NULL）
    finished_at     TEXT
);

-- P4-4 能力线（docs/zh/plan-ability-line/v1）：靠任务卡校验质量推进。
CREATE TABLE IF NOT EXISTS ability (
    id             INTEGER PRIMARY KEY CHECK (id = 1),
    stage          INTEGER NOT NULL DEFAULT 0,   -- 0 陪聊 | 1 能办事 | 2 真帮手
    stage_since    TEXT,
    last_tick_date TEXT
);

CREATE TABLE IF NOT EXISTS ability_progress (
    date          TEXT PRIMARY KEY,
    present       INTEGER NOT NULL DEFAULT 0,
    validated     INTEGER NOT NULL DEFAULT 0,
    failed        INTEGER NOT NULL DEFAULT 0,
    canceled      INTEGER NOT NULL DEFAULT 0,
    score         INTEGER NOT NULL DEFAULT 0,
    computed_at   TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ability_log (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    stage       INTEGER NOT NULL,
    unlocked_at TEXT NOT NULL,
    notified_at TEXT,
    note        TEXT
);

-- Phase 3 A5 / P3-5：统一常驻 job（consolidate 等迁入；执行体仍在各模块）
CREATE TABLE IF NOT EXISTS jobs (
    id            TEXT PRIMARY KEY,
    name          TEXT NOT NULL UNIQUE,
    schedule_kind TEXT NOT NULL,         -- 'cron_like' | 'interval' | 'once'
    schedule_expr TEXT NOT NULL,
    enabled       INTEGER NOT NULL DEFAULT 1,
    last_run_at   TEXT,
    last_status   TEXT,                  -- 'ok' | 'failed' | 'skipped'
    consecutive_fails INTEGER NOT NULL DEFAULT 0,
    payload_json  TEXT NOT NULL DEFAULT '{}'
);

-- MCP servers (plan-agent-mcp-skill.md §3.2, spec-s2). Secrets in
-- headers_json/env_json are plaintext at rest (local SQLite, same policy as
-- cloud keys); every read path handed to the frontend must mask them.
CREATE TABLE IF NOT EXISTS mcp_servers (
    id            TEXT PRIMARY KEY,
    name          TEXT NOT NULL,
    transport     TEXT NOT NULL DEFAULT 'stdio',  -- 'stdio' | 'http' | 'sse'
    command       TEXT,                           -- stdio: executable path (NULL for http)
    args_json     TEXT NOT NULL DEFAULT '[]',
    url           TEXT,                           -- http: remote endpoint (NULL for stdio)
    headers_json  TEXT NOT NULL DEFAULT '{}',
    env_json      TEXT NOT NULL DEFAULT '{}',
    enabled       INTEGER NOT NULL DEFAULT 0,     -- new servers start disabled (RK-04)
    tool_cache    TEXT,
    tool_cache_at TEXT,
    created_at    TEXT NOT NULL,
    market_id     TEXT,                           -- plan-capability-market v1
    market_version TEXT,
    oauth_client_id TEXT,                         -- plan-mcp-parity M4（secret 不进表）
    oauth_scopes  TEXT,
    env_file      TEXT                            -- stdio dotenv 路径
);

-- Turn trace (spec-s8): how one reply was produced. Sidecar record —
-- NEVER part of ACTIVITY_KINDS and never feeds morph/relationship/growth:
-- tracing our own work must not count as "being talked to".
-- D1 (2026-11-20): prompts/outputs stored FULL TEXT, no pruning, no TTL —
-- the trace is a debugging & trust product; truncating it destroys the
-- evidence. Storage cost is accepted on local SQLite.
CREATE TABLE IF NOT EXISTS turn_trace (
    id                 INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id         TEXT NOT NULL,
    user_event_id      INTEGER,        -- events.id of the user side (NULL for proactive)
    assistant_event_id INTEGER,        -- events.id of the assistant side
    kind               TEXT NOT NULL,  -- 'model' | 'tool' | 'crisis' | 'proactive'
    model_used         INTEGER NOT NULL DEFAULT 0,
    tool_label         TEXT,           -- 'builtin:x' | 'mcp:x' | 'skill:x' | 'calendar:action'
    filter_report      TEXT,           -- JSON: {"unconditional_affirmation","hedged","explicit"}
    duration_ms        INTEGER,
    user_text          TEXT,           -- 用户原文（摘要卡显示；proactive 为 NULL）
    reply_text         TEXT,           -- 过滤后的最终回复（摘要卡显示）
    blocks_json        TEXT,           -- v30：气泡展示块 DTO（plan-chat-structured-display v2）
    prompt_tokens_est    INTEGER,      -- v15：本轮最后一次请求的估算输入 tokens
    prompt_tokens_actual INTEGER,      -- v15：provider usage.prompt_tokens（没有就 NULL）
    dropped_turns        INTEGER,      -- v15：L0 丢掉的历史轮数（0/未记为 NULL）
    error_kind           TEXT,         -- v17：本轮失败类别（plan-retry §6；正常轮 NULL）
    attempts             INTEGER,      -- v17：重试次数（含成功前的失败；正常轮 NULL）
    completion_tokens    INTEGER,      -- v22：Σ 本轮 provider 输出 tokens
    cache_read_tokens    INTEGER,      -- v22：prompt cache read
    cache_write_tokens   INTEGER,      -- v22：prompt cache write
    ttft_ms              INTEGER,      -- v22：Σ 有首 token 的 LLM 步 TTFT
    ttft_steps           INTEGER,      -- v23：计入 TTFT 的 LLM 腿数（平均分母）
    decode_ms            INTEGER,      -- v22：Σ 合格解码窗（≥200ms）
    decode_tokens        INTEGER,      -- v22：Σ 计入 TPS 的输出 tokens
    ts                 TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_turn_trace_user ON turn_trace(user_event_id);
CREATE INDEX IF NOT EXISTS idx_turn_trace_asst ON turn_trace(assistant_event_id);
CREATE INDEX IF NOT EXISTS idx_turn_trace_session ON turn_trace(session_id, id);

-- One row per pipeline step inside a turn (spec-s8 §3.2). seq orders the
-- timeline; step_kind drives the frontend's node coloring.
CREATE TABLE IF NOT EXISTS trace_steps (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    turn_id     INTEGER NOT NULL REFERENCES turn_trace(id) ON DELETE CASCADE,
    seq         INTEGER NOT NULL,
    step_kind   TEXT NOT NULL,   -- crisis_check|tool_intent|summary_intent|llm_round|tool_call|json_retry|prose_retry|filter|user_input|plan_submit|step_state|retry (plan-* 三枚举见 docs/zh/plan-planning.md T5)
    title       TEXT NOT NULL,   -- display heading (Chinese, user-facing)
    prompt      TEXT,            -- llm_round: full system prompt of THIS round (D1: unclipped)
    output      TEXT,            -- llm_round: raw model output; tool_call: reply text / error
    args_json   TEXT,            -- tool_call: args JSON verbatim
    summary     TEXT,            -- tool_call: ToolOutput.summary
    outcome     TEXT,            -- ok|denied|error|hit|miss|pass|answered|direct|none
    duration_ms INTEGER,
    user_text   TEXT,           -- v11: the current user message sent THIS round
    ts          TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_trace_steps_turn ON trace_steps(turn_id, seq);

-- 检索索引（v16，S2，见 memory/index.rs）：正文 → 空格分隔 2-gram 存 bigrams，
-- 再用 unicode61（按空格切）建 FTS5。**不是 trigram**——trigram 对 2 字中文
-- 零命中（index.rs 的用例把这个结论钉住了），而中文的检索单位就是 2 字词。
-- body 存原文，方便 /trace 与调试；检索只走 bigrams。
CREATE TABLE IF NOT EXISTS search_docs (
    id      INTEGER PRIMARY KEY AUTOINCREMENT,
    kind    TEXT NOT NULL,      -- 'event' | 'fact' | 'preference' | 'boundary'
    ref_id  INTEGER NOT NULL,   -- 源表主键
    ts      TEXT NOT NULL,
    body    TEXT NOT NULL,
    bigrams TEXT NOT NULL,
    UNIQUE(kind, ref_id)
);
CREATE INDEX IF NOT EXISTS idx_search_docs_kind ON search_docs(kind, ref_id);
CREATE VIRTUAL TABLE IF NOT EXISTS search_fts USING fts5(
    bigrams, content='search_docs', content_rowid='id', tokenize='unicode61'
);
-- FTS 与 search_docs 的同步（外部内容表的 delete 命令需要原始 token，故用触发器）
CREATE TRIGGER IF NOT EXISTS search_docs_ai AFTER INSERT ON search_docs BEGIN
    INSERT INTO search_fts(rowid, bigrams) VALUES (new.id, new.bigrams);
END;
CREATE TRIGGER IF NOT EXISTS search_docs_ad AFTER DELETE ON search_docs BEGIN
    INSERT INTO search_fts(search_fts, rowid, bigrams)
        VALUES ('delete', old.id, old.bigrams);
END;
-- 增量同步水位线：插入要 Rust 分词（触发器做不到），所以按 id 追赶。
CREATE TABLE IF NOT EXISTS search_sync (
    kind    TEXT PRIMARY KEY,
    last_id INTEGER NOT NULL
);
-- 用户「忘掉」必须连索引一起忘：源表删除 → 级联删 search_docs → 级联删 FTS。
-- 这四条触发器是 forget_event / forget_session / forget_all 的唯一保证，
-- 不依赖应用层记得调（漏一处就是「删了还能被搜出来」的合规事故）。
CREATE TRIGGER IF NOT EXISTS events_search_ad AFTER DELETE ON events BEGIN
    DELETE FROM search_docs WHERE kind = 'event' AND ref_id = old.id;
END;
CREATE TRIGGER IF NOT EXISTS facts_search_ad AFTER DELETE ON facts BEGIN
    DELETE FROM search_docs WHERE kind = 'fact' AND ref_id = old.id;
END;
CREATE TRIGGER IF NOT EXISTS preferences_search_ad AFTER DELETE ON preferences BEGIN
    DELETE FROM search_docs WHERE kind = 'preference' AND ref_id = old.id;
END;
CREATE TRIGGER IF NOT EXISTS boundaries_search_ad AFTER DELETE ON boundaries BEGIN
    DELETE FROM search_docs WHERE kind = 'boundary' AND ref_id = old.id;
END;

-- vector leg 仍未做：G-13/P5-1 的触发条件是「S2 之后近义改写仍 <75%」，
-- 基线与跑法见 memory/eval_recall.rs。

-- v18：派生记忆统一溯源（plan-reliability-phase1 R1）。
-- memory_id 用 TEXT：fact/preference/boundary 存十进制 id，profile 存 key。
CREATE TABLE IF NOT EXISTS memory_evidence (
    memory_type TEXT NOT NULL,   -- 'fact' | 'preference' | 'boundary' | 'profile'
    memory_id   TEXT NOT NULL,
    event_id    INTEGER NOT NULL REFERENCES events(id),
    relation    TEXT NOT NULL,   -- 'extracted' | 'promoted' | 'derived' | 'manual_link'
    created_at  TEXT NOT NULL,
    independence_group TEXT,     -- v19：通常 = session_id；无会话则 event:{id}
    PRIMARY KEY (memory_type, memory_id, event_id, relation)
);
CREATE INDEX IF NOT EXISTS idx_evidence_event ON memory_evidence(event_id);
CREATE INDEX IF NOT EXISTS idx_evidence_memory ON memory_evidence(memory_type, memory_id);

-- v18：主动搭话本地日配额（plan-reliability-phase1 R4）。
CREATE TABLE IF NOT EXISTS proactive_daily_usage (
    local_date     TEXT PRIMARY KEY,  -- YYYY-MM-DD（本地日历日）
    used_count     INTEGER NOT NULL DEFAULT 0,
    reserved       INTEGER NOT NULL DEFAULT 0,
    last_spoken_at TEXT
);
"#;
