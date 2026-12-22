//! 安装编排：MCP 落库 / Skill 落盘，一律不启用。

use std::collections::HashMap;
use std::path::Path;

use rusqlite::Connection;

use super::catalog::CatalogItem;
use super::local::{skill_pack_id, write_skill_market_meta};
use super::{
    ERR_ALREADY, ERR_BLOCKED_COMMAND, ERR_DISCOVER_HINT, ERR_NEEDS_FIELDS, ERR_UNKNOWN_ID,
};

const STDIO_ALLOW: &[&str] = &["npx", "uvx", "docker"];

pub type InstallFields = HashMap<String, String>;

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallResult {
    pub market_id: String,
    pub kind: String,
    pub local_id: String,
    pub enabled: bool,
}

pub fn find_item<'a>(
    items: &'a [CatalogItem],
    id: &str,
) -> Result<&'a CatalogItem, String> {
    items
        .iter()
        .find(|i| i.id == id)
        .ok_or_else(|| ERR_UNKNOWN_ID.to_string())
}

/// 安装前半段：校验 + Skill 拉取。网络 IO 在这里完成，调用方不得持 store 锁。
pub(crate) enum InstallPrep {
    Mcp,
    Skill {
        pack_id: String,
        files: Vec<(String, String)>,
    },
}

pub(crate) fn prepare_install(
    skills_dir: &Path,
    item: &CatalogItem,
) -> Result<InstallPrep, String> {
    if item.install.discover_hint {
        return Err(ERR_DISCOVER_HINT.into());
    }
    match item.kind.as_str() {
        "mcp" => Ok(InstallPrep::Mcp),
        "skill" => prepare_skill(skills_dir, item),
        _ => Err(ERR_UNKNOWN_ID.into()),
    }
}

/// 安装后半段：MCP 落库 / Skill 落盘。网络已在 `prepare_install` 完成。
pub(crate) fn finish_install(
    conn: &Connection,
    skills_dir: &Path,
    item: &CatalogItem,
    fields: &InstallFields,
    prep: InstallPrep,
) -> Result<InstallResult, String> {
    match prep {
        InstallPrep::Mcp => install_mcp(conn, item, fields),
        InstallPrep::Skill { pack_id, files } => commit_skill(skills_dir, item, &pack_id, &files),
    }
}

#[cfg(test)]
pub fn install_item(
    conn: &Connection,
    skills_dir: &Path,
    item: &CatalogItem,
    fields: &InstallFields,
) -> Result<InstallResult, String> {
    let prep = prepare_install(skills_dir, item)?;
    finish_install(conn, skills_dir, item, fields, prep)
}

fn install_mcp(
    conn: &Connection,
    item: &CatalogItem,
    fields: &InstallFields,
) -> Result<InstallResult, String> {
    if market_id_taken(conn, &item.id)? {
        return Err(ERR_ALREADY.into());
    }
    for key in &item.install.requires_user_fields {
        if fields.get(key).map(|v| v.trim().is_empty()).unwrap_or(true) {
            return Err(format!("{ERR_NEEDS_FIELDS}:{key}"));
        }
    }

    let transport = item
        .install
        .transport
        .as_deref()
        .unwrap_or("stdio");
    let (command, args, url, headers, env) = match transport {
        "http" => {
            let url = item
                .install
                .url
                .clone()
                .filter(|u| !u.is_empty())
                .ok_or_else(|| ERR_BLOCKED_COMMAND.to_string())?;
            let headers: Vec<(String, String)> = item
                .install
                .env_keys
                .iter()
                .map(|k| (k.clone(), String::new()))
                .collect();
            (None, vec![], Some(url), headers, vec![])
        }
        _ => {
            let cmd = item
                .install
                .command
                .as_deref()
                .unwrap_or("")
                .trim();
            if !STDIO_ALLOW.contains(&cmd) {
                return Err(ERR_BLOCKED_COMMAND.into());
            }
            let args = substitute_args(&item.install.args, fields)?;
            let env: Vec<(String, String)> = item
                .install
                .env_keys
                .iter()
                .map(|k| (k.clone(), String::new()))
                .collect();
            (Some(cmd.to_string()), args, None, vec![], env)
        }
    };

    let id = crate::mcp_admin::servers::insert_server(
        conn,
        &item.name,
        transport,
        command.as_deref(),
        &args,
        url.as_deref(),
        &headers,
        &env,
    )?;
    set_market_meta(conn, &id, &item.id, &item.version)?;
    Ok(InstallResult {
        market_id: item.id.clone(),
        kind: "mcp".into(),
        local_id: id,
        enabled: false,
    })
}

fn prepare_skill(skills_dir: &Path, item: &CatalogItem) -> Result<InstallPrep, String> {
    let pack_id = skill_pack_id(item);
    if skills_dir.join(&pack_id).join("SKILL.md").is_file() {
        return Err(ERR_ALREADY.into());
    }
    let url = item
        .install
        .url
        .as_deref()
        .ok_or_else(|| ERR_UNKNOWN_ID.to_string())?;

    let (use_id, files) = if let Some(seed_id) = url.strip_prefix("seed://") {
        let body = seed_skill_body(seed_id).ok_or_else(|| ERR_UNKNOWN_ID.to_string())?;
        (pack_id, vec![("SKILL.md".into(), body)])
    } else {
        let (id, files) = crate::skill_remote::fetch(url)?;
        let use_id = if pack_id.is_empty() { id } else { pack_id };
        if skills_dir.join(&use_id).join("SKILL.md").is_file() {
            return Err(ERR_ALREADY.into());
        }
        (use_id, files)
    };
    Ok(InstallPrep::Skill {
        pack_id: use_id,
        files,
    })
}

