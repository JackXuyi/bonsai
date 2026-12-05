//! 授权码兑换与 refresh_token 刷新。

use serde::Deserialize;

use super::store::{now_unix, OAuthSecrets};

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    token_type: Option<String>,
    #[serde(default)]
    expires_in: Option<i64>,
    #[serde(default)]
    scope: Option<String>,
}

pub struct ExchangeRequest<'a> {
    pub token_endpoint: &'a str,
    pub code: &'a str,
    pub redirect_uri: &'a str,
    pub client_id: &'a str,
    pub client_secret: Option<&'a str>,
    pub code_verifier: &'a str,
    pub resource: Option<&'a str>,
}

pub struct RefreshRequest<'a> {
    pub token_endpoint: &'a str,
    pub refresh_token: &'a str,
    pub client_id: &'a str,
    pub client_secret: Option<&'a str>,
    pub resource: Option<&'a str>,
}

pub fn exchange_code(req: ExchangeRequest<'_>) -> Result<OAuthSecrets, String> {
    let mut pairs: Vec<(&str, &str)> = vec![
        ("grant_type", "authorization_code"),
        ("code", req.code),
        ("redirect_uri", req.redirect_uri),
        ("client_id", req.client_id),
        ("code_verifier", req.code_verifier),
    ];
    if let Some(s) = req.client_secret {
        pairs.push(("client_secret", s));
    }
    if let Some(r) = req.resource {
        pairs.push(("resource", r));
    }
    post_token(req.token_endpoint, &pairs, None)
}

pub fn refresh_token(req: RefreshRequest<'_>) -> Result<OAuthSecrets, String> {
    let mut pairs: Vec<(&str, &str)> = vec![
        ("grant_type", "refresh_token"),
        ("refresh_token", req.refresh_token),
        ("client_id", req.client_id),
    ];
    if let Some(s) = req.client_secret {
        pairs.push(("client_secret", s));
    }
    if let Some(r) = req.resource {
        pairs.push(("resource", r));
    }
    let prev_refresh = req.refresh_token;
    let mut secrets = post_token(req.token_endpoint, &pairs, Some(prev_refresh))?;
    if secrets.refresh_token.is_none() {
        secrets.refresh_token = Some(prev_refresh.to_string());
    }
    Ok(secrets)
}

fn post_token(
    endpoint: &str,
    form: &[(&str, &str)],
    keep_refresh: Option<&str>,
) -> Result<OAuthSecrets, String> {
    let resp = ureq::post(endpoint)
        .set("Accept", "application/json")
        .send_form(form)
        .map_err(|e| format!("oauth_token: {e}"))?;
    let body = resp.into_string().map_err(|e| format!("oauth_token: {e}"))?;
    let tr: TokenResponse =
        serde_json::from_str(&body).map_err(|e| format!("oauth_token_json: {e}"))?;
    let expires_at = tr.expires_in.map(|s| now_unix() + s);
    Ok(OAuthSecrets {
        access_token: Some(tr.access_token),
        refresh_token: tr.refresh_token.or_else(|| keep_refresh.map(|s| s.to_string())),
        token_type: tr.token_type.or_else(|| Some("Bearer".into())),
        expires_at,
        client_secret: None,
        scope: tr.scope,
        resource: None,
        authorization_endpoint: None,
        token_endpoint: None,
    })
}

/// 纯函数：合并兑换结果到既有 secrets（保留 client_secret / endpoints）。
pub fn merge_token_into(base: &OAuthSecrets, fresh: OAuthSecrets) -> OAuthSecrets {
    OAuthSecrets {
        access_token: fresh.access_token,
        refresh_token: fresh.refresh_token.or_else(|| base.refresh_token.clone()),
        token_type: fresh.token_type.or_else(|| base.token_type.clone()),
        expires_at: fresh.expires_at.or(base.expires_at),
        client_secret: base.client_secret.clone(),
        scope: fresh.scope.or_else(|| base.scope.clone()),
        resource: base.resource.clone(),
        authorization_endpoint: base.authorization_endpoint.clone(),
        token_endpoint: base.token_endpoint.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_keeps_secret_and_endpoints() {
        let base = OAuthSecrets {
            client_secret: Some("sec".into()),
            authorization_endpoint: Some("https://as/auth".into()),
            token_endpoint: Some("https://as/token".into()),
            refresh_token: Some("old_rt".into()),
            ..Default::default()
        };
        let fresh = OAuthSecrets {
            access_token: Some("at".into()),
            refresh_token: None,
            expires_at: Some(99),
            ..Default::default()
        };
        let m = merge_token_into(&base, fresh);
        assert_eq!(m.access_token.as_deref(), Some("at"));
        assert_eq!(m.refresh_token.as_deref(), Some("old_rt"));
        assert_eq!(m.client_secret.as_deref(), Some("sec"));
        assert_eq!(m.token_endpoint.as_deref(), Some("https://as/token"));
    }
}
