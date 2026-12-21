//! Skill packs (spec-s5): local prompt-only capability packs.
//!
//! Layout: `<skills_dir>/<skill-id>/SKILL.md` (+ optional references/).
//! Prompt-only by decision D4 — no triggers, no template answers, no
//! execution. Everything flows through the same `ToolProvider` pipeline as
//! MCP tools (agent_tools.rs); the three disclosure levels are
//! name → description → full body.
//!
//! Hard rules at load time: size caps and an injection blacklist — a pack
//! that tries to override the constitution never loads.

use std::path::{Path, PathBuf};

use crate::agent_tools::{ToolCall, ToolDescriptor, ToolOutput, ToolProvider};

mod files;
mod frontmatter;
mod load;
mod refs;
mod seed;

pub use files::{import_skill_dir, import_skill_source, install_pack_files, sanitize_skill_id};
pub(crate) use frontmatter::parse_frontmatter;
pub(crate) use refs::mentioned_paths as mentioned_pack_paths;
pub use load::{preload_args, prepare_turn, CATALOG_MAX, PreparedSkills, TOOL_NAME as SKILL_LOAD};
pub use seed::{
    builtin_body, is_engine_pack, seed_builtin_packs, seed_delivery_packs, seed_on_startup,
    DELIVERY_PACK_IDS, ENGINE_PACK_IDS,
};

// 64KB（2026-12-21）：Cursor / Agent Skills 常见 SKILL.md 在 18–26KB。正文经
// skill_load 分段续读，安装上限按生态实测放宽。引用按点名加载，缺文件跳过。
pub const SKILL_MD_MAX: usize = 64 * 1024;
pub const REFERENCE_MAX: usize = 24 * 1024;
pub const REFERENCES_MAX_COUNT: usize = 8;
/// 导入时落盘的 markdown 上限（含 SKILL.md）；提示注入仍只加载点名引用。
pub const PACK_COPY_MAX_FILES: usize = 80;
pub const PACK_COPY_FILE_MAX: usize = 64 * 1024;
/// Whole-body budget across simultaneously injected skills (spec-s5 §3).
pub const SIMULTANEOUS_SKILLS: usize = 2;

