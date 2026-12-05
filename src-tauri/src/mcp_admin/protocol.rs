//! MCP Resources / Prompts 管理命令（plan-mcp-parity M3）。

use std::collections::HashMap;
use std::sync::Arc;

use serde::Serialize;
use tauri::Emitter;

use crate::mcp_handler::{ProtocolHook, ProtocolNotice};
use crate::mcp_ops::{
    prompt_cache_key, McpPromptItem, McpPromptRender, McpResourceItem, McpResourceQuote,
};

use super::now_conn;
use super::servers::list_raw;
use super::state::AgentState;
use super::TOOL_CACHE_TTL_SECS;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpProtocolNoticeEvent {
    pub kind: String,
    pub message: String,
    pub server_id: Option<String>,
    pub server_name: Option<String>,
}

/// 连接时挂上的协议钩子：写日志 + emit `mcp:protocol_notice` + elicit/roots broker。
pub fn protocol_hook(
    agent: &AgentState,
    server_id: &str,
    server_name: &str,
    conn: Option<&rusqlite::Connection>,
) -> ProtocolHook {
    if let Some(c) = conn {
        let paths = crate::mcp_roots::read_paths(c, server_id);
        if !paths.is_empty() {
            agent.roots.load_granted(server_id, paths);
        }
    }
    let logs = agent.logs.clone();
    let app = agent.app.clone();
    let sid = server_id.to_string();
    let sname = server_name.to_string();
    ProtocolHook {
        server_id: Some(sid.clone()),
        server_name: Some(sname.clone()),
        notify: Arc::new(move |n: ProtocolNotice| {
            logs.push(
                n.server_id.as_deref().or(Some(&sid)),
                n.server_name.as_deref().or(Some(&sname)),
                &n.kind,
                &n.level,
                &n.message,
            );
            // form/url elicitation 走 `mcp:elicitation`；roots 确认走 `mcp:roots_request`。
            // info 级进度只写日志，避免与对话框抢 toast。
            if n.level == "info" && (n.kind == "elicitation" || n.kind == "roots") {
                return;
            }
            if let Some(app) = &app {
                let _ = app.emit(
                    "mcp:protocol_notice",
                    McpProtocolNoticeEvent {
                        kind: n.kind,
                        message: n.message,
                        server_id: n.server_id.or_else(|| Some(sid.clone())),
                        server_name: n.server_name.or_else(|| Some(sname.clone())),
                    },
                );
            }
        }),
        elicit: Some(agent.elicit.clone()),
        roots: Some(agent.roots.clone()),
        app: agent.app.clone(),
    }
}

/// UI 回执 form/url elicitation（plan-mcp-parity v2）。
#[tauri::command]
pub fn mcp_elicitation_reply(
    agent: tauri::State<'_, AgentState>,
    id: u64,
    action: String,
    content: Option<serde_json::Value>,
) -> Result<bool, String> {
    agent.elicit.reply(id, &action, content)
}

/// 打开 URL elicitation 目标（系统浏览器；仅 http/https）。
#[tauri::command]
pub fn mcp_open_external_url(url: String) -> Result<(), String> {
    crate::mcp_oauth::browser::open_url(&url)
}

/// UI 回执 roots 确认；allow 时写 settings 并唤醒 handler。
#[tauri::command]
pub fn mcp_roots_reply(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, AgentState>,
    id: u64,
    allow: bool,
    paths: Option<Vec<String>>,
    server_id: Option<String>,
) -> Result<bool, String> {
    let cleaned = if allow {
        Some(crate::mcp_roots::validate_paths(&paths.unwrap_or_default())?)
    } else {
        None
    };
    let ok = agent.roots.reply(id, allow, cleaned.clone())?;
    if ok {
        if let (true, Some(sid), Some(p)) = (allow, server_id.as_deref(), cleaned.as_ref()) {
            let conn = now_conn(&store)?;
            crate::mcp_roots::write_paths(&conn, sid, p)?;
            agent.roots.set_granted(sid, p.clone());
        }
    }
    Ok(ok)
}

