//! 本机 MCP/Skill 扫描，与策展索引 join。

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use super::catalog::{Catalog, CatalogItem};
use crate::skill::{is_engine_pack, scan_skills};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalOrigin {
    Market,
    Manual,
    Discover,
    RemoteUrl,
    AutoExtract,
    Builtin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallState {
    NotInstalled,
    InstalledDisabled,
    InstalledEnabled,
    UpdateAvailable,
    LocalPresent,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalRef {
    pub id: String,
    pub enabled: bool,
    pub origin: LocalOrigin,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalCapability {
    pub kind: String,
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub origin: LocalOrigin,
    pub version: Option<String>,
    pub draft: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MergedItem {
    #[serde(flatten)]
    pub item: CatalogItem,
    pub state: InstallState,
    pub local: Option<LocalRef>,
}

#[derive(Debug, Clone)]
pub(crate) struct LocalMcp {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub market_id: Option<String>,
    pub market_version: Option<String>,
    pub signature: String,
}

#[derive(Debug, Clone)]
pub(crate) struct LocalSkill {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub market_id: Option<String>,
    pub market_version: Option<String>,
    pub origin: LocalOrigin,
    pub draft: bool,
}

pub fn scan_local(
    conn: &Connection,
    skills_dir: &Path,
) -> Result<(Vec<LocalMcp>, Vec<LocalSkill>), String> {
    Ok((scan_mcps(conn)?, scan_skills_local(conn, skills_dir)?))
}

fn scan_mcps(conn: &Connection) -> Result<Vec<LocalMcp>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, transport, command, args_json, url, enabled,
                    market_id, market_version
             FROM mcp_servers ORDER BY created_at, id",
        )
        .map_err(|e| e.to_string())?;
    let mapped = stmt
        .query_map([], |r| {
            let transport: String = r.get(2)?;
            let command: Option<String> = r.get(3)?;
            let args_json: String = r.get(4)?;
            let url: Option<String> = r.get(5)?;
            let signature = if transport == "http" {
                format!("http|{}", url.unwrap_or_default())
            } else {
                let args: Vec<String> = serde_json::from_str(&args_json).unwrap_or_default();
                format!(
                    "stdio|{}|{}",
                    command.unwrap_or_default(),
                    args.join("\u{1f}")
                )
            };
            Ok(LocalMcp {
                id: r.get(0)?,
                name: r.get(1)?,
                enabled: r.get::<_, i64>(6)? != 0,
                market_id: r.get(7)?,
                market_version: r.get(8)?,
                signature,
            })
        })
        .map_err(|e| e.to_string())?;
    mapped.map(|r| r.map_err(|e| e.to_string())).collect()
}

fn scan_skills_local(conn: &Connection, skills_dir: &Path) -> Result<Vec<LocalSkill>, String> {
    let enabled: HashSet<String> = crate::skill::enabled_ids(
        crate::memory::db::get_setting(conn, "skill_enabled")
            .ok()
            .flatten(),
    )
    .into_iter()
    .collect();
    let meta_auto = crate::skill_auto::load_meta(conn);
    let mut out = Vec::new();
    for entry in scan_skills(skills_dir) {
        let Ok(p) = entry else {
            continue;
        };
        let meta = read_skill_market_meta(skills_dir, &p.id);
        let is_auto = meta_auto.contains_key(&p.id);
        let origin = if is_engine_pack(&p.id) {
            LocalOrigin::Builtin
        } else if meta.as_ref().is_some_and(|m| m.from_market) {
            LocalOrigin::Market
        } else if is_auto {
            LocalOrigin::AutoExtract
        } else if meta.as_ref().is_some_and(|m| m.remote) {
            LocalOrigin::RemoteUrl
        } else {
            LocalOrigin::Manual
        };
        out.push(LocalSkill {
            id: p.id.clone(),
            name: p.name.clone(),
            enabled: enabled.contains(&p.id),
            market_id: meta.as_ref().and_then(|m| m.market_id.clone()),
            market_version: meta.as_ref().and_then(|m| m.market_version.clone()),
            origin,
            draft: is_auto && !enabled.contains(&p.id),
        });
    }
    Ok(out)
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SkillMarketMeta {
    market_id: Option<String>,
    market_version: Option<String>,
    #[serde(default)]
    from_market: bool,
    #[serde(default)]
    remote: bool,
}

fn read_skill_market_meta(skills_dir: &Path, id: &str) -> Option<SkillMarketMeta> {
    let text = fs::read_to_string(skills_dir.join(id).join("market.json")).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn write_skill_market_meta(
    skills_dir: &Path,
    id: &str,
    market_id: &str,
    market_version: &str,
) -> Result<(), String> {
    let meta = serde_json::json!({
        "marketId": market_id,
        "marketVersion": market_version,
        "fromMarket": true,
    });
    fs::write(skills_dir.join(id).join("market.json"), meta.to_string()).map_err(|e| e.to_string())
}

pub fn merge_catalog(
    catalog: &Catalog,
    mcps: &[LocalMcp],
    skills: &[LocalSkill],
) -> (Vec<MergedItem>, Vec<LocalCapability>) {
    let mut matched_mcp = HashSet::new();
    let mut matched_skill = HashSet::new();

    let by_market_mcp: HashMap<&str, &LocalMcp> = mcps
        .iter()
        .filter_map(|m| m.market_id.as_deref().map(|id| (id, m)))
        .collect();
    let by_name_mcp: HashMap<String, &LocalMcp> = mcps
        .iter()
        .map(|m| (m.name.to_lowercase(), m))
        .collect();
    let by_sig: HashMap<&str, &LocalMcp> =
        mcps.iter().map(|m| (m.signature.as_str(), m)).collect();
    let by_market_skill: HashMap<&str, &LocalSkill> = skills
        .iter()
        .filter_map(|s| s.market_id.as_deref().map(|id| (id, s)))
        .collect();
    let by_id_skill: HashMap<&str, &LocalSkill> =
        skills.iter().map(|s| (s.id.as_str(), s)).collect();
    let by_name_skill: HashMap<String, &LocalSkill> = skills
        .iter()
        .map(|s| (s.name.to_lowercase(), s))
        .collect();

    let mut merged = Vec::new();
    for item in &catalog.items {
        // 扫描导入走 MCP 页「扫描本机」，不进市场列表（旧缓存/远端目录也滤掉）。
        if item.install.discover_hint {
            continue;
        }
        let (local, weak) = if item.kind == "mcp" {
            resolve_mcp(item, &by_market_mcp, &by_name_mcp, &by_sig, &mut matched_mcp)
        } else {
            let r = resolve_skill(
                item,
                &by_market_skill,
                &by_id_skill,
                &by_name_skill,
                &mut matched_skill,
            );
            (r, false)
        };
        let state = match &local {
            None => InstallState::NotInstalled,
            Some(_) if weak => InstallState::LocalPresent,
            Some(r) if version_newer(&item.version, r.version.as_deref().unwrap_or("")) => {
                InstallState::UpdateAvailable
            }
            Some(r) if r.enabled => InstallState::InstalledEnabled,
            Some(_) => InstallState::InstalledDisabled,
        };
        merged.push(MergedItem {
            item: item.clone(),
            state,
            local,
        });
    }

    let mut local_only = Vec::new();
    for m in mcps {
        if matched_mcp.contains(&m.id) {
            continue;
        }
        local_only.push(LocalCapability {
            kind: "mcp".into(),
            id: m.id.clone(),
            name: m.name.clone(),
            enabled: m.enabled,
            origin: if m.market_id.is_some() {
                LocalOrigin::Market
            } else {
                LocalOrigin::Manual
            },
            version: m.market_version.clone(),
            draft: false,
        });
    }
    for s in skills {
        if matched_skill.contains(&s.id) {
            continue;
        }
        local_only.push(LocalCapability {
            kind: "skill".into(),
            id: s.id.clone(),
            name: s.name.clone(),
            enabled: s.enabled,
            origin: s.origin,
            version: s.market_version.clone(),
            draft: s.draft,
        });
    }
    (merged, local_only)
}

fn resolve_mcp(
    item: &CatalogItem,
    by_market: &HashMap<&str, &LocalMcp>,
    by_name: &HashMap<String, &LocalMcp>,
    by_sig: &HashMap<&str, &LocalMcp>,
    matched: &mut HashSet<String>,
) -> (Option<LocalRef>, bool) {
    if let Some(m) = by_market.get(item.id.as_str()) {
        matched.insert(m.id.clone());
        return (
            Some(LocalRef {
                id: m.id.clone(),
                enabled: m.enabled,
                origin: LocalOrigin::Market,
                version: m.market_version.clone(),
            }),
            false,
        );
    }
    if let Some(sig) = template_signature(item) {
        if let Some(m) = by_sig.get(sig.as_str()) {
            matched.insert(m.id.clone());
            return (
                Some(LocalRef {
                    id: m.id.clone(),
                    enabled: m.enabled,
                    origin: LocalOrigin::Manual,
                    version: m.market_version.clone(),
                }),
                true,
            );
        }
    }
    if let Some(m) = by_name.get(&item.name.to_lowercase()) {
        matched.insert(m.id.clone());
        return (
            Some(LocalRef {
                id: m.id.clone(),
                enabled: m.enabled,
                origin: LocalOrigin::Manual,
                version: m.market_version.clone(),
            }),
            true,
        );
    }
    (None, false)
}

fn resolve_skill(
    item: &CatalogItem,
    by_market: &HashMap<&str, &LocalSkill>,
    by_id: &HashMap<&str, &LocalSkill>,
    by_name: &HashMap<String, &LocalSkill>,
    matched: &mut HashSet<String>,
) -> Option<LocalRef> {
    if let Some(s) = by_market.get(item.id.as_str()) {
        matched.insert(s.id.clone());
        return Some(LocalRef {
            id: s.id.clone(),
            enabled: s.enabled,
            origin: LocalOrigin::Market,
            version: s.market_version.clone(),
        });
    }
    let pack_id = skill_pack_id(item);
    if let Some(s) = by_id.get(pack_id.as_str()) {
        matched.insert(s.id.clone());
        return Some(LocalRef {
            id: s.id.clone(),
            enabled: s.enabled,
            origin: s.origin,
            version: s.market_version.clone(),
        });
    }
    if let Some(s) = by_name.get(&item.name.to_lowercase()) {
        matched.insert(s.id.clone());
        return Some(LocalRef {
            id: s.id.clone(),
            enabled: s.enabled,
            origin: s.origin,
            version: s.market_version.clone(),
        });
    }
    None
}

pub fn skill_pack_id(item: &CatalogItem) -> String {
    item.id
        .strip_prefix("skill.")
        .unwrap_or(&item.id)
        .to_string()
}

fn template_signature(item: &CatalogItem) -> Option<String> {
    let inst = &item.install;
    if inst.discover_hint {
        return None;
    }
    if inst.transport.as_deref() == Some("http") {
        return inst.url.as_ref().map(|u| format!("http|{u}"));
    }
    let cmd = inst.command.as_deref()?;
    if inst.args.iter().any(|a| a.contains("{{")) {
        return None;
    }
    Some(format!("stdio|{cmd}|{}", inst.args.join("\u{1f}")))
}

fn version_newer(catalog: &str, local: &str) -> bool {
    !local.is_empty() && catalog != local && catalog > local
}
