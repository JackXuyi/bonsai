//! MCP server rows, SQL, and Tauri admin commands.

use rusqlite::Connection;
use serde::Serialize;
use tauri::Manager;

use crate::agent_tools::{mask_secrets, ToolDescriptor};

use super::connect::connect_and_cache;
use super::now_conn;
use super::state::AgentState;

// ---------------------------------------------------------------- rows

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpServerRow {
    pub id: String,
    pub name: String,
    pub transport: String,
    pub command: Option<String>,
    pub args: Vec<String>,
    pub url: Option<String>,
    /// Masked view of headers_json (frontend never sees plaintext tokens).
    pub headers: Vec<(String, String)>,
    pub env: Vec<(String, String)>,
    pub enabled: bool,
    pub tool_count: usize,
    pub tool_cache_at: Option<String>,
    /// plan-mcp-parity M1：disconnected|connecting|ready|degraded|error
    pub status: String,
    pub status_detail: Option<String>,
    /// plan-mcp-parity M4：静态 OAuth client（secret 不下发）
    pub oauth_client_id: Option<String>,
    pub oauth_scopes: Option<String>,
    pub oauth_status: String,
    pub env_file: Option<String>,
}

pub(crate) fn row_from(conn: &Connection, id: &str) -> Result<RawRow, String> {
    conn.query_row(
        "SELECT id, name, transport, command, args_json, url, headers_json, env_json, enabled,
                tool_cache, tool_cache_at, oauth_client_id, oauth_scopes, env_file
         FROM mcp_servers WHERE id = ?1",
        [id],
        |r| raw_from_row(r),
    )
    .map_err(|_| "server_not_found".to_string())
}

#[derive(Debug, Clone)]
pub(crate) struct RawRow {
    pub id: String,
    pub name: String,
    pub transport: String,
    pub command: Option<String>,
    pub args_json: String,
    pub url: Option<String>,
    pub headers_json: String,
    pub env_json: String,
    pub enabled: bool,
    pub tool_cache: Option<String>,
    pub tool_cache_at: Option<String>,
    pub oauth_client_id: Option<String>,
    pub oauth_scopes: Option<String>,
    pub env_file: Option<String>,
}

fn raw_from_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<RawRow> {
    Ok(RawRow {
        id: r.get(0)?,
        name: r.get(1)?,
        transport: r.get(2)?,
        command: r.get(3)?,
        args_json: r.get(4)?,
        url: r.get(5)?,
        headers_json: r.get(6)?,
        env_json: r.get(7)?,
        enabled: r.get::<_, i64>(8)? != 0,
        tool_cache: r.get(9)?,
        tool_cache_at: r.get(10)?,
        oauth_client_id: r.get(11)?,
        oauth_scopes: r.get(12)?,
        env_file: r.get(13)?,
    })
}

pub(crate) fn parse_kv(json: &str) -> Vec<(String, String)> {
    serde_json::from_str::<std::collections::HashMap<String, String>>(json)
        .map(|m| m.into_iter().collect())
        .unwrap_or_default()
}

fn masked_kv(json: &str) -> Vec<(String, String)> {
    parse_kv(json)
        .into_iter()
        .map(|(k, v)| (k, mask_secrets(&v)))
        .collect()
}

/// Dedup key for auto-discovery (mcp_discover): must match
/// `DiscoveredServer::signature` byte-for-byte.
pub(crate) fn row_signature(r: &RawRow) -> String {
    if r.transport == "http" {
        format!("http|{}", r.url.clone().unwrap_or_default())
    } else {
        let args: Vec<String> = serde_json::from_str(&r.args_json).unwrap_or_default();
        format!(
            "stdio|{}|{}",
            r.command.clone().unwrap_or_default(),
            args.join("\u{1f}")
        )
    }
}

