//! 模型可见历史（plan-agent-seams D3）。不进 `events`，巩固不读。

use rusqlite::{params, Connection, OptionalExtension};

use crate::agent_tools::mask_secrets;
use crate::memory::clock;

#[derive(Debug, Clone)]
pub struct LogRow {
    pub seq: i64,
    pub kind: String,
    pub payload: String,
}

pub fn append(
    conn: &Connection,
    session_id: &str,
    kind: &str,
    payload: &str,
) -> rusqlite::Result<()> {
    if session_id.is_empty() || session_id == super::PROACTIVE_SESSION_ID {
        return Ok(());
    }
    let payload = mask_secrets(payload);
    conn.execute(
        "INSERT INTO model_log (session_id, seq, kind, payload, ts)
         VALUES (?1,
                 COALESCE((SELECT MAX(seq) FROM model_log WHERE session_id = ?1), 0) + 1,
                 ?2, ?3, ?4)",
        params![session_id, kind, payload, clock::now_iso()],
    )?;
    Ok(())
}

pub fn append_text(
    conn: &Connection,
    session_id: &str,
    kind: &str,
    text: &str,
) -> rusqlite::Result<()> {
    let payload = serde_json::json!({ "text": text }).to_string();
    append(conn, session_id, kind, &payload)
}

pub fn append_tool(
    conn: &Connection,
    session_id: &str,
    name: &str,
    args_summary: &str,
    result_summary: &str,
    ok: bool,
) -> rusqlite::Result<()> {
    let call = serde_json::json!({ "name": name, "args": args_summary }).to_string();
    append(conn, session_id, "tool_call", &call)?;
    let result = serde_json::json!({
        "name": name,
        "summary": result_summary,
        "ok": ok
    })
    .to_string();
    append(conn, session_id, "tool_result", &result)
}

pub fn rows(conn: &Connection, session_id: &str) -> rusqlite::Result<Vec<LogRow>> {
    let mut stmt = conn.prepare(
        "SELECT seq, kind, payload FROM model_log
          WHERE session_id = ?1 ORDER BY seq ASC",
    )?;
    let mapped = stmt.query_map(params![session_id], |r| {
        Ok(LogRow {
            seq: r.get(0)?,
            kind: r.get(1)?,
            payload: r.get(2)?,
        })
    })?;
    mapped.collect()
}

/// 旧会话第一次被模型读取时，把已有 user/assistant 对话抄进来。
/// 抄不出当年没落库的工具消息。
pub fn backfill_if_empty(conn: &Connection, session_id: &str) -> rusqlite::Result<()> {
    if session_id.is_empty() || session_id == super::PROACTIVE_SESSION_ID {
        return Ok(());
    }
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM model_log WHERE session_id = ?1",
        params![session_id],
        |r| r.get(0),
    )?;
    if n > 0 {
        return Ok(());
    }
    let mut stmt = conn.prepare(
        "SELECT role, content FROM events
          WHERE session_id = ?1 AND kind = 'dialogue'
            AND role IN ('user', 'assistant')
          ORDER BY id ASC",
    )?;
    let existing: Vec<(String, String)> = stmt
        .query_map(params![session_id], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    for (role, content) in existing {
        append_text(conn, session_id, &role, &content)?;
    }
    Ok(())
}

pub fn compact(
    conn: &Connection,
    session_id: &str,
    upto_seq: i64,
    summary: &str,
) -> rusqlite::Result<()> {
    let current = latest_upto(conn, session_id)?;
    if current.is_some_and(|n| upto_seq <= n) {
        return Ok(());
    }
    let payload = serde_json::json!({
        "uptoSeq": upto_seq,
        "summary": summary
    })
    .to_string();
    append(conn, session_id, "compaction", &payload)
}

pub fn latest_upto(conn: &Connection, session_id: &str) -> rusqlite::Result<Option<i64>> {
    let raw: Option<String> = conn
        .query_row(
            "SELECT payload FROM model_log
              WHERE session_id = ?1 AND kind = 'compaction'
              ORDER BY seq DESC LIMIT 1",
            params![session_id],
            |r| r.get(0),
        )
        .optional()?;
    Ok(raw.and_then(|p| {
        serde_json::from_str::<serde_json::Value>(&p)
            .ok()
            .and_then(|v| v.get("uptoSeq").and_then(|n| n.as_i64()))
    }))
}

pub fn session_workspace(conn: &Connection, session_id: &str) -> Option<std::path::PathBuf> {
    if session_id.is_empty() {
        return None;
    }
    let raw: Option<String> = conn
        .query_row(
            "SELECT workspace FROM sessions WHERE id = ?1",
            params![session_id],
            |r| r.get(0),
        )
        .optional()
        .ok()
        .flatten()
        .flatten();
    raw.map(std::path::PathBuf::from)
}

pub fn session_preset(conn: &Connection, session_id: &str) -> String {
    if session_id.is_empty() {
        return "standard".into();
    }
    conn.query_row(
        "SELECT tool_preset FROM sessions WHERE id = ?1",
        params![session_id],
        |r| r.get::<_, String>(0),
    )
    .unwrap_or_else(|_| "standard".into())
}

/// 会话运行模式：`ask` | `plan` | `do`（缺省 / 非法 → `do`）。
pub fn session_run_mode(conn: &Connection, session_id: &str) -> String {
    if session_id.is_empty() {
        return "do".into();
    }
    conn.query_row(
        "SELECT run_mode FROM sessions WHERE id = ?1",
        params![session_id],
        |r| r.get::<_, String>(0),
    )
    .ok()
    .map(|m| match m.as_str() {
        "ask" | "plan" | "do" => m,
        _ => "do".into(),
    })
    .unwrap_or_else(|| "do".into())
}
