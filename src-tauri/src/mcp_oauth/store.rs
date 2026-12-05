//! OAuth token / client_secret 本机文件存储（不出 IPC）。

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct OAuthSecrets {
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub token_type: Option<String>,
    /// Unix 秒；缺省视为未知（不主动当过期）。
    pub expires_at: Option<i64>,
    pub client_secret: Option<String>,
    pub scope: Option<String>,
    pub resource: Option<String>,
    pub authorization_endpoint: Option<String>,
    pub token_endpoint: Option<String>,
}

fn dir(app_data: &Path) -> PathBuf {
    app_data.join("mcp_oauth")
}

fn path(app_data: &Path, server_id: &str) -> PathBuf {
    // server_id 为 uuid；仍拒绝路径分隔符。
    let safe: String = server_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    dir(app_data).join(format!("{safe}.json"))
}

pub fn load(app_data: &Path, server_id: &str) -> OAuthSecrets {
    let p = path(app_data, server_id);
    fs::read_to_string(&p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(app_data: &Path, server_id: &str, secrets: &OAuthSecrets) -> Result<(), String> {
    let d = dir(app_data);
    fs::create_dir_all(&d).map_err(|e| format!("oauth_store: {e}"))?;
    let p = path(app_data, server_id);
    let json = serde_json::to_string_pretty(secrets).map_err(|e| e.to_string())?;
    fs::write(&p, json).map_err(|e| format!("oauth_store: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&p, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn clear(app_data: &Path, server_id: &str) -> Result<(), String> {
    let p = path(app_data, server_id);
    if p.exists() {
        fs::remove_file(&p).map_err(|e| format!("oauth_store: {e}"))?;
    }
    Ok(())
}

pub fn access_valid(secrets: &OAuthSecrets, now_secs: i64) -> bool {
    let Some(tok) = secrets.access_token.as_ref() else {
        return false;
    };
    if tok.is_empty() {
        return false;
    }
    match secrets.expires_at {
        Some(exp) => exp > now_secs + 30,
        None => true,
    }
}

pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_clear() {
        let dir = std::env::temp_dir().join(format!("bonsai_oauth_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let id = "srv-1";
        let mut s = OAuthSecrets {
            access_token: Some("at".into()),
            refresh_token: Some("rt".into()),
            expires_at: Some(now_unix() + 3600),
            ..Default::default()
        };
        save(&dir, id, &s).unwrap();
        let loaded = load(&dir, id);
        assert_eq!(loaded.access_token.as_deref(), Some("at"));
        assert!(access_valid(&loaded, now_unix()));
        s.expires_at = Some(now_unix() - 10);
        assert!(!access_valid(&s, now_unix()));
        clear(&dir, id).unwrap();
        assert!(load(&dir, id).access_token.is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}
