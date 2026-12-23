//! Dialogue history reads + turn_trace / trace_steps (spec-s8 / plan-context).

use rusqlite::{params, Connection, OptionalExtension};

use crate::memory::clock;

/// 一轮对话 + 摘要需要的元数据（plan-context §6.4）。
///
/// `upto_id` 是该轮的**收尾事件 id**（assistant 行）：摘要幂等指针
/// `sessions.digest_upto_event_id` 按它前进，重复装配不会重复合并同一轮。
/// `day` 是本地「MM-DD」，只在摘要行前缀里用。
#[derive(Debug, Clone)]
pub struct TurnMeta {
    pub user: String,
    pub assistant: String,
    pub upto_id: i64,
    pub day: String,
}

/// 抽取 `max_turns` 轮对话的配对逻辑（唯一实现）。
///
/// 配对规则：连续的 user → assistant 拼一轮；没有前导 user 的 assistant 行
/// 是主动搭话（用合成 user 标号保留，让后面对话仍知道「它自己说过什么」）；
/// 没有 assistant 回复的 user 行丢掉（模型那一轮死在半路，或者已被窗口截断）。
pub fn dialogue_turns_meta(
    conn: &Connection,
    session_id: &str,
    max_turns: usize,
) -> rusqlite::Result<Vec<TurnMeta>> {
    let mut stmt = conn.prepare(
        "SELECT id, ts, role, content FROM events
         WHERE session_id = ?1 AND kind = 'dialogue'
           AND role IN ('user', 'assistant')
         ORDER BY id DESC LIMIT ?2",
    )?;
    let mut rows: Vec<(i64, String, String, String)> = stmt
        .query_map(params![session_id, (max_turns * 2) as i64], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    rows.reverse(); // oldest first

    let mut out = Vec::new();
    let mut pending_user: Option<String> = None;
    for (id, ts, role, content) in rows {
        match role.as_str() {
            "user" => pending_user = Some(content),
            "assistant" => {
                let user = pending_user
                    .take()
                    .unwrap_or_else(|| "(盆栽主动说的)".to_string());
                out.push(TurnMeta {
                    user,
                    assistant: content,
                    upto_id: id,
                    day: crate::memory::clock::day_mmdd(&ts),
                });
            }
            _ => {}
        }
    }
    Ok(out)
}

/// Last `max_turns` dialogue turns for a session, oldest first. Dialogue
/// events carry kind="dialogue", role user/assistant, and a session id.
pub fn dialogue_history(
    conn: &Connection,
    session_id: &str,
    max_turns: usize,
) -> rusqlite::Result<Vec<crate::persona::eval::Turn>> {
    Ok(dialogue_turns_meta(conn, session_id, max_turns)?
        .into_iter()
        .map(|t| crate::persona::eval::Turn {
            user: t.user,
            assistant: t.assistant,
        })
        .collect())
}

/// 会话对话轮数（assistant 行数 ≈ 配对轮数）。
pub fn dialogue_turn_count(conn: &Connection, session_id: &str) -> rusqlite::Result<usize> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM events
          WHERE session_id = ?1 AND kind = 'dialogue' AND role = 'assistant'",
        params![session_id],
        |r| r.get(0),
    )?;
    Ok(n as usize)
}

/// `covered_turns`：assistant id ≤ `digest_upto` 的对话轮数（plan-memory-layers）。
pub fn digest_covered_turns(
    conn: &Connection,
    session_id: &str,
    digest_upto: i64,
) -> rusqlite::Result<usize> {
    if digest_upto <= 0 {
        return Ok(0);
    }
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM events
          WHERE session_id = ?1 AND kind = 'dialogue' AND role = 'assistant'
            AND id <= ?2",
        params![session_id, digest_upto],
        |r| r.get(0),
    )?;
    Ok(n as usize)
}

