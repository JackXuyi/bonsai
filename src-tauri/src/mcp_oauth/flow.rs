//! 授权码 + PKCE 登录编排；`token_for_connect` 供 MCP 连接注入。

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use super::browser;
use super::callback::CallbackServer;
use super::discovery::{self, DiscoveredAuth};
use super::pkce;
use super::store::{self, access_valid, now_unix, OAuthSecrets};
use super::token::{self, ExchangeRequest, RefreshRequest};

const CALLBACK_WAIT: Duration = Duration::from_secs(180);

#[derive(Debug, Clone)]
pub struct LoginConfig {
    pub mcp_url: String,
    pub client_id: String,
    pub client_secret: Option<String>,
    pub scopes: Vec<String>,
    /// 若已缓存 endpoints，可跳过发现。
    pub authorization_endpoint: Option<String>,
    pub token_endpoint: Option<String>,
    pub resource: Option<String>,
}

pub fn login(app_data: &Path, server_id: &str, cfg: LoginConfig) -> Result<OAuthSecrets, String> {
    if cfg.client_id.trim().is_empty() {
        return Err("oauth_need_client_id".into());
    }
    let discovered = if let (Some(a), Some(t)) = (
        cfg.authorization_endpoint.clone(),
        cfg.token_endpoint.clone(),
    ) {
        DiscoveredAuth {
            resource: cfg.resource.clone().or_else(|| Some(cfg.mcp_url.clone())),
            authorization_endpoint: a,
            token_endpoint: t,
            scopes_supported: cfg.scopes.clone(),
        }
    } else {
        discovery::discover(&cfg.mcp_url)?
    };

    let pkce = pkce::generate_pkce()?;
    let state = pkce::generate_state()?;
    let cb = CallbackServer::bind()?;

    let mut scopes = cfg.scopes;
    if scopes.is_empty() {
        scopes = discovered.scopes_supported;
    }
    let scope = scopes.join(" ");
    let resource = cfg
        .resource
        .or(discovered.resource)
        .unwrap_or_else(|| cfg.mcp_url.clone());

    let mut auth_url = url::Url::parse(&discovered.authorization_endpoint)
        .map_err(|e| format!("oauth_auth_url: {e}"))?;
    {
        let mut q = auth_url.query_pairs_mut();
        q.append_pair("response_type", "code");
        q.append_pair("client_id", &cfg.client_id);
        q.append_pair("redirect_uri", &cb.redirect_uri);
        q.append_pair("state", &state);
        q.append_pair("code_challenge", &pkce.challenge);
        q.append_pair("code_challenge_method", "S256");
        if !scope.is_empty() {
            q.append_pair("scope", &scope);
        }
        q.append_pair("resource", &resource);
    }

    browser::open_url(auth_url.as_str())?;

    let redirect_uri = cb.redirect_uri.clone();
    let result = cb.wait(CALLBACK_WAIT)?;
    if let Some(err) = result.error {
        return Err(format!("oauth_denied:{err}"));
    }
    if result.state.as_deref() != Some(state.as_str()) {
        return Err("oauth_state_mismatch".into());
    }
    let code = result.code.ok_or_else(|| "oauth_no_code".to_string())?;

    let existing = store::load(app_data, server_id);
    let fresh = token::exchange_code(ExchangeRequest {
        token_endpoint: &discovered.token_endpoint,
        code: &code,
        redirect_uri: &redirect_uri,
        client_id: &cfg.client_id,
        client_secret: cfg
            .client_secret
            .as_deref()
            .or(existing.client_secret.as_deref()),
        code_verifier: &pkce.verifier,
        resource: Some(&resource),
    })?;

    let mut merged = token::merge_token_into(&existing, fresh);
    if let Some(s) = cfg.client_secret {
        merged.client_secret = Some(s);
    }
    merged.authorization_endpoint = Some(discovered.authorization_endpoint);
    merged.token_endpoint = Some(discovered.token_endpoint);
    merged.resource = Some(resource);
    if !scope.is_empty() {
        merged.scope = Some(scope);
    }
    store::save(app_data, server_id, &merged)?;
    Ok(merged)
}

pub fn logout(app_data: &Path, server_id: &str) -> Result<(), String> {
    store::clear(app_data, server_id)
}

/// 连接前取可用 access_token；过期则 refresh。
pub fn token_for_connect(
    app_data: &Path,
    server_id: &str,
    client_id: &str,
) -> Result<Option<String>, String> {
    let mut secrets = store::load(app_data, server_id);
    if secrets.access_token.is_none() && secrets.refresh_token.is_none() {
        return Ok(None);
    }
    if access_valid(&secrets, now_unix()) {
        return Ok(secrets.access_token);
    }
    let refresh = secrets
        .refresh_token
        .clone()
        .ok_or_else(|| "oauth_expired".to_string())?;
    let token_endpoint = secrets
        .token_endpoint
        .clone()
        .ok_or_else(|| "oauth_no_token_endpoint".to_string())?;
    if client_id.trim().is_empty() {
        return Err("oauth_need_client_id".into());
    }
    let fresh = token::refresh_token(RefreshRequest {
        token_endpoint: &token_endpoint,
        refresh_token: &refresh,
        client_id,
        client_secret: secrets.client_secret.as_deref(),
        resource: secrets.resource.as_deref(),
    })?;
    secrets = token::merge_token_into(&secrets, fresh);
    store::save(app_data, server_id, &secrets)?;
    Ok(secrets.access_token)
}

pub fn status_label(app_data: &Path, server_id: &str) -> &'static str {
    let s = store::load(app_data, server_id);
    if s.access_token.is_none() && s.refresh_token.is_none() {
        return "none";
    }
    if access_valid(&s, now_unix()) {
        "logged_in"
    } else if s.refresh_token.is_some() {
        "expired"
    } else {
        "expired"
    }
}

pub fn public_scope(app_data: &Path, server_id: &str) -> Option<String> {
    store::load(app_data, server_id).scope
}

/// 假 AS 单测用：解析 authorize query。
pub fn build_authorize_query(
    client_id: &str,
    redirect_uri: &str,
    state: &str,
    challenge: &str,
    scope: &str,
) -> HashMap<String, String> {
    let mut m = HashMap::new();
    m.insert("response_type".into(), "code".into());
    m.insert("client_id".into(), client_id.into());
    m.insert("redirect_uri".into(), redirect_uri.into());
    m.insert("state".into(), state.into());
    m.insert("code_challenge".into(), challenge.into());
    m.insert("code_challenge_method".into(), "S256".into());
    if !scope.is_empty() {
        m.insert("scope".into(), scope.into());
    }
    m
}