fn commit_skill(
    skills_dir: &Path,
    item: &CatalogItem,
    pack_id: &str,
    files: &[(String, String)],
) -> Result<InstallResult, String> {
    if skills_dir.join(pack_id).join("SKILL.md").is_file() {
        return Err(ERR_ALREADY.into());
    }
    crate::skill::install_pack_files(skills_dir, pack_id, files).map_err(|e| e.to_string())?;
    write_skill_market_meta(skills_dir, pack_id, &item.id, &item.version)?;
    Ok(InstallResult {
        market_id: item.id.clone(),
        kind: "skill".into(),
        local_id: pack_id.to_string(),
        enabled: false,
    })
}

fn seed_skill_body(id: &str) -> Option<String> {
    match id {
        "note-style" => Some(include_str!("../../resources/market/packs/note-style/SKILL.md").into()),
        "meeting-notes" => {
            Some(include_str!("../../resources/market/packs/meeting-notes/SKILL.md").into())
        }
        "code-review-lite" => {
            Some(include_str!("../../resources/market/packs/code-review-lite/SKILL.md").into())
        }
        "writing-clarity" => {
            Some(include_str!("../../resources/market/packs/writing-clarity/SKILL.md").into())
        }
        "research-digest" => {
            Some(include_str!("../../resources/market/packs/research-digest/SKILL.md").into())
        }
        _ => None,
    }
}

fn substitute_args(args: &[String], fields: &InstallFields) -> Result<Vec<String>, String> {
    let mut out = Vec::with_capacity(args.len());
    for a in args {
        if let Some(name) = a.strip_prefix("{{").and_then(|s| s.strip_suffix("}}")) {
            let v = fields
                .get(name)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .ok_or_else(|| format!("{ERR_NEEDS_FIELDS}:{name}"))?;
            // roots 等路径字段常写 `~/...`；落库前展开，避免 stdio 子进程收到字面量。
            out.push(crate::mcp_stdio::expand_stdio_arg(&v));
        } else {
            out.push(a.clone());
        }
    }
    Ok(out)
}

fn market_id_taken(conn: &Connection, market_id: &str) -> Result<bool, String> {
    let n: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM mcp_servers WHERE market_id = ?1",
            [market_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    Ok(n > 0)
}

/// 官方 Time 服务只发 PyPI；旧种子误写成不存在的 npm 包，已装行启用会握手失败。
const STALE_TIME_NPM: &str = "@modelcontextprotocol/server-time";
const TIME_COMMAND: &str = "uvx";
const TIME_ARGS_JSON: &str = r#"["mcp-server-time"]"#;
const TIME_VERSION: &str = "2026.12.18";

pub fn repair_stale_mcp(conn: &Connection) -> Result<usize, String> {
    let mut stmt = conn
        .prepare("SELECT id, command, args_json FROM mcp_servers")
        .map_err(|e| e.to_string())?;
    let rows: Vec<(String, Option<String>, String)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    let mut n = 0usize;
    for (id, command, args_json) in rows {
        if !is_stale_time_recipe(command.as_deref(), &args_json) {
            continue;
        }
        conn.execute(
            "UPDATE mcp_servers SET command=?2, args_json=?3, market_id=COALESCE(market_id, 'mcp.time'), market_version=?4 WHERE id=?1",
            rusqlite::params![id, TIME_COMMAND, TIME_ARGS_JSON, TIME_VERSION],
        )
        .map_err(|e| e.to_string())?;
        n += 1;
    }
    Ok(n)
}

fn is_stale_time_recipe(command: Option<&str>, args_json: &str) -> bool {
    if command.map(str::trim) != Some("npx") {
        return false;
    }
    let args: Vec<String> = serde_json::from_str(args_json).unwrap_or_default();
    args.iter().any(|a| a.contains(STALE_TIME_NPM))
}

pub fn set_market_meta(
    conn: &Connection,
    id: &str,
    market_id: &str,
    market_version: &str,
) -> Result<(), String> {
    let n = conn
        .execute(
            "UPDATE mcp_servers SET market_id=?2, market_version=?3 WHERE id=?1",
            rusqlite::params![id, market_id, market_version],
        )
        .map_err(|e| e.to_string())?;
    if n == 0 {
        return Err("server_not_found".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::market::catalog::seed_catalog;

    fn tmp_skills() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "bonsai-market-prep-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn prepare_seed_skill_needs_no_connection() {
        let skills = tmp_skills();
        let cat = seed_catalog();
        let item = cat
            .items
            .iter()
            .find(|i| i.id == "skill.note-style")
            .unwrap();
        let prep = prepare_install(&skills, item).unwrap();
        match prep {
            InstallPrep::Skill { pack_id, files } => {
                assert_eq!(pack_id, "note-style");
                assert!(files.iter().any(|(n, _)| n == "SKILL.md"));
            }
            InstallPrep::Mcp => panic!("seed skill must prepare as Skill"),
        }
        assert!(!skills.join("note-style").join("SKILL.md").is_file());
    }
}
