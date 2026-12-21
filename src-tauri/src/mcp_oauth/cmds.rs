//! Tauri OAuth 命令（密钥不下发前端）。

use serde::Serialize;
use tauri::{Emitter, Manager};

use crate::mcp_admin::servers::row_from;
use crate::mcp_admin::AgentState;

use super::flow::{self, LoginConfig};
use super::store;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpOAuthStatus {
    pub server_id: String,
    /// none | logged_in | expired
    pub status: String,
    pub scope: Option<String>,
    pub client_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpOAuthStatusEvent {
    pub server_id: String,
    pub status: String,
    pub detail: Option<String>,
}

fn emit_status(app: &tauri::AppHandle, server_id: &str, status: &str, detail: Option<String>) {
    let _ = app.emit(
        "mcp:oauth_status",
        McpOAuthStatusEvent {
            server_id: server_id.to_string(),
            status: status.to_string(),
            detail,
        },
    );
}

#[tauri::command]
pub fn mcp_oauth_status(
    store_mem: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, AgentState>,
    server_id: String,
) -> Result<McpOAuthStatus, String> {
    let row = {
        let conn = store_mem.inner().read_guard().map_err(|e| e.to_string())?;
        row_from(&conn, &server_id)?
    };
    let client_id = row.oauth_client_id.clone();
    Ok(McpOAuthStatus {
        status: flow::status_label(&agent.app_data, &server_id).to_string(),
        scope: flow::public_scope(&agent.app_data, &server_id)
            .or(row.oauth_scopes.clone()),
        client_id,
        server_id,
    })
}

/// 启动浏览器登录；阻塞至回调或超时（spawn_blocking 调用）。
#[tauri::command]
pub async fn mcp_oauth_login(app: tauri::AppHandle, server_id: String) -> Result<McpOAuthStatus, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store_mem = app.state::<crate::memory::MemoryStore>();
        let agent = app.state::<AgentState>();
        let row = {
            let conn = store_mem.inner().read_guard().map_err(|e| e.to_string())?;
            row_from(&conn, &server_id)?
        };
        if row.transport != "http" && row.transport != "sse" {
            return Err("oauth_http_only".into());
        }
        let url = row
            .url
            .clone()
            .filter(|u| !u.trim().is_empty())
            .ok_or_else(|| "oauth_need_url".to_string())?;
        let client_id = row
            .oauth_client_id
            .clone()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| "oauth_need_client_id".to_string())?;
        let scopes = row
            .oauth_scopes
            .as_deref()
            .unwrap_or("")
            .split_whitespace()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect::<Vec<_>>();

        emit_status(&app, &server_id, "logging_in", None);
        agent.logs.push(
            Some(&server_id),
            Some(&row.name),
            "oauth",
            "info",
            "打开浏览器登录…",
        );

        let existing = store::load(&agent.app_data, &server_id);
        let cfg = LoginConfig {
            mcp_url: url,
            client_id,
            client_secret: existing.client_secret,
            scopes,
            authorization_endpoint: existing.authorization_endpoint,
            token_endpoint: existing.token_endpoint,
            resource: existing.resource,
        };

        match flow::login(&agent.app_data, &server_id, cfg) {
            Ok(secrets) => {
                agent.logs.push(
                    Some(&server_id),
                    Some(&row.name),
                    "oauth",
                    "info",
                    "登录成功",
                );
                emit_status(&app, &server_id, "logged_in", secrets.scope.clone());
                Ok(McpOAuthStatus {
                    server_id: server_id.clone(),
                    status: "logged_in".into(),
                    scope: secrets.scope,
                    client_id: row.oauth_client_id,
                })
            }
            Err(e) => {
                agent.logs.push(
                    Some(&server_id),
                    Some(&row.name),
                    "oauth",
                    "error",
                    &e,
                );
                emit_status(&app, &server_id, "error", Some(e.clone()));
                Err(e)
            }
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn mcp_oauth_logout(
    agent: tauri::State<'_, AgentState>,
    app: tauri::AppHandle,
    server_id: String,
) -> Result<(), String> {
    flow::logout(&agent.app_data, &server_id)?;
    agent
        .logs
        .push(Some(&server_id), None, "oauth", "info", "已退出登录");
    emit_status(&app, &server_id, "none", None);
    Ok(())
}

/// 写入 client_secret（只写不读）。
#[tauri::command]
pub fn mcp_oauth_set_secret(
    agent: tauri::State<'_, AgentState>,
    server_id: String,
    client_secret: String,
) -> Result<(), String> {
    let mut s = store::load(&agent.app_data, &server_id);
    let t = client_secret.trim();
    if t.is_empty() || t.contains('•') {
        return Ok(());
    }
    s.client_secret = Some(t.to_string());
    store::save(&agent.app_data, &server_id, &s)
}
