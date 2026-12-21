//! 种子解析、可选在线刷新、磁盘缓存。

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::{ERR_BAD_SCHEMA, ERR_UNREACHABLE, SEED_INDEX};

const DEFAULT_TTL_SECS: u64 = 6 * 3600;
const FETCH_TIMEOUT: Duration = Duration::from_secs(15);
const UA: &str = "bonsai-market/0.1";

/// 编译期白名单 host（可被 settings 覆盖，覆盖须 UI 明示）。
pub const DEFAULT_CATALOG_HOSTS: &[&str] = &["raw.githubusercontent.com", "cdn.jsdelivr.net"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub schema: u32,
    pub updated_at: String,
    pub items: Vec<CatalogItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CatalogItem {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub summary: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub risk: String,
    pub version: String,
    pub publisher: String,
    #[serde(default)]
    pub homepage: String,
    pub install: InstallSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InstallSpec {
    #[serde(default)]
    pub transport: Option<String>,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env_keys: Vec<String>,
    #[serde(default)]
    pub requires_user_fields: Vec<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub discover_hint: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CatalogSource {
    Seed,
    Cache,
    Network,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadedCatalog {
    pub catalog: Catalog,
    pub source: CatalogSource,
    pub fetched_at: Option<String>,
    /// 在线刷新失败时非空；仍返回 seed/cache，不静默空目录。
    pub refresh_error: Option<String>,
}

pub fn parse_catalog(json: &str) -> Result<Catalog, String> {
    let cat: Catalog =
        serde_json::from_str(json).map_err(|_| ERR_BAD_SCHEMA.to_string())?;
    if cat.schema != 1 {
        return Err(ERR_BAD_SCHEMA.into());
    }
    if cat.items.is_empty() {
        return Err(ERR_BAD_SCHEMA.into());
    }
    for it in &cat.items {
        if it.id.trim().is_empty() || it.name.trim().is_empty() {
            return Err(ERR_BAD_SCHEMA.into());
        }
        if it.kind != "mcp" && it.kind != "skill" {
            return Err(ERR_BAD_SCHEMA.into());
        }
    }
    Ok(cat)
}

pub fn seed_catalog() -> Catalog {
    parse_catalog(SEED_INDEX).expect("bundled market seed must parse")
}

fn cache_dir(app_data: &Path) -> PathBuf {
    app_data.join("market").join("cache")
}

fn cache_paths(app_data: &Path) -> (PathBuf, PathBuf) {
    let dir = cache_dir(app_data);
    (dir.join("index.json"), dir.join("fetched_at.txt"))
}

pub fn read_cache(app_data: &Path, ttl_secs: u64) -> Option<(Catalog, String, bool)> {
    let (index, stamp) = cache_paths(app_data);
    let json = fs::read_to_string(&index).ok()?;
    let cat = parse_catalog(&json).ok()?;
    let fetched_at = fs::read_to_string(&stamp).unwrap_or_default();
    let fresh = cache_fresh(&fetched_at, ttl_secs);
    Some((cat, fetched_at, fresh))
}

fn cache_fresh(fetched_at: &str, ttl_secs: u64) -> bool {
    let Ok(secs) = fetched_at.trim().parse::<u64>() else {
        return false;
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    now.saturating_sub(secs) <= ttl_secs
}

pub fn write_cache(app_data: &Path, json: &str) -> Result<String, String> {
    let dir = cache_dir(app_data);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let (index, stamp) = cache_paths(app_data);
    fs::write(&index, json).map_err(|e| e.to_string())?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
        .to_string();
    fs::write(&stamp, &now).map_err(|e| e.to_string())?;
    Ok(now)
}

fn host_allowed(url: &str, extra: Option<&str>) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split('/').next().unwrap_or("");
    if DEFAULT_CATALOG_HOSTS.contains(&host) {
        return true;
    }
    if let Some(extra) = extra {
        if let Some(eh) = extra
            .strip_prefix("https://")
            .and_then(|r| r.split('/').next())
        {
            return eh == host;
        }
    }
    false
}

pub fn fetch_remote(url: &str) -> Result<String, String> {
    let mut current = crate::webtools::validate_url(url).map_err(|_| ERR_UNREACHABLE.to_string())?;
    if current.scheme() != "https" {
        return Err(ERR_UNREACHABLE.into());
    }
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(FETCH_TIMEOUT)
        .timeout_read(FETCH_TIMEOUT)
        .redirects(0)
        .user_agent(UA)
        .build();
    for _ in 0..5 {
        let resp = match agent.get(current.as_str()).call() {
            Ok(r) => r,
            Err(ureq::Error::Status(code, resp)) if (300..400).contains(&code) => {
                current = redirect_catalog(&current, resp.header("location"))?;
                continue;
            }
            Err(_) => return Err(ERR_UNREACHABLE.into()),
        };
        if (300..400).contains(&resp.status()) {
            current = redirect_catalog(&current, resp.header("location"))?;
            continue;
        }
        let body = resp
            .into_string()
            .map_err(|_| ERR_UNREACHABLE.to_string())?;
        if body.len() > 512 * 1024 {
            return Err(ERR_BAD_SCHEMA.into());
        }
        return Ok(body);
    }
    Err(ERR_UNREACHABLE.into())
}

fn redirect_catalog(base: &url::Url, location: Option<&str>) -> Result<url::Url, String> {
    let loc = location.ok_or_else(|| ERR_UNREACHABLE.to_string())?;
    let next = base
        .join(loc.trim())
        .map_err(|_| ERR_UNREACHABLE.to_string())?;
    let checked = crate::webtools::validate_url(next.as_str()).map_err(|_| ERR_UNREACHABLE.to_string())?;
    if checked.scheme() != "https" {
        return Err(ERR_UNREACHABLE.into());
    }
    Ok(checked)
}

/// `force`：忽略 TTL 尝试联网；失败回退 cache 再 seed。
pub fn load_catalog(
    app_data: &Path,
    force: bool,
    catalog_url: Option<&str>,
    ttl_secs: Option<u64>,
) -> LoadedCatalog {
    let ttl = ttl_secs.unwrap_or(DEFAULT_TTL_SECS);
    let cached = read_cache(app_data, ttl);

    let should_net = force
        || cached
            .as_ref()
            .map(|(_, _, fresh)| !fresh)
            .unwrap_or(true);

    let mut refresh_error = None;
    if should_net {
        if let Some(url) = catalog_url.filter(|u| !u.trim().is_empty()) {
            if host_allowed(url, Some(url)) {
                match fetch_remote(url).and_then(|body| {
                    let cat = parse_catalog(&body)?;
                    let stamp = write_cache(app_data, &body)?;
                    Ok((cat, stamp))
                }) {
                    Ok((cat, stamp)) => {
                        return LoadedCatalog {
                            catalog: cat,
                            source: CatalogSource::Network,
                            fetched_at: Some(stamp),
                            refresh_error: None,
                        };
                    }
                    Err(e) => refresh_error = Some(e),
                }
            } else {
                refresh_error = Some(ERR_UNREACHABLE.into());
            }
        }
    }

    if let Some((cat, stamp, fresh)) = cached {
        if fresh || refresh_error.is_some() {
            return LoadedCatalog {
                catalog: cat,
                source: CatalogSource::Cache,
                fetched_at: Some(stamp),
                refresh_error,
            };
        }
    }

    LoadedCatalog {
        catalog: seed_catalog(),
        source: CatalogSource::Seed,
        fetched_at: None,
        refresh_error,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fetch_remote_rejects_loopback_and_http() {
        assert_eq!(
            fetch_remote("https://127.0.0.1/index.json").unwrap_err(),
            ERR_UNREACHABLE
        );
        assert_eq!(
            fetch_remote("http://raw.githubusercontent.com/x/index.json").unwrap_err(),
            ERR_UNREACHABLE
        );
    }
}
