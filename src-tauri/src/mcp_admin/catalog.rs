//! 已启用 MCP 工具目录（plan-mcp-parity M2）：与对话挂载同一过滤权威。

use serde::Serialize;

use crate::agent_tools::ToolDescriptor;

use super::now_conn;
use super::servers::list_raw;
use super::state::AgentState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpEnabledTool {
    pub name: String,
    pub summary: String,
    pub detail: String,
    pub access: String,
    pub remote: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpEnabledServer {
    pub id: String,
    pub name: String,
    pub transport: String,
    pub remote: bool,
    pub connected: bool,
    pub tools: Vec<McpEnabledTool>,
}

/// 与 `McpSource::mount` 一致：仅 enabled 且有 tool_cache 的 server。
pub(crate) fn build_catalog(
    agent: &AgentState,
    conn: &rusqlite::Connection,
) -> Result<Vec<McpEnabledServer>, String> {
    let mut out = Vec::new();
    for row in list_raw(conn).map_err(|e| e.to_string())? {
        if !row.enabled {
            continue;
        }
        let descriptors: Vec<ToolDescriptor> = row
            .tool_cache
            .as_ref()
            .and_then(|c| serde_json::from_str(c).ok())
            .unwrap_or_default();
        if descriptors.is_empty() {
            continue;
        }
        let remote = row.transport == "http";
        let connected = agent.manager.get(&row.id).is_some();
        let tools = descriptors
            .into_iter()
            .map(|d| McpEnabledTool {
                name: d.name,
                summary: d.summary,
                detail: d.detail,
                access: match d.access {
                    crate::agent_tools::ToolAccess::Read => "read".into(),
                    crate::agent_tools::ToolAccess::Ask => "ask".into(),
                    crate::agent_tools::ToolAccess::Forbidden => "forbidden".into(),
                },
                remote: remote || d.remote,
            })
            .collect();
        out.push(McpEnabledServer {
            id: row.id,
            name: row.name,
            transport: row.transport,
            remote,
            connected,
            tools,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

#[tauri::command]
pub fn mcp_enabled_catalog(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, AgentState>,
) -> Result<Vec<McpEnabledServer>, String> {
    let conn = now_conn(&store)?;
    build_catalog(&agent, &conn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp_admin::servers::insert_server;
    use crate::mcp_admin::tests::mem_conn;

    #[test]
    fn catalog_only_lists_enabled_with_cache() {
        let conn = mem_conn();
        let id = insert_server(
            &conn,
            "fs",
            "stdio",
            Some("npx"),
            &["-y".into()],
            None,
            &[],
            &[],
        )
        .unwrap();
        let agent = crate::mcp_admin::AgentState {
            manager: crate::mcp::McpManager::default(),
            app_data: std::env::temp_dir(),
            skills_dir: std::env::temp_dir(),
            approvals: std::sync::Arc::new(crate::mcp_admin::ApprovalBroker::default()),
            elicit: std::sync::Arc::new(crate::mcp_elicit::ElicitBroker::default()),
            roots: std::sync::Arc::new(crate::mcp_roots::RootsBroker::default()),
            session_allow: std::sync::Arc::new(crate::mcp_admin::SessionToolAllow::default()),
            statuses: crate::mcp_admin::status::empty_store(),
            logs: crate::mcp_admin::logs::empty_buffer(),
            app: None,
        };
        assert!(build_catalog(&agent, &conn).unwrap().is_empty());

        let cache = serde_json::json!([{
            "name": "list",
            "summary": "列目录",
            "detail": "{}",
            "kind": "mcp",
            "remote": false,
            "access": "read"
        }]);
        conn.execute(
            "UPDATE mcp_servers SET enabled=1, tool_cache=?2 WHERE id=?1",
            rusqlite::params![id, cache.to_string()],
        )
        .unwrap();
        let cat = build_catalog(&agent, &conn).unwrap();
        assert_eq!(cat.len(), 1);
        assert_eq!(cat[0].tools.len(), 1);
        assert_eq!(cat[0].tools[0].name, "list");
        assert!(!cat[0].connected);
    }
}