/// C1 轮数腿原料：`digest_upto` 之后、且不在最近 `keep_raw` 轮保留窗内的对话。
///
/// **禁止**用 `dialogue_turns_meta(..., LIMIT=keep_raw)` 冒充旧轮来源——那只会
/// 看到保留窗本身（plan-memory-layers M1）。
pub fn dialogue_turns_pending_compress(
    conn: &Connection,
    session_id: &str,
    digest_upto: i64,
    keep_raw: usize,
) -> rusqlite::Result<Vec<TurnMeta>> {
    let mut stmt = conn.prepare(
        "SELECT id, ts, role, content FROM events
         WHERE session_id = ?1 AND kind = 'dialogue'
           AND role IN ('user', 'assistant')
           AND id > ?2
         ORDER BY id ASC",
    )?;
    let rows: Vec<(i64, String, String, String)> = stmt
        .query_map(params![session_id, digest_upto], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?
        .collect::<Result<_, _>>()?;

    let mut out = Vec::new();
    let mut pending_user: Option<String> = None;
    for (id, ts, role, content) in rows {
        match role.as_str() {
            "user" => pending_user = Some(content),
            "assistant" => {
                let user = pending_user
                    .take()
                    .unwrap_or_else(|| "(盆栽主动说的)".to_string());
                out.push(TurnMeta {
                    user,
                    assistant: content,
                    upto_id: id,
                    day: crate::memory::clock::day_mmdd(&ts),
                });
            }
            _ => {}
        }
    }
    if out.len() <= keep_raw {
        return Ok(Vec::new());
    }
    let cut = out.len() - keep_raw;
    out.truncate(cut);
    Ok(out)
}

/// One dialogue row, flat, for the chat page's startup replay (spec: 对话页
/// 回放最近消息流). Deliberately NOT the paired `Turn` shape — the UI wants
/// every user/assistant row as its own bubble, including proactive ones.
#[derive(Debug, Clone, serde::Serialize)]
pub struct DialogueBubble {
    pub id: i64,
    pub ts: String,
    pub role: String, // 'user' | 'assistant'
    pub content: String,
    /// 助手气泡的结构化展示块（plan-chat-structured-display v2）；无卡片省略。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocks: Option<Vec<crate::dialogue::display_blocks::DisplayBlock>>,
}

/// Last `limit` dialogue rows for a session, oldest first. Proactive
/// assistant rows are included (they live in the same events stream).
/// `before_id` is the pagination cursor for the chat page's scroll-up
/// loading: only rows with `id < before_id` are returned, so successive
/// pages tile the stream without overlap.
pub fn dialogue_bubbles(
    conn: &Connection,
    session_id: &str,
    limit: usize,
    before_id: Option<i64>,
) -> rusqlite::Result<Vec<DialogueBubble>> {
    let mut stmt = conn.prepare(
        "SELECT e.id, e.ts, e.role, e.content,
                (SELECT t.blocks_json FROM turn_trace t
                  WHERE t.assistant_event_id = e.id AND t.blocks_json IS NOT NULL
                  ORDER BY t.id DESC LIMIT 1)
         FROM events e
         WHERE e.session_id = ?1 AND e.kind = 'dialogue'
           AND e.role IN ('user', 'assistant')
           AND (?3 IS NULL OR e.id < ?3)
         ORDER BY e.id DESC LIMIT ?2",
    )?;
    let mut rows: Vec<DialogueBubble> = stmt
        .query_map(params![session_id, limit as i64, before_id], |row| {
            let blocks_json: Option<String> = row.get(4)?;
            // 解析失败当作无卡片，不让整页历史失败。
            let blocks = blocks_json
                .as_deref()
                .and_then(|s| serde_json::from_str::<Vec<crate::dialogue::display_blocks::DisplayBlock>>(s).ok())
                .filter(|v| !v.is_empty());
            Ok(DialogueBubble {
                id: row.get(0)?,
                ts: row.get(1)?,
                role: row.get(2)?,
                content: row.get(3)?,
                blocks,
            })
        })?
        .collect::<Result<_, _>>()?;
    rows.reverse(); // oldest first
    Ok(rows)
}

// ---------------------------------------------------------------- turn trace (spec-s8)

/// One pipeline step, as the dialogue layer collects it in memory.
#[derive(Debug, Clone)]
pub struct TraceStepDraft {
    pub step_kind: String,
    pub title: String,
    pub prompt: Option<String>,
    pub output: Option<String>,
    pub args_json: Option<String>,
    pub summary: Option<String>,
    pub outcome: Option<String>,
    pub duration_ms: Option<i64>,
    pub user_text: Option<String>,
}

/// A whole turn's trace, persisted atomically (turn row + all steps).
#[derive(Debug, Clone)]
pub struct TraceTurnDraft {
    pub session_id: String,
    pub kind: String,
    pub model_used: bool,
    pub tool_label: Option<String>,
    pub filter_report: Option<String>,
    pub duration_ms: Option<i64>,
    pub user_text: Option<String>,
    pub reply_text: Option<String>,
    /// v17：本轮失败类别（正常轮 None）。来源：error llm_round 步的 output。
    pub error_kind: Option<String>,
    /// v17：重试次数（正常轮 None）。
    pub attempts: Option<i64>,
    /// v15 / plan-context T7：估算输入 tokens。
    pub prompt_tokens_est: Option<i64>,
    /// v15：provider usage.prompt_tokens（Σ 本轮请求）。
    pub prompt_tokens_actual: Option<i64>,
    /// v15：L0 丢掉的历史轮数。
    pub dropped_turns: Option<i64>,
    /// v22：Σ completion / cache / TTFT / decode（plan-session-stats P1）。
    pub completion_tokens: Option<i64>,
    pub cache_read_tokens: Option<i64>,
    pub cache_write_tokens: Option<i64>,
    /// Σ 有首 token 的 LLM 腿 TTFT。平均分母是 `ttft_steps`（v23）。
    pub ttft_ms: Option<i64>,
    /// 计入 TTFT 的 LLM 腿数。None = v22 旧行，fold 在 `ttft_ms` 非空时按 1 计。
    pub ttft_steps: Option<i64>,
    pub decode_ms: Option<i64>,
    pub decode_tokens: Option<i64>,
    /// v30：气泡展示块 JSON（plan-chat-structured-display v2）；无卡片 None。
    pub blocks_json: Option<String>,
    pub steps: Vec<TraceStepDraft>,
}

/// One step as the UI reads it.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TraceStepRow {
    pub seq: i64,
    pub step_kind: String,
    pub title: String,
    pub prompt: Option<String>,
    pub output: Option<String>,
    pub args_json: Option<String>,
    pub summary: Option<String>,
    pub outcome: Option<String>,
    pub duration_ms: Option<i64>,
    pub user_text: Option<String>,
    pub ts: String,
}

