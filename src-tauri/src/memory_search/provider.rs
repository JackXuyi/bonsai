//! ToolProvider for the built-in memory_search tool.

use chrono::NaiveDate;
use rusqlite::Connection;

use crate::agent_tools::{
    ToolAccess, ToolCall, ToolDescriptor, ToolKind, ToolOutput, ToolProvider,
};

use super::search::{recall, recall_in_window};

// ---------------------------------------------------------------- provider

/// Single-source descriptor for the built-in memory recall tool. Both the
/// provider (model-facing catalog) and the settings-page registry
/// (`agent_tools::builtin_tools` → `builtin_tools_list`) read from here, so
/// the model's view and the UI's view can never drift.
pub fn builtin_descriptor() -> ToolDescriptor {
    ToolDescriptor {
        name: "memory_search".into(),
        summary: "翻找过往聊天与长期记忆（不是日程/邮件/本机屏幕；本地）".into(),
        detail: r#"{"type":"object","properties":{"query":{"type":"string","description":"用户原话，日期与关键词由系统解析；给了 date_from/date_to 时可省"},"date_from":{"type":"string","description":"显式开始日期 YYYY-MM-DD（含）；给出日期时按整窗扫描，忽略关键词。date_from 与 date_to 成对给出，可与 query 二选一"},"date_to":{"type":"string","description":"显式结束日期 YYYY-MM-DD（含）"}}}"#.into(),
        kind: ToolKind::Builtin,
        remote: false,
        access: ToolAccess::Read,
    }
}

/// The built-in tool. Prompt-only kinds answer `unsupported` in `execute`;
/// this one overrides `execute_with_conn` because it reads the memory store
/// directly (the pipeline always holds the connection).
pub struct MemorySearchProvider;

impl ToolProvider for MemorySearchProvider {
    fn descriptors(&self) -> Vec<ToolDescriptor> {
        vec![builtin_descriptor()]
    }

    fn execute(&self, _call: &ToolCall) -> Result<ToolOutput, String> {
        Err("unsupported".into())
    }

    fn needs_conn(&self) -> bool {
        true // the LIKE scan reads the store directly — audited locks for us
    }

    fn execute_with_conn(&self, conn: &Connection, call: &ToolCall) -> Result<ToolOutput, String> {
        let query = call
            .args
            .get("query")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        // Explicit date window wins over query-text parsing (inclusive both
        // ends → exclusive end inside the scan). Garbled dates fall back to
        // the deterministic parse of the query, then the trailing week.
        let parse_d = |k: &str| {
            call.args
                .get(k)
                .and_then(|v| v.as_str())
                .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
        };
        let recall = match (parse_d("date_from"), parse_d("date_to")) {
            (Some(from), Some(to)) if to >= from => {
                recall_in_window(conn, from, to.succ_opt().unwrap_or(to))
            }
            _ => recall(conn, query),
        };
        Ok(ToolOutput {
            display: Vec::new(),
            summary: recall.summary(),
            full: recall.full(),
            images: Vec::new(),
        })
    }
}