pub(crate) fn view(row: &RawRow, conn: &Connection, app_data: Option<&std::path::Path>) -> McpServerRow {
    let tool_count = row
        .tool_cache
        .as_ref()
        .and_then(|c| serde_json::from_str::<Vec<ToolDescriptor>>(c).ok())
        .map(|v| v.len())
        .unwrap_or(0);
    let _ = conn;
    let oauth_status = app_data
        .map(|p| crate::mcp_oauth::flow::status_label(p, &row.id).to_string())
        .unwrap_or_else(|| "none".into());
    McpServerRow {
        id: row.id.clone(),
        name: row.name.clone(),
        transport: row.transport.clone(),
        command: row.command.clone(),
        args: serde_json::from_str(&row.args_json).unwrap_or_default(),
        url: row.url.clone(),
        headers: masked_kv(&row.headers_json),
        env: masked_kv(&row.env_json),
        enabled: row.enabled,
        tool_count,
        tool_cache_at: row.tool_cache_at.clone(),
        status: "disconnected".into(),
        status_detail: None,
        oauth_client_id: row.oauth_client_id.clone(),
        oauth_scopes: row.oauth_scopes.clone(),
        oauth_status,
        env_file: row.env_file.clone(),
    }
}

// ---------------------------------------------------------------- SQL

pub(crate) fn list_raw(conn: &Connection) -> rusqlite::Result<Vec<RawRow>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, transport, command, args_json, url, headers_json, env_json, enabled,
                tool_cache, tool_cache_at, oauth_client_id, oauth_scopes, env_file
         FROM mcp_servers ORDER BY created_at, id",
    )?;
    let rows = stmt.query_map([], |r| raw_from_row(r))?;
    rows.collect()
}

