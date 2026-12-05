//! MCP 运行日志（plan-mcp-parity M1）：内存环形缓冲，强制脱敏。

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use serde::Serialize;

use crate::agent_tools::mask_secrets;

const CAP: usize = 500;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpLogEntry {
    pub id: u64,
    pub at: String,
    pub server_id: Option<String>,
    pub server_name: Option<String>,
    pub kind: String,
    pub level: String,
    pub message: String,
}

#[derive(Default)]
struct Inner {
    next_id: u64,
    entries: VecDeque<McpLogEntry>,
}

#[derive(Default)]
pub struct McpLogBuffer {
    inner: Mutex<Inner>,
}

impl McpLogBuffer {
    pub fn push(
        &self,
        server_id: Option<&str>,
        server_name: Option<&str>,
        kind: &str,
        level: &str,
        message: &str,
    ) {
        let mut g = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        g.next_id = g.next_id.saturating_add(1);
        let entry = McpLogEntry {
            id: g.next_id,
            at: crate::memory::clock::now_iso(),
            server_id: server_id.map(|s| s.to_string()),
            server_name: server_name.map(|s| s.to_string()),
            kind: kind.to_string(),
            level: level.to_string(),
            message: redact_message(message),
        };
        if g.entries.len() >= CAP {
            g.entries.pop_front();
        }
        g.entries.push_back(entry);
    }

    pub fn list(&self, server_id: Option<&str>, limit: usize) -> Vec<McpLogEntry> {
        let g = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let lim = limit.clamp(1, CAP);
        g.entries
            .iter()
            .rev()
            .filter(|e| match server_id {
                Some(id) => e.server_id.as_deref() == Some(id),
                None => true,
            })
            .take(lim)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect()
    }

    pub fn clear(&self) {
        let mut g = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        g.entries.clear();
    }
}

/// 去掉常见密钥形态；再跑一遍 mask_secrets。
pub(crate) fn redact_message(raw: &str) -> String {
    let mut s = raw.to_string();
    // Authorization: Bearer …
    if let Some(i) = s.to_ascii_lowercase().find("authorization") {
        if let Some(rest) = s.get(i..) {
            let cut = rest
                .find(['\n', ',', ';', '}'])
                .map(|n| i + n)
                .unwrap_or(s.len());
            s.replace_range(i..cut, "authorization:***");
        }
    }
    // env 赋值片段 KEY=value
    for key in ["TOKEN", "SECRET", "PASSWORD", "API_KEY", "OPENAI_API_KEY"] {
        if let Some(i) = s.find(key) {
            if let Some(eq) = s[i..].find('=') {
                let start = i + eq + 1;
                let end = s[start..]
                    .find(|c: char| c.is_whitespace() || c == ',' || c == '"' || c == '\'')
                    .map(|n| start + n)
                    .unwrap_or(s.len());
                if end > start {
                    s.replace_range(start..end, "***");
                }
            }
        }
    }
    mask_secrets(&s)
}

pub fn empty_buffer() -> Arc<McpLogBuffer> {
    Arc::new(McpLogBuffer::default())
}

#[tauri::command]
pub fn mcp_logs_list(
    agent: tauri::State<'_, super::state::AgentState>,
    server_id: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<McpLogEntry>, String> {
    Ok(agent
        .logs
        .list(server_id.as_deref(), limit.unwrap_or(200)))
}

#[tauri::command]
pub fn mcp_logs_clear(agent: tauri::State<'_, super::state::AgentState>) -> Result<(), String> {
    agent.logs.clear();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_caps_and_filters() {
        let buf = McpLogBuffer::default();
        for i in 0..10 {
            buf.push(Some("a"), Some("A"), "connect", "info", &format!("n={i}"));
        }
        buf.push(Some("b"), Some("B"), "call_tool", "error", "fail");
        let all = buf.list(None, 100);
        assert_eq!(all.len(), 11);
        let only_b = buf.list(Some("b"), 100);
        assert_eq!(only_b.len(), 1);
        assert_eq!(only_b[0].server_id.as_deref(), Some("b"));
    }

    #[test]
    fn redact_strips_bearer_and_env() {
        let out = redact_message("Authorization: Bearer super-secret-token PATH=1");
        assert!(!out.contains("super-secret"));
        assert!(out.contains("***"));
        let out2 = redact_message("API_KEY=abcd1234 ok");
        assert!(!out2.contains("abcd1234"));
    }
}
