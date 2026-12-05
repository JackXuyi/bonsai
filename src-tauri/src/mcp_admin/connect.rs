//! 连接 + 缓存刷新（含 M4 插值 / OAuth token 注入）。从 servers 拆出以守 ≤700。

use std::path::Path;
use std::sync::Arc;

use rusqlite::Connection;

use crate::agent_tools::ToolDescriptor;
use crate::mcp::{McpClient, McpTransport};
use crate::mcp_handler::ProtocolHook;

use super::servers::{parse_kv, write_tool_cache, RawRow};

/// 仅建立连接并 list_tools（不持 DB 锁）；供并行重连使用。
pub(crate) fn connect_live(
    row: &RawRow,
    hook: Option<ProtocolHook>,
    app_data: Option<&Path>,
) -> Result<(Arc<McpClient>, Vec<ToolDescriptor>), String> {
    let home = crate::mcp_expand::home_dir();
    let mut env = crate::mcp_expand::expand_kv(&parse_kv(&row.env_json), &home);
    if let Some(ef) = row.env_file.as_deref().filter(|s| !s.trim().is_empty()) {
        let path = crate::mcp_expand::resolve_env_file(ef, &home);
        let _ = crate::mcp_expand::merge_env_file(&path, &mut env);
    }
    let missing: Vec<String> = env
        .iter()
        .filter(|(_, v)| v.trim().is_empty())
        .map(|(k, _)| k.clone())
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "{}:{}",
            crate::mcp::ERR_MISSING_ENV,
            missing.join(",")
        ));
    }
    let mut headers = crate::mcp_expand::expand_kv(&parse_kv(&row.headers_json), &home);
    if matches!(row.transport.as_str(), "http" | "sse") {
        if let Some(data) = app_data {
            let cid = row.oauth_client_id.as_deref().unwrap_or("");
            if let Ok(Some(tok)) = crate::mcp_oauth::token_for_connect(data, &row.id, cid) {
                headers.retain(|(k, _)| !k.eq_ignore_ascii_case("authorization"));
                headers.push(("Authorization".into(), format!("Bearer {tok}")));
            }
        }
    }
    let command = row
        .command
        .as_ref()
        .map(|c| crate::mcp_expand::expand_str(c, &home));
    let args: Vec<String> = serde_json::from_str::<Vec<String>>(&row.args_json)
        .unwrap_or_default()
        .into_iter()
        .map(|a| crate::mcp_expand::expand_str(&a, &home))
        .collect();
    let url = row
        .url
        .as_ref()
        .map(|u| crate::mcp_expand::expand_str(u, &home));
    let transport = McpTransport::from_parts(
        &row.transport,
        command.as_deref(),
        &args,
        url.as_deref(),
        &headers,
        &env,
    )?;
    let client = Arc::new(McpClient::connect_with(&transport, hook)?);
    let descriptors = client.list_tools()?;
    Ok((client, descriptors))
}

pub(crate) fn write_connect_caches(
    conn: &Connection,
    server_id: &str,
    client: &McpClient,
    descriptors: &[ToolDescriptor],
) {
    let _ = write_tool_cache(conn, server_id, descriptors);
    let key = crate::mcp_proto::cache_key(server_id);
    let previous = crate::memory::db::get_setting(conn, &key).ok().flatten();
    if let Some(value) = crate::mcp_proto::keep_previous(previous, client.resource_cache_json()) {
        let _ = crate::memory::db::set_setting(conn, &key, &value);
    }
    super::protocol::write_prompt_cache(conn, server_id, client);
}

/// Build a transport row → live client, refresh tool_cache. Used by toggle
/// / test；启动重连走并行 `connect_live` + `write_connect_caches`。
pub(crate) fn connect_and_cache(
    conn: &Connection,
    row: &RawRow,
    hook: Option<ProtocolHook>,
    app_data: Option<&Path>,
) -> Result<(Arc<McpClient>, Vec<ToolDescriptor>), String> {
    let (client, descriptors) = connect_live(row, hook, app_data)?;
    write_connect_caches(conn, &row.id, &client, &descriptors);
    Ok((client, descriptors))
}
