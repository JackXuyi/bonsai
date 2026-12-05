//! MCP 连接 live 状态（plan-mcp-parity M1）：权威在内存，经事件推前端。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::Emitter;

/// 连接状态枚举（与前端 camelCase 对齐）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum McpConnStatus {
    Disconnected,
    Connecting,
    Ready,
    Degraded,
    Error,
}

impl McpConnStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disconnected => "disconnected",
            Self::Connecting => "connecting",
            Self::Ready => "ready",
            Self::Degraded => "degraded",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpServerStatusEvent {
    pub id: String,
    pub status: McpConnStatus,
    pub detail: Option<String>,
}

#[derive(Debug, Clone)]
struct Entry {
    status: McpConnStatus,
    detail: Option<String>,
}

#[derive(Default)]
pub struct ConnStatusStore {
    inner: Mutex<HashMap<String, Entry>>,
}

impl ConnStatusStore {
    pub fn get(&self, id: &str) -> Option<(McpConnStatus, Option<String>)> {
        let g = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        g.get(id).map(|e| (e.status, e.detail.clone()))
    }

    pub fn set(&self, id: &str, status: McpConnStatus, detail: Option<String>) {
        let mut g = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        g.insert(
            id.to_string(),
            Entry {
                status,
                detail,
            },
        );
    }

    pub fn clear(&self, id: &str) {
        let mut g = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        g.remove(id);
    }
}

/// 写入状态并可选 emit `mcp:server_status`。
pub fn publish(
    statuses: &ConnStatusStore,
    app: Option<&tauri::AppHandle>,
    id: &str,
    status: McpConnStatus,
    detail: Option<String>,
) {
    statuses.set(id, status, detail.clone());
    if let Some(app) = app {
        let _ = app.emit(
            "mcp:server_status",
            McpServerStatusEvent {
                id: id.to_string(),
                status,
                detail,
            },
        );
    }
}

pub fn publish_agent(
    agent: &super::state::AgentState,
    id: &str,
    status: McpConnStatus,
    detail: Option<String>,
) {
    publish(
        &agent.statuses,
        agent.app.as_ref(),
        id,
        status,
        detail,
    );
}

/// 列表展示用：有记录用记录；否则按 enabled + 连接池推断。
pub fn resolve_for_row(
    statuses: &ConnStatusStore,
    manager: &crate::mcp::McpManager,
    id: &str,
    enabled: bool,
) -> (McpConnStatus, Option<String>) {
    if let Some(e) = statuses.get(id) {
        return e;
    }
    if !enabled {
        return (McpConnStatus::Disconnected, None);
    }
    if manager.get(id).is_some() {
        (McpConnStatus::Ready, None)
    } else {
        (
            McpConnStatus::Error,
            Some("已启用但未连接".into()),
        )
    }
}

/// 供 AgentState 默认构造。
pub fn empty_store() -> Arc<ConnStatusStore> {
    Arc::new(ConnStatusStore::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_falls_back_when_empty() {
        let store = ConnStatusStore::default();
        let mgr = crate::mcp::McpManager::default();
        let (s, _) = resolve_for_row(&store, &mgr, "a", false);
        assert_eq!(s, McpConnStatus::Disconnected);
        let (s, d) = resolve_for_row(&store, &mgr, "a", true);
        assert_eq!(s, McpConnStatus::Error);
        assert!(d.is_some());
    }

    #[test]
    fn set_and_get_roundtrip() {
        let store = ConnStatusStore::default();
        store.set("x", McpConnStatus::Ready, None);
        assert_eq!(store.get("x").map(|e| e.0), Some(McpConnStatus::Ready));
        store.clear("x");
        assert!(store.get("x").is_none());
    }
}