fn require_client(
    agent: &AgentState,
    server_id: &str,
) -> Result<std::sync::Arc<crate::mcp::McpClient>, String> {
    agent
        .manager
        .get(server_id)
        .ok_or_else(|| "mcp_not_connected".into())
}

#[tauri::command]
pub fn mcp_server_resources(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, AgentState>,
    server_id: String,
) -> Result<Vec<McpResourceItem>, String> {
    if let Ok(client) = require_client(&agent, &server_id) {
        return client.list_resource_items();
    }
    // 未连接：从 resource_cache 尽力还原（uri + name）。
    let conn = now_conn(&store)?;
    let key = crate::mcp_proto::cache_key(&server_id);
    let raw = crate::memory::db::get_setting(&conn, &key)
        .ok()
        .flatten()
        .unwrap_or_default();
    Ok(parse_resource_cache_lines(&raw))
}

#[tauri::command]
pub fn mcp_resource_quote(
    agent: tauri::State<'_, AgentState>,
    server_id: String,
    uri: String,
) -> Result<McpResourceQuote, String> {
    let client = require_client(&agent, &server_id)?;
    client.quote_resource(&uri)
}

#[tauri::command]
pub fn mcp_server_prompts(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, AgentState>,
    server_id: String,
) -> Result<Vec<McpPromptItem>, String> {
    if let Ok(client) = require_client(&agent, &server_id) {
        let items = client.list_prompt_items()?;
        // 刷新短缓存
        if let Ok(conn) = now_conn(&store) {
            if let Ok(json) = serde_json::to_string(&CachedPrompts {
                at: crate::memory::clock::now_iso(),
                items: items.clone(),
            }) {
                let _ = crate::memory::db::set_setting(&conn, &prompt_cache_key(&server_id), &json);
            }
        }
        return Ok(items);
    }
    let conn = now_conn(&store)?;
    read_prompt_cache(&conn, &server_id).ok_or_else(|| "mcp_not_connected".into())
}

