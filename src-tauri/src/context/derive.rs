//! 从 `model_log` 折叠模型历史（plan-agent-seams M1）。
//! 预算仍由 [`super::build`] 负责。

use rusqlite::Connection;

use crate::memory::db::{self, LogRow};
use crate::persona::eval::Turn;

#[derive(Debug, Clone)]
pub struct ModelHistory {
    pub turns: Vec<Turn>,
    /// 每一轮收尾行的 `model_log.seq`，给压缩水位用。
    pub end_seqs: Vec<i64>,
}

pub fn load_model_history(conn: &Connection, session_id: &str) -> rusqlite::Result<ModelHistory> {
    db::backfill_if_empty(conn, session_id)?;
    let rows = db::rows(conn, session_id)?;
    Ok(fold(&rows))
}

pub fn fold(rows: &[LogRow]) -> ModelHistory {
    let upto = rows.iter().rev().find_map(|row| {
        if row.kind != "compaction" {
            return None;
        }
        serde_json::from_str::<serde_json::Value>(&row.payload)
            .ok()
            .and_then(|v| v.get("uptoSeq").and_then(|n| n.as_i64()))
    });
    let summary = rows.iter().rev().find_map(|row| {
        if row.kind != "compaction" {
            return None;
        }
        serde_json::from_str::<serde_json::Value>(&row.payload)
            .ok()
            .and_then(|v| v.get("summary").and_then(|s| s.as_str()).map(|s| s.to_string()))
    });
    let mut history = ModelHistory {
        turns: Vec::new(),
        end_seqs: Vec::new(),
    };
    if let (Some(seq), Some(text)) = (upto, summary) {
        if !text.is_empty() {
            history.turns.push(Turn {
                user: "（较早对话已压缩）".into(),
                assistant: text,
            });
            history.end_seqs.push(seq);
        }
    }
    let mut tools: Vec<String> = Vec::new();
    let mut pending_user: Option<String> = None;
    for row in rows {
        if upto.is_some_and(|n| row.seq <= n) {
            continue;
        }
        match row.kind.as_str() {
            "user" => pending_user = Some(text_of(&row.payload)),
            "assistant" => {
                let user = pending_user
                    .take()
                    .unwrap_or_else(|| "(盆栽主动说的)".into());
                let mut assistant = String::new();
                if !tools.is_empty() {
                    assistant.push_str(&tools.join("\n"));
                    assistant.push('\n');
                    tools.clear();
                }
                assistant.push_str(&text_of(&row.payload));
                history.turns.push(Turn { user, assistant });
                history.end_seqs.push(row.seq);
            }
            "tool_call" => tools.push(tool_line(&row.payload, true)),
            "tool_result" => tools.push(tool_line(&row.payload, false)),
            _ => {}
        }
    }
    history
}

fn text_of(payload: &str) -> String {
    serde_json::from_str::<serde_json::Value>(payload)
        .ok()
        .and_then(|v| v.get("text").and_then(|t| t.as_str()).map(|s| s.to_string()))
        .unwrap_or_default()
}

fn tool_line(payload: &str, call: bool) -> String {
    let v: serde_json::Value = serde_json::from_str(payload).unwrap_or(serde_json::Value::Null);
    let name = v.get("name").and_then(|n| n.as_str()).unwrap_or("");
    if call {
        let args = v.get("args").and_then(|n| n.as_str()).unwrap_or("");
        format!("[工具调用] {name} {args}")
    } else {
        let summary = v.get("summary").and_then(|n| n.as_str()).unwrap_or("");
        format!("[工具结果] {name} {summary}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::db::LogRow;

    #[test]
    fn compaction_hides_earlier_rows_and_keeps_tool_order() {
        let rows = vec![
            row(1, "user", r#"{"text":"旧"}"#),
            row(2, "assistant", r#"{"text":"旧答"}"#),
            row(3, "tool_call", r#"{"name":"fs_read","args":"path"}"#),
            row(4, "tool_result", r#"{"name":"fs_read","summary":"ok","ok":true}"#),
            row(5, "user", r#"{"text":"新"}"#),
            row(6, "assistant", r#"{"text":"新答"}"#),
            row(
                7,
                "compaction",
                r#"{"uptoSeq":2,"summary":"以前聊过旧话题"}"#,
            ),
        ];
        let folded = fold(&rows);
        assert!(folded.turns[0].assistant.contains("旧话题"));
        assert_eq!(folded.turns.len(), 2);
        assert!(folded.turns[1].assistant.contains("fs_read"));
        assert!(folded.turns[1].assistant.contains("path"));
        assert!(folded.turns[1].assistant.contains("新答"));
        assert!(!folded.turns.iter().any(|t| t.user == "旧"));
    }

    fn row(seq: i64, kind: &str, payload: &str) -> LogRow {
        LogRow {
            seq,
            kind: kind.into(),
            payload: payload.into(),
        }
    }
}