/// Disk bodies for the engine packs. Two `stat`s, no directory sweep: this
/// runs on every chat turn. A missing or broken pack is simply absent — the
/// engine falls back to its built-in contract.
pub fn load_engine_packs(root: &Path) -> Vec<SkillPack> {
    ENGINE_PACK_IDS
        .iter()
        .filter_map(|id| {
            let dir = root.join(id);
            if !dir.join("SKILL.md").is_file() {
                return None;
            }
            load_skill(&dir).ok()
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct SkillPack {
    pub id: String,
    pub name: String,
    pub description: String,
    /// 可选版本号（frontmatter `version:`）；缺省不写、预览显示「—」。
    pub version: Option<String>,
    pub body: String,
    pub refs: Vec<(String, String)>, // (filename, content)
    pub dir: PathBuf,
}

#[derive(Debug)]
pub enum SkillError {
    Io(std::io::Error),
    Invalid(&'static str),
    TooLarge(&'static str),
    Injection(&'static str),
    /// Destination id already exists on disk (import/create must never
    /// silently overwrite a pack the user wrote).
    Exists(&'static str),
    /// Id belongs to an engine pack (plan-summary-skill) — reserved.
    Reserved(&'static str),
    /// Parent folder / repo / zip contains more than one skill pack.
    Multi(String),
}

impl SkillError {
    /// Stable error code for the frontend (humanizeAgentError).
    pub fn code(&self) -> &'static str {
        match self {
            SkillError::Io(_) => "skill_io",
            SkillError::Invalid(_) => "skill_invalid",
            SkillError::TooLarge(_) => "skill_too_large",
            SkillError::Injection(_) => "skill_injection",
            SkillError::Exists(_) => "skill_exists",
            SkillError::Reserved(_) => "skill_reserved",
            SkillError::Multi(_) => "skill_multi",
        }
    }

    /// Frontend mapping key: stable code, or the static reason itself for
    /// `Invalid` (the generic "格式不对" hint would hide the actual cause of
    /// an import/create failure).
    pub fn map_key(&self) -> String {
        match self {
            SkillError::Invalid(m) => (*m).to_string(),
            SkillError::Multi(ids) => format!("skill_multi:{ids}"),
            other => other.code().to_string(),
        }
    }
}

impl std::fmt::Display for SkillError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SkillError::Io(e) => write!(f, "skill_io: {e}"),
            SkillError::Invalid(m) => write!(f, "skill_invalid: {m}"),
            SkillError::TooLarge(m) => write!(f, "skill_too_large: {m}"),
            SkillError::Injection(m) => write!(f, "skill_injection: {m}"),
            SkillError::Exists(m) => write!(f, "skill_exists: {m}"),
            SkillError::Reserved(m) => write!(f, "skill_reserved: {m}"),
            SkillError::Multi(ids) => write!(f, "skill_multi: {ids}"),
        }
    }
}

pub(crate) fn check_injection(body: &str) -> Result<(), SkillError> {
    // P4-3：与运行时工具扫描共用一份特征表（plan-external-content/v1）。
    if crate::injection::find_pattern(body).is_some() {
        return Err(SkillError::Injection("blacklisted pattern"));
    }
    Ok(())
}

/// Load and validate one pack from `<dir>/SKILL.md`.
pub fn load_skill(dir: &Path) -> Result<SkillPack, SkillError> {
    let id = dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or(SkillError::Invalid("bad dir name"))?
        .to_string();
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err(SkillError::Invalid("bad skill id"));
    }
    let md_path = dir.join("SKILL.md");
    let text = std::fs::read_to_string(&md_path).map_err(SkillError::Io)?;
    if text.len() > SKILL_MD_MAX {
        return Err(SkillError::TooLarge("SKILL.md too large"));
    }
    let (name, description, version, body) = parse_frontmatter(&text)?;
    check_injection(&body)?;
    let refs = refs::collect_refs(dir, &body)?;
    Ok(SkillPack {
        id,
        name,
        description,
        version,
        body,
        refs,
        dir: dir.to_path_buf(),
    })
}

/// Scan the skills root; invalid packs are skipped (surfaced via
/// `skill_list` validation, never crash the scan).
pub fn scan_skills(root: &Path) -> Vec<Result<SkillPack, (String, SkillError)>> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(root) else {
        return out;
    };
    let mut dirs: Vec<_> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    for dir in dirs {
        match load_skill(&dir) {
            Ok(pack) => out.push(Ok(pack)),
            Err(e) => {
                let id = dir
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("?")
                    .to_string();
                out.push(Err((id, e)));
            }
        }
    }
    out
}

/// Parse the `skill_enabled` settings value (JSON array of ids).
pub fn enabled_ids(raw: Option<String>) -> Vec<String> {
    raw.and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
        .unwrap_or_default()
}

/// Delete one skill directory (spec-s5 §4 `skill_remove`). Destructive path:
/// only a direct child of `root` is ever eligible — ids with separators or
/// `..` are rejected outright instead of being sanitized. Returns whether a
/// directory was actually removed (false = already gone).
pub fn remove_skill_dir(root: &Path, id: &str) -> Result<bool, SkillError> {
    check_skill_id(id)?;
    let dir = root.join(id);
    if !dir.is_dir() {
        return Ok(false);
    }
    std::fs::remove_dir_all(&dir).map_err(SkillError::Io)?;
    Ok(true)
}

/// Boundary guard for any id-keyed access (remove/read/import/create): the
/// same rule as `remove_skill_dir` — reject, never sanitize.
pub fn check_skill_id(id: &str) -> Result<(), SkillError> {
    if id.is_empty() || id.contains("..") || id.contains('/') || id.contains('\\') {
        return Err(SkillError::Invalid("bad_skill_id"));
    }
    Ok(())
}

/// Charset rule shared by import/create: an id is a flat directory name of
/// lowercase ascii letters, digits and hyphens (same shape `load_skill`
/// enforces, checked up front so failures happen before any disk write).
pub(crate) fn validate_id(id: &str) -> Result<(), SkillError> {
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err(SkillError::Invalid("bad skill id"));
    }
    Ok(())
}

/// 覆盖写已有包（plan-skill-auto-extract M2 `skill_update`）。校验失败回滚到旧正文。
pub fn update_skill_pack(
    root: &Path,
    id: &str,
    name: &str,
    description: &str,
    body: &str,
) -> Result<(), SkillError> {
    validate_id(id)?;
    if is_engine_pack(id) {
        return Err(SkillError::Reserved("engine pack id"));
    }
    let dest = root.join(id);
    let md_path = dest.join("SKILL.md");
    if !md_path.is_file() {
        return Err(SkillError::Invalid("skill not found"));
    }
    if name.trim().is_empty() || description.trim().is_empty() || body.trim().is_empty() {
        return Err(SkillError::Invalid("missing fields"));
    }
    if name.contains('\n') || description.contains('\n') {
        return Err(SkillError::Invalid("newline in frontmatter field"));
    }
    let backup = std::fs::read_to_string(&md_path).map_err(SkillError::Io)?;
    let md = format!("---\nname: {name}\ndescription: {description}\n---\n{body}\n");
    std::fs::write(&md_path, &md).map_err(SkillError::Io)?;
    if let Err(e) = load_skill(&dest) {
        let _ = std::fs::write(&md_path, backup);
        return Err(e);
    }
    Ok(())
}

/// Create a pack from pasted fields (settings UI 「手写创建」). Same gates as
/// import: charset id, engine-pack reservation, no overwrite, and the
/// assembled SKILL.md must pass the runtime loader or nothing is left behind.
pub fn create_skill_pack(
    root: &Path,
    id: &str,
    name: &str,
    description: &str,
    body: &str,
) -> Result<(), SkillError> {
    validate_id(id)?;
    if is_engine_pack(id) {
        return Err(SkillError::Reserved("engine pack id"));
    }
    if root.join(id).exists() {
        return Err(SkillError::Exists("skill id already exists"));
    }
    if name.trim().is_empty() || description.trim().is_empty() || body.trim().is_empty() {
        return Err(SkillError::Invalid("missing fields"));
    }
    // A newline inside the flat frontmatter would terminate it early and let
    // a crafted name smuggle a second key — reject instead of escaping.
    if name.contains('\n') || description.contains('\n') {
        return Err(SkillError::Invalid("newline in frontmatter field"));
    }
    let md = format!("---\nname: {name}\ndescription: {description}\n---\n{body}\n");
    let dest = root.join(id);
    std::fs::create_dir_all(&dest).map_err(SkillError::Io)?;
    let result = std::fs::write(dest.join("SKILL.md"), &md)
        .map_err(SkillError::Io)
        .and_then(|()| load_skill(&dest).map(|_| ()));
    if let Err(e) = result {
        let _ = std::fs::remove_dir_all(&dest);
        return Err(e);
    }
    Ok(())
}

/// 目录进描述符，正文只在 `skill_load` 的结果里。
pub struct SkillProvider {
    pub packs: Vec<SkillPack>,
    loads: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

impl SkillProvider {
    pub fn new(packs: Vec<SkillPack>) -> Self {
        Self {
            packs,
            loads: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        }
    }
}

impl ToolProvider for SkillProvider {
    fn descriptors(&self) -> Vec<ToolDescriptor> {
        load::descriptors(&self.packs)
    }

    fn execute(&self, call: &ToolCall) -> Result<ToolOutput, String> {
        load::execute(&self.packs, &self.loads, call)
    }
}

// ---------------------------------------------------------------- tests


#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_compat;
