//! Protected Resource Metadata + Authorization Server Metadata 发现。

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct ProtectedResourceMeta {
    #[serde(default)]
    pub resource: Option<String>,
    #[serde(default)]
    pub authorization_servers: Vec<String>,
    #[serde(default)]
    pub scopes_supported: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuthServerMeta {
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    #[serde(default)]
    pub code_challenge_methods_supported: Vec<String>,
    #[serde(default)]
    pub registration_endpoint: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DiscoveredAuth {
    pub resource: Option<String>,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub scopes_supported: Vec<String>,
}

fn http_get_json<T: for<'de> Deserialize<'de>>(url: &str) -> Result<T, String> {
    let resp = ureq::get(url)
        .set("Accept", "application/json")
        .call()
        .map_err(|e| format!("oauth_discover: {e}"))?;
    let body = resp.into_string().map_err(|e| format!("oauth_discover: {e}"))?;
    serde_json::from_str(&body).map_err(|e| format!("oauth_discover_json: {e}"))
}

/// 从 MCP URL 构造 RFC9728 well-known 候选（根路径优先，再带 path）。
pub fn protected_resource_urls(mcp_url: &str) -> Vec<String> {
    let Ok(u) = url::Url::parse(mcp_url) else {
        return Vec::new();
    };
    let origin = format!(
        "{}://{}",
        u.scheme(),
        u.host_str().unwrap_or_default()
    );
    let port = u
        .port()
        .map(|p| format!(":{p}"))
        .unwrap_or_default();
    let origin = if port.is_empty() {
        origin
    } else {
        format!(
            "{}://{}{}",
            u.scheme(),
            u.host_str().unwrap_or_default(),
            port
        )
    };
    let path = u.path().trim_end_matches('/');
    let mut out = vec![format!("{origin}/.well-known/oauth-protected-resource")];
    if !path.is_empty() && path != "/" {
        out.push(format!(
            "{origin}/.well-known/oauth-protected-resource{path}"
        ));
    }
    out
}

fn as_metadata_urls(issuer: &str) -> Vec<String> {
    let issuer = issuer.trim_end_matches('/');
    vec![
        format!("{issuer}/.well-known/oauth-authorization-server"),
        format!("{issuer}/.well-known/openid-configuration"),
    ]
}

pub fn discover(mcp_url: &str) -> Result<DiscoveredAuth, String> {
    let mut last_err = "oauth_no_prm".to_string();
    let mut prm: Option<ProtectedResourceMeta> = None;
    for u in protected_resource_urls(mcp_url) {
        match http_get_json::<ProtectedResourceMeta>(&u) {
            Ok(m) => {
                prm = Some(m);
                break;
            }
            Err(e) => last_err = e,
        }
    }
    let prm = prm.ok_or(last_err)?;
    let issuer = prm
        .authorization_servers
        .first()
        .cloned()
        .ok_or_else(|| "oauth_no_as".to_string())?;
    let mut as_meta: Option<AuthServerMeta> = None;
    let mut last_err = "oauth_no_as_meta".to_string();
    for u in as_metadata_urls(&issuer) {
        match http_get_json::<AuthServerMeta>(&u) {
            Ok(m) => {
                as_meta = Some(m);
                break;
            }
            Err(e) => last_err = e,
        }
    }
    let as_meta = as_meta.ok_or(last_err)?;
    if !as_meta
        .code_challenge_methods_supported
        .iter()
        .any(|m| m.eq_ignore_ascii_case("S256"))
    {
        return Err("oauth_pkce_required".into());
    }
    Ok(DiscoveredAuth {
        resource: prm.resource.or_else(|| Some(mcp_url.to_string())),
        authorization_endpoint: as_meta.authorization_endpoint,
        token_endpoint: as_meta.token_endpoint,
        scopes_supported: prm.scopes_supported,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prm_urls_include_root_and_path() {
        let urls = protected_resource_urls("https://mcp.example.com/v1/mcp");
        assert!(urls[0].ends_with("/.well-known/oauth-protected-resource"));
        assert!(urls.iter().any(|u| u.contains("/v1/mcp")));
    }
}