/// One turn (master row + ordered steps) as the UI reads it.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnTraceRow {
    pub id: i64,
    pub session_id: String,
    pub user_event_id: Option<i64>,
    pub assistant_event_id: Option<i64>,
    pub kind: String,
    pub model_used: bool,
    pub tool_label: Option<String>,
    pub filter_report: Option<String>,
    pub duration_ms: Option<i64>,
    pub user_text: Option<String>,
    pub reply_text: Option<String>,
    /// plan-llm-call-trace P1：已落库观测列（缺则 UI 隐藏）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_tokens_est: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_tokens_actual: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completion_tokens: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_read_tokens: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttft_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttft_steps: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decode_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decode_tokens: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dropped_turns: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempts: Option<i64>,
    pub ts: String,
    pub steps: Vec<TraceStepRow>,
}

/// Persist a finished turn: master row + all steps in ONE transaction so a
/// crash mid-write can never leave a master row without its steps. Returns
/// the turn id. Must be called in the SAME lock scope that inserted the
/// user/assistant dialogue events (spec-s8 §3.2).
pub fn trace_turn_persist(
    conn: &Connection,
    turn: &TraceTurnDraft,
    user_event_id: Option<i64>,
    assistant_event_id: Option<i64>,
) -> rusqlite::Result<i64> {
    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "INSERT INTO turn_trace
           (session_id, user_event_id, assistant_event_id, kind, model_used,
            tool_label, filter_report, duration_ms, user_text, reply_text,
            error_kind, attempts,
            prompt_tokens_est, prompt_tokens_actual, dropped_turns,
            completion_tokens, cache_read_tokens, cache_write_tokens,
            ttft_ms, ttft_steps, decode_ms, decode_tokens, blocks_json, ts)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12,
                 ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24)",
        params![
            turn.session_id,
            user_event_id,
            assistant_event_id,
            turn.kind,
            turn.model_used as i64,
            turn.tool_label,
            turn.filter_report,
            turn.duration_ms,
            turn.user_text,
            turn.reply_text,
            turn.error_kind,
            turn.attempts,
            turn.prompt_tokens_est,
            turn.prompt_tokens_actual,
            turn.dropped_turns,
            turn.completion_tokens,
            turn.cache_read_tokens,
            turn.cache_write_tokens,
            turn.ttft_ms,
            turn.ttft_steps,
            turn.decode_ms,
            turn.decode_tokens,
            turn.blocks_json,
            clock::now_iso(),
        ],
    )?;
    let turn_id = tx.last_insert_rowid();
    for (i, step) in turn.steps.iter().enumerate() {
        tx.execute(
            "INSERT INTO trace_steps
               (turn_id, seq, step_kind, title, prompt, output, args_json, summary, outcome, duration_ms, user_text, ts)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                turn_id,
                (i + 1) as i64,
                step.step_kind,
                step.title,
                step.prompt,
                step.output,
                step.args_json,
                step.summary,
                step.outcome,
                step.duration_ms,
                step.user_text,
                clock::now_iso(),
            ],
        )?;
    }
    tx.commit()?;
    Ok(turn_id)
}