pub(crate) fn insert_server(
    conn: &Connection,
    name: &str,
    transport: &str,
    command: Option<&str>,
    args: &[String],
    url: Option<&str>,
    headers: &[(String, String)],
    env: &[(String, String)],
) -> Result<String, String> {
    validate_transport(transport, command, url)?;
    let id = uuid_v4();
    conn.execute(
        "INSERT INTO mcp_servers
           (id, name, transport, command, args_json, url, headers_json, env_json, enabled, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0, ?9)",
        rusqlite::params![
            id,
            name,
            transport,
            command,
            serde_json::to_string(args).unwrap_or_default(),
            url,
            serde_json::to_string(&headers.iter().cloned().collect::<std::collections::HashMap<_, _>>())
                .unwrap_or_default(),
            serde_json::to_string(&env.iter().cloned().collect::<std::collections::HashMap<_, _>>())
                .unwrap_or_default(),
            crate::memory::clock::now_iso(),
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(id)
}

pub(crate) fn update_server(
    conn: &Connection,
    id: &str,
    name: &str,
    transport: &str,
    command: Option<&str>,
    args: &[String],
    url: Option<&str>,
    headers: &[(String, String)],
    env: &[(String, String)],
) -> Result<(), String> {
    validate_transport(transport, command, url)?;
    let n = conn
        .execute(
            "UPDATE mcp_servers SET name=?2, transport=?3, command=?4, args_json=?5, url=?6,
                    headers_json=?7, env_json=?8, enabled=0, tool_cache=NULL, tool_cache_at=NULL
             WHERE id=?1",
            rusqlite::params![
                id,
                name,
                transport,
                command,
                serde_json::to_string(args).unwrap_or_default(),
                url,
                serde_json::to_string(
                    &headers
                        .iter()
                        .cloned()
                        .collect::<std::collections::HashMap<_, _>>()
                )
                .unwrap_or_default(),
                serde_json::to_string(
                    &env.iter()
                        .cloned()
                        .collect::<std::collections::HashMap<_, _>>()
                )
                .unwrap_or_default(),
            ],
        )
        .map_err(|e| e.to_string())?;
    if n == 0 {
        // db 层 UPDATE 未命中 = 没这行（踩坑记录：静默落空）——显式报错。
        return Err("server_not_found".into());
    }
    Ok(())
}

fn validate_transport(
    transport: &str,
    command: Option<&str>,
    url: Option<&str>,
) -> Result<(), String> {
    match transport {
        "http" | "sse" => {
            let url = url.unwrap_or_default().trim();
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                return Err("bad_url".into());
            }
        }
        _ => {
            crate::mcp_stdio::validate_stdio_command(command.unwrap_or_default())?;
        }
    }
    Ok(())
}

pub(crate) fn set_oauth_meta(
    conn: &Connection,
    id: &str,
    client_id: Option<&str>,
    scopes: Option<&str>,
    env_file: Option<&str>,
) -> Result<(), String> {
    conn.execute(
        "UPDATE mcp_servers SET oauth_client_id=?2, oauth_scopes=?3, env_file=?4 WHERE id=?1",
        rusqlite::params![
            id,
            client_id.map(|s| s.trim()).filter(|s| !s.is_empty()),
            scopes.map(|s| s.trim()).filter(|s| !s.is_empty()),
            env_file.map(|s| s.trim()).filter(|s| !s.is_empty()),
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Compact uuid (no external crate: rand not in the tree; this is enough
/// entropy for a locally-stored config row).
pub(crate) fn uuid_v4() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id() as u128;
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst) as u128;
    let mut x = nanos ^ (pid << 64) ^ (seq << 96) ^ 0x9E3779B97F4A7C15;
    let mut hex = String::new();
    for i in 0..32 {
        if matches!(i, 8 | 12 | 16 | 20) {
            hex.push('-');
        }
        // xorshift-ish mixing per nibble
        if i % 4 == 0 && i > 0 {
            x = x.rotate_left(17) ^ 0xA5A5A5A5A5A5A5A5;
        }
        let nibble = ((x >> ((i % 16) * 4)) & 0xF) as u8;
        hex.push(std::char::from_digit(nibble as u32, 16).unwrap_or('0'));
    }
    hex
}

/// 任务卡 id（v12 外壳：tasks 表主键，纯本地标识）。
pub fn new_task_id() -> String {
    uuid_v4()
}

pub(crate) static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Refresh tool_cache for one server row (shared by toggle / test / startup
/// reconnect).
pub(crate) fn write_tool_cache(
    conn: &Connection,
    id: &str,
    descriptors: &[ToolDescriptor],
) -> Result<(), String> {
    conn.execute(
        "UPDATE mcp_servers SET tool_cache=?2, tool_cache_at=?3 WHERE id=?1",
        rusqlite::params![
            id,
            serde_json::to_string(&descriptors).unwrap_or_default(),
            crate::memory::clock::now_iso()
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

// ---------------------------------------------------------------- commands

#[tauri::command]
pub fn mcp_server_list(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, AgentState>,
) -> Result<Vec<McpServerRow>, String> {
    let conn = now_conn(&store)?;
    crate::market::repair_stale_mcp(&conn)?;
    Ok(list_raw(&conn)
        .map_err(|e| e.to_string())?
        .iter()
        .map(|r| {
            let mut row = view(r, &conn, Some(&agent.app_data));
            let (st, detail) = super::status::resolve_for_row(
                &agent.statuses,
                &agent.manager,
                &r.id,
                r.enabled,
            );
            row.status = st.as_str().to_string();
            row.status_detail = detail;
            row
        })
        .collect())
}

/// Save payload (frontend camelCase → snake here).
#[tauri::command]
pub fn mcp_server_save(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, AgentState>,
    id: Option<String>,
    name: String,
    transport: String,
    command: Option<String>,
    args: Option<Vec<String>>,
    url: Option<String>,
    headers: Option<Vec<(String, String)>>,
    env: Option<Vec<(String, String)>>,
    oauth_client_id: Option<String>,
    oauth_scopes: Option<String>,
    env_file: Option<String>,
    oauth_client_secret: Option<String>,
) -> Result<String, String> {
    let args = args.unwrap_or_default();
    let conn = now_conn(&store)?;
    let id = match id {
        Some(id) => {
            let row = row_from(&conn, &id)?;
            // env=None → 保留原值；headers 同样合并，避免脱敏回写擦掉 Authorization。
            let env = match env {
                None => parse_kv(&row.env_json),
                Some(incoming) => merge_env_update(&parse_kv(&row.env_json), &incoming),
            };
            let headers = match headers {
                None => parse_kv(&row.headers_json),
                Some(incoming) => merge_env_update(&parse_kv(&row.headers_json), &incoming),
            };
            update_server(
                &conn,
                &id,
                &name,
                &transport,
                command.as_deref(),
                &args,
                url.as_deref(),
                &headers,
                &env,
            )?;
            agent.manager.remove(&id); // config changed → old connection is stale
            super::status::publish_agent(
                &agent,
                &id,
                super::status::McpConnStatus::Disconnected,
                Some("配置已改，需重新启用".into()),
            );
            agent
                .logs
                .push(Some(&id), Some(&name), "save", "info", "配置已更新，连接已断开");
            id
        }
        None => insert_server(
            &conn,
            &name,
            &transport,
            command.as_deref(),
            &args,
            url.as_deref(),
            &headers.unwrap_or_default(),
            &env.unwrap_or_default(),
        )?,
    };
    set_oauth_meta(
        &conn,
        &id,
        oauth_client_id.as_deref(),
        oauth_scopes.as_deref(),
        env_file.as_deref(),
    )?;
    if let Some(secret) = oauth_client_secret {
        let t = secret.trim();
        if !t.is_empty() && !t.contains('•') {
            let mut s = crate::mcp_oauth::store::load(&agent.app_data, &id);
            s.client_secret = Some(t.to_string());
            crate::mcp_oauth::store::save(&agent.app_data, &id, &s)?;
        }
    }
    Ok(id)
}

pub(crate) fn merge_env_update(
    previous: &[(String, String)],
    incoming: &[(String, String)],
) -> Vec<(String, String)> {
    let mut map: std::collections::HashMap<String, String> = previous.iter().cloned().collect();
    for (k, v) in incoming {
        let t = v.trim();
        if t.is_empty() || t.contains('•') {
            map.entry(k.clone()).or_insert_with(String::new);
        } else {
            map.insert(k.clone(), t.to_string());
        }
    }
    map.into_iter().collect()
}

#[tauri::command]
pub fn mcp_server_remove(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, AgentState>,
    id: String,
) -> Result<(), String> {
    let conn = now_conn(&store)?;
    delete_server(&conn, &id)?;
    let _ = crate::mcp_oauth::flow::logout(&agent.app_data, &id);
    // Drop the live connection *after* the row is gone, so a failed delete
    // never leaves the pool pointing at nothing.
    agent.manager.remove(&id);
    agent.statuses.clear(&id);
    super::status::publish_agent(
        &agent,
        &id,
        super::status::McpConnStatus::Disconnected,
        None,
    );
    agent.logs.push(Some(&id), None, "remove", "info", "已删除");
    Ok(())
}

/// Delete one server row; a missing id is an explicit error (never a silent
/// no-op that leaves the UI showing a row that no longer exists).
pub(crate) fn delete_server(conn: &Connection, id: &str) -> Result<(), String> {
    let n = conn
        .execute("DELETE FROM mcp_servers WHERE id=?1", [id])
        .map_err(|e| e.to_string())?;
    if n == 0 {
        return Err("server_not_found".into());
    }
    Ok(())
}

/// Toggle runs a LIVE connect (up to CONNECT_TIMEOUT ≈10s on a dead server)
/// — spawn_blocking per the MAIN-THREAD RULE in dialogue.rs: a sync command
/// would freeze the whole app while the handshake runs.
#[tauri::command]
pub async fn mcp_server_toggle(
    app: tauri::AppHandle,
    id: String,
    enable: bool,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<crate::memory::MemoryStore>();
        let agent = app.state::<AgentState>();
        let conn = now_conn(&store)?;
        crate::market::repair_stale_mcp(&conn)?;
        if !enable {
            conn.execute("UPDATE mcp_servers SET enabled=0 WHERE id=?1", [&id])
                .map_err(|e| e.to_string())?;
            agent.manager.remove(&id);
            super::status::publish_agent(
                &agent,
                &id,
                super::status::McpConnStatus::Disconnected,
                None,
            );
            agent
                .logs
                .push(Some(&id), None, "toggle", "info", "已停用");
            return Ok(());
        }
        let row = row_from(&conn, &id)?;
        super::status::publish_agent(
            &agent,
            &id,
            super::status::McpConnStatus::Connecting,
            None,
        );
        agent.logs.push(
            Some(&id),
            Some(&row.name),
            "connect",
            "info",
            "开始连接…",
        );
        let hook = Some(super::protocol::protocol_hook(
            &agent,
            &id,
            &row.name,
            Some(&conn),
        ));
        match connect_and_cache(&conn, &row, hook, Some(&agent.app_data)) {
            Ok((client, descriptors)) => {
                conn.execute("UPDATE mcp_servers SET enabled=1 WHERE id=?1", [&id])
                    .map_err(|e| e.to_string())?;
                agent.manager.insert(id.clone(), client);
                super::status::publish_agent(
                    &agent,
                    &id,
                    super::status::McpConnStatus::Ready,
                    None,
                );
                agent.logs.push(
                    Some(&id),
                    Some(&row.name),
                    "list_tools",
                    "info",
                    &format!("就绪，{} 个工具", descriptors.len()),
                );
                Ok(())
            }
            Err(e) => {
                super::status::publish_agent(
                    &agent,
                    &id,
                    super::status::McpConnStatus::Error,
                    Some(e.clone()),
                );
                agent.logs.push(
                    Some(&id),
                    Some(&row.name),
                    "connect",
                    "error",
                    &e,
                );
                Err(e)
            }
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Connection test: connect + list, never flips `enabled`. Live connect
/// (≈10s timeout) → spawn_blocking (MAIN-THREAD RULE in dialogue.rs).
#[tauri::command]
pub async fn mcp_server_test(app: tauri::AppHandle, id: String) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<crate::memory::MemoryStore>();
        let agent = app.state::<AgentState>();
        let conn = now_conn(&store)?;
        crate::market::repair_stale_mcp(&conn)?;
        let row = row_from(&conn, &id)?;
        agent.logs.push(
            Some(&id),
            Some(&row.name),
            "connect",
            "info",
            "测试连接…",
        );
        let hook = Some(super::protocol::protocol_hook(
            &agent,
            &id,
            &row.name,
            Some(&conn),
        ));
        match connect_and_cache(&conn, &row, hook, Some(&agent.app_data)) {
            Ok((client, descriptors)) => {
                let count = descriptors.len();
                drop(client); // explicit shutdown — a test must not leave a process behind
                // 测试不改变 enabled；若已在池中则标 ready，否则只记日志。
                if row.enabled && agent.manager.get(&id).is_some() {
                    super::status::publish_agent(
                        &agent,
                        &id,
                        super::status::McpConnStatus::Ready,
                        None,
                    );
                }
                agent.logs.push(
                    Some(&id),
                    Some(&row.name),
                    "list_tools",
                    "info",
                    &format!("测试成功，{count} 个工具"),
                );
                Ok(count)
            }
            Err(e) => {
                if row.enabled {
                    super::status::publish_agent(
                        &agent,
                        &id,
                        super::status::McpConnStatus::Error,
                        Some(e.clone()),
                    );
                }
                agent.logs.push(
                    Some(&id),
                    Some(&row.name),
                    "connect",
                    "error",
                    &e,
                );
                Err(e)
            }
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Cached tool list (5-min TTL semantics: caller may refresh via toggle).
#[tauri::command]
pub fn mcp_server_tools(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    id: String,
) -> Result<Vec<ToolDescriptor>, String> {
    let conn = now_conn(&store)?;
    let row = row_from(&conn, &id)?;
    row.tool_cache
        .as_ref()
        .and_then(|c| serde_json::from_str::<Vec<ToolDescriptor>>(c).ok())
        .ok_or_else(|| "no_tool_cache".into())
}

/// Built-in tools for the settings page「内置工具」module. Reads the shared
/// registry (agent_tools::builtin_tools), no DB, no connection.
#[tauri::command]
pub fn builtin_tools_list() -> Result<Vec<ToolDescriptor>, String> {
    Ok(crate::agent_tools::builtin_tools())
}