#[tauri::command]
pub fn mcp_prompt_get(
    agent: tauri::State<'_, AgentState>,
    server_id: String,
    name: String,
    args: Option<HashMap<String, String>>,
) -> Result<McpPromptRender, String> {
    let client = require_client(&agent, &server_id)?;
    let map = args.map(|m| {
        m.into_iter()
            .map(|(k, v)| (k, serde_json::Value::String(v)))
            .collect::<serde_json::Map<_, _>>()
    });
    client.render_prompt(&name, map)
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct CachedPrompts {
    at: String,
    items: Vec<McpPromptItem>,
}

fn read_prompt_cache(
    conn: &rusqlite::Connection,
    server_id: &str,
) -> Option<Vec<McpPromptItem>> {
    let raw = crate::memory::db::get_setting(conn, &prompt_cache_key(server_id))
        .ok()
        .flatten()?;
    let cached: CachedPrompts = serde_json::from_str(&raw).ok()?;
    let age = age_secs(&cached.at)?;
    if age > TOOL_CACHE_TTL_SECS {
        return None;
    }
    Some(cached.items)
}

fn age_secs(iso: &str) -> Option<i64> {
    // 与 tool_cache 同量级：解析失败则视为过期。
    let then = chrono_like_secs(iso)?;
    let now = chrono_like_secs(&crate::memory::clock::now_iso())?;
    Some(now.saturating_sub(then))
}

fn chrono_like_secs(iso: &str) -> Option<i64> {
    // 期望 `YYYY-MM-DDTHH:MM:SS...`；用简易解析避免新依赖。
    // 与既有 `tool_cache_at` 用法一致：失败 → None。
    let s = iso.trim();
    if s.len() < 19 {
        return None;
    }
    let y: i64 = s.get(0..4)?.parse().ok()?;
    let mo: i64 = s.get(5..7)?.parse().ok()?;
    let d: i64 = s.get(8..10)?.parse().ok()?;
    let h: i64 = s.get(11..13)?.parse().ok()?;
    let mi: i64 = s.get(14..16)?.parse().ok()?;
    let sec: i64 = s.get(17..19)?.parse().ok()?;
    // 粗略 epoch 天数（非日历严谨，仅 TTL 比较用）
    Some((((y * 12 + mo) * 31 + d) * 24 + h) * 60 * 60 + mi * 60 + sec)
}

fn parse_resource_cache_lines(raw: &str) -> Vec<McpResourceItem> {
    let lines: Vec<String> = serde_json::from_str(raw).unwrap_or_default();
    lines
        .into_iter()
        .filter_map(|line| {
            // 格式：`{server}:{uri} {name}` 或 `{uri} {name}`
            let line = line.trim();
            if line.is_empty() {
                return None;
            }
            let (left, name) = match line.rsplit_once(' ') {
                Some((a, b)) => (a, b.to_string()),
                None => (line, line.to_string()),
            };
            let uri = left
                .split_once(':')
                .map(|(_, uri)| uri.to_string())
                .unwrap_or_else(|| left.to_string());
            // 上面 split 会误伤 `file://`；若含 `://` 则整段 left 当 uri。
            let uri = if left.contains("://") {
                // `server:file://...` → 去掉第一个 `server:`
                if let Some((prefix, rest)) = left.split_once(':') {
                    if prefix.contains('/') || prefix.contains('\\') {
                        left.to_string()
                    } else if rest.contains("://") {
                        rest.to_string()
                    } else {
                        left.to_string()
                    }
                } else {
                    left.to_string()
                }
            } else {
                uri
            };
            Some(McpResourceItem {
                uri,
                name,
                description: None,
                mime_type: None,
            })
        })
        .collect()
}

/// 连接成功后写 prompt 缓存（best-effort）。
pub(crate) fn write_prompt_cache(
    conn: &rusqlite::Connection,
    server_id: &str,
    client: &crate::mcp::McpClient,
) {
    let Ok(items) = client.list_prompt_items() else {
        return;
    };
    let Ok(json) = serde_json::to_string(&CachedPrompts {
        at: crate::memory::clock::now_iso(),
        items,
    }) else {
        return;
    };
    let _ = crate::memory::db::set_setting(conn, &prompt_cache_key(server_id), &json);
}

/// 已启用且已连接 server 的 resources+prompts 目录（Composer 面板）。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpProtocolServer {
    pub id: String,
    pub name: String,
    pub transport: String,
    pub connected: bool,
    pub resources: Vec<McpResourceItem>,
    pub prompts: Vec<McpPromptItem>,
}

#[tauri::command]
pub fn mcp_protocol_catalog(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, AgentState>,
) -> Result<Vec<McpProtocolServer>, String> {
    let conn = now_conn(&store)?;
    let mut out = Vec::new();
    for row in list_raw(&conn).map_err(|e| e.to_string())? {
        if !row.enabled {
            continue;
        }
        let connected = agent.manager.get(&row.id).is_some();
        let (resources, prompts) = if let Some(client) = agent.manager.get(&row.id) {
            (
                client.list_resource_items().unwrap_or_default(),
                client.list_prompt_items().unwrap_or_default(),
            )
        } else {
            let key = crate::mcp_proto::cache_key(&row.id);
            let raw = crate::memory::db::get_setting(&conn, &key)
                .ok()
                .flatten()
                .unwrap_or_default();
            (
                parse_resource_cache_lines(&raw),
                read_prompt_cache(&conn, &row.id).unwrap_or_default(),
            )
        };
        if resources.is_empty() && prompts.is_empty() {
            continue;
        }
        out.push(McpProtocolServer {
            id: row.id,
            name: row.name,
            transport: row.transport,
            connected,
            resources,
            prompts,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_cache_lines_basic() {
        let raw = r#"["fs:file:///tmp/a.txt notes","https://x/y doc"]"#;
        let items = parse_resource_cache_lines(raw);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].uri, "file:///tmp/a.txt");
        assert_eq!(items[0].name, "notes");
        assert_eq!(items[1].uri, "https://x/y");
        assert_eq!(items[1].name, "doc");
    }

    #[test]
    fn age_secs_compares() {
        let a = chrono_like_secs("2026-05-01T10:00:00Z").unwrap();
        let b = chrono_like_secs("2026-05-01T10:01:00Z").unwrap();
        assert_eq!(b - a, 60);
    }
}