/// Full trace of one turn (None = turn id unknown — pre-trace message).
pub fn turn_trace_get(conn: &Connection, turn_id: i64) -> rusqlite::Result<Option<TurnTraceRow>> {
    let turn = conn
        .query_row(
            "SELECT id, session_id, user_event_id, assistant_event_id, kind,
                    model_used, tool_label, filter_report, duration_ms,
                    user_text, reply_text, ts,
                    prompt_tokens_est, prompt_tokens_actual, completion_tokens,
                    cache_read_tokens, cache_write_tokens,
                    ttft_ms, ttft_steps, decode_ms, decode_tokens,
                    dropped_turns, error_kind, attempts
             FROM turn_trace WHERE id = ?1",
            params![turn_id],
            |r| {
                Ok(TurnTraceRow {
                    id: r.get(0)?,
                    session_id: r.get(1)?,
                    user_event_id: r.get(2)?,
                    assistant_event_id: r.get(3)?,
                    kind: r.get(4)?,
                    model_used: r.get::<_, i64>(5)? != 0,
                    tool_label: r.get(6)?,
                    filter_report: r.get(7)?,
                    duration_ms: r.get(8)?,
                    user_text: r.get(9)?,
                    reply_text: r.get(10)?,
                    ts: r.get(11)?,
                    prompt_tokens_est: r.get(12)?,
                    prompt_tokens_actual: r.get(13)?,
                    completion_tokens: r.get(14)?,
                    cache_read_tokens: r.get(15)?,
                    cache_write_tokens: r.get(16)?,
                    ttft_ms: r.get(17)?,
                    ttft_steps: r.get(18)?,
                    decode_ms: r.get(19)?,
                    decode_tokens: r.get(20)?,
                    dropped_turns: r.get(21)?,
                    error_kind: r.get(22)?,
                    attempts: r.get(23)?,
                    steps: Vec::new(),
                })
            },
        )
        .optional()?;
    let Some(mut turn) = turn else {
        return Ok(None);
    };
    let mut stmt = conn.prepare(
        "SELECT seq, step_kind, title, prompt, output, args_json, summary,
                outcome, duration_ms, user_text, ts
         FROM trace_steps WHERE turn_id = ?1 ORDER BY seq ASC",
    )?;
    turn.steps = stmt
        .query_map(params![turn_id], |r| {
            Ok(TraceStepRow {
                seq: r.get(0)?,
                step_kind: r.get(1)?,
                title: r.get(2)?,
                prompt: r.get(3)?,
                output: r.get(4)?,
                args_json: r.get(5)?,
                summary: r.get(6)?,
                outcome: r.get(7)?,
                duration_ms: r.get(8)?,
                user_text: r.get(9)?,
                ts: r.get(10)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(Some(turn))
}

/// Reverse lookup: which turn produced this dialogue event (either side).
/// Returns None for pre-trace messages.
pub fn turn_trace_find_by_event(conn: &Connection, event_id: i64) -> rusqlite::Result<Option<i64>> {
    conn.query_row(
        "SELECT id FROM turn_trace
         WHERE user_event_id = ?1 OR assistant_event_id = ?1
         ORDER BY id DESC LIMIT 1",
        params![event_id],
        |r| r.get(0),
    )
    .optional()
}

/// 上一轮 `trace_steps` 中的 `tool_call`（plan-context/v1 §5）。
///
/// 只取**最近一条** `turn_trace`；更早轮不回放。返回 `(name, summary)`，
/// 按 `seq` 升序，最多 `max` 条。无正文的 `tool_calls` 审计表故意不读。
pub fn last_turn_tool_calls(
    conn: &Connection,
    session_id: &str,
    max: usize,
) -> rusqlite::Result<Vec<(String, String)>> {
    if max == 0 {
        return Ok(Vec::new());
    }
    let turn_id: Option<i64> = conn
        .query_row(
            "SELECT id FROM turn_trace
             WHERE session_id = ?1
             ORDER BY id DESC LIMIT 1",
            params![session_id],
            |r| r.get(0),
        )
        .optional()?;
    let Some(turn_id) = turn_id else {
        return Ok(Vec::new());
    };
    let mut stmt = conn.prepare(
        "SELECT title, summary, outcome, args_json
         FROM trace_steps
         WHERE turn_id = ?1 AND step_kind = 'tool_call'
         ORDER BY seq ASC
         LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![turn_id, max as i64], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, Option<String>>(1)?,
            r.get::<_, Option<String>>(2)?,
            r.get::<_, Option<String>>(3)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (title, summary, outcome, args_json) = row?;
        let name = tool_name_from_title(&title);
        if name.is_empty() {
            continue;
        }
        let summary = prior_tool_summary(summary.as_deref(), outcome.as_deref(), args_json.as_deref());
        out.push((name, summary));
    }
    Ok(out)
}

fn tool_name_from_title(title: &str) -> String {
    // recorder 写 `工具调用 · {name}`；没有中点时退回整段 trim。
    title
        .rsplit('·')
        .next()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| title.trim())
        .to_string()
}

fn prior_tool_summary(summary: Option<&str>, outcome: Option<&str>, args_json: Option<&str>) -> String {
    if let Some(s) = summary.map(str::trim).filter(|s| !s.is_empty()) {
        return s.to_string();
    }
    if let Some(o) = outcome.map(str::trim).filter(|s| !s.is_empty()) {
        return o.to_string();
    }
    args_json
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(80).collect())
        .unwrap_or_default()
}
