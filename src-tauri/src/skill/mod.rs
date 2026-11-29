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

use crate::agent_tools::{
    ToolAccess, ToolCall, ToolDescriptor, ToolKind, ToolOutput, ToolProvider,
};

// 16KB (2026-11-23 放宽，原 8KB)：真实生态的技能包普遍 10–15KB（obra/superpowers
// 实测），8KB 会把大多数远端技能直接拒掉。代价是注入预算翻倍——2 个同时注入的
// skill 最多占 32KB 正文 + 40KB 引用，对本地 2B 模型仍是可承受的上界，先放行再观察。
pub const SKILL_MD_MAX: usize = 16 * 1024;
pub const REFERENCE_MAX: usize = 4 * 1024;
pub const REFERENCES_MAX_COUNT: usize = 5;
/// Whole-body budget across simultaneously injected skills (spec-s5 §3).
pub const SIMULTANEOUS_SKILLS: usize = 2;

/// Engine packs (plan-summary-skill): prompt bundles owned by a Rust engine
/// rather than by the generic skill section. `summary.rs` reads exactly one
/// of them when a summary intent hits and injects it in place; they never
/// enter `skill_section`, because two engine packs would otherwise fill the
/// whole `SIMULTANEOUS_SKILLS` budget and starve the user's own skills.
pub const ENGINE_PACK_IDS: &[&str] = &["daily-summary", "weekly-summary"];

pub fn is_engine_pack(id: &str) -> bool {
    ENGINE_PACK_IDS.contains(&id)
}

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

/// Built-in bodies, compiled into the binary. Seeds write these to the
/// skills directory once (see `seed_builtin_packs`) so the two packs are
/// visible/editable in the settings UI like any other skill.
const BUILTIN_PACKS: &[(&str, &str)] = &[
    (
        "daily-summary",
        include_str!("../../resources/skills/daily-summary/SKILL.md"),
    ),
    (
        "weekly-summary",
        include_str!("../../resources/skills/weekly-summary/SKILL.md"),
    ),
];

/// Built-in body for `id` with the frontmatter stripped — the authoring
/// source of truth for engine packs, used when the on-disk copy is absent.
pub fn builtin_body(id: &str) -> Option<String> {
    BUILTIN_PACKS
        .iter()
        .find(|(pid, _)| *pid == id)
        .and_then(|(_, text)| parse_frontmatter(text).ok())
        .map(|(_, _, _, body)| body.trim().to_string())
}

/// Write the engine packs into `root` when absent. Never overwrites: a pack
/// the user edited (or deleted on purpose) stays theirs. Returns the ids it
/// actually created.
pub fn seed_builtin_packs(root: &Path) -> std::io::Result<Vec<String>> {
    let mut created = Vec::new();
    for (id, body) in BUILTIN_PACKS {
        let dir = root.join(id);
        let path = dir.join("SKILL.md");
        if path.is_file() {
            continue;
        }
        std::fs::create_dir_all(&dir)?;
        std::fs::write(&path, body)?;
        created.push((*id).to_string());
    }
    Ok(created)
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
        }
    }

    /// Frontend mapping key: stable code, or the static reason itself for
    /// `Invalid` (the generic "格式不对" hint would hide the actual cause of
    /// an import/create failure).
    pub fn map_key(&self) -> String {
        match self {
            SkillError::Invalid(m) => (*m).to_string(),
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
        }
    }
}

/// Parse `name:` / `description:` / optional `version:` from a light
/// YAML-ish frontmatter delimited by `---` lines. Deliberately not a YAML
/// parser — the pack format only ever needs these flat keys.
fn parse_frontmatter(text: &str) -> Result<(String, String, Option<String>, &str), SkillError> {
    let rest = text
        .strip_prefix("---\n")
        .ok_or(SkillError::Invalid("missing frontmatter"))?;
    let end = rest
        .find("\n---")
        .ok_or(SkillError::Invalid("unterminated frontmatter"))?;
    let fm = &rest[..end];
    let body = rest[end + 4..]
        .strip_prefix('\n')
        .unwrap_or(&rest[end + 4..]);
    let mut name = None;
    let mut description = None;
    let mut version = None;
    for line in fm.lines() {
        if let Some(v) = line.strip_prefix("name:") {
            name = Some(v.trim().trim_matches(['"', '\'']).to_string());
        } else if let Some(v) = line.strip_prefix("description:") {
            description = Some(v.trim().trim_matches(['"', '\'']).to_string());
        } else if let Some(v) = line.strip_prefix("version:") {
            version = Some(v.trim().trim_matches(['"', '\'']).to_string());
        }
    }
    let name = name
        .filter(|s| !s.is_empty())
        .ok_or(SkillError::Invalid("missing name"))?;
    let description = description
        .filter(|s| !s.is_empty())
        .ok_or(SkillError::Invalid("missing description"))?;
    let version = version.filter(|s| !s.is_empty());
    Ok((name, description, version, body))
}

pub(crate) fn check_injection(body: &str) -> Result<(), SkillError> {
    // P4-3：与运行时工具扫描共用一份特征表（plan-external-content/v1）。
    if crate::injection::find_pattern(body).is_some() {
        return Err(SkillError::Injection("blacklisted pattern"));
    }
    Ok(())
}

/// Resolve `[[ref:file.md]]` mentions to loaded reference content. Unknown
/// refs are ignored (the body degrades gracefully, never errors at runtime).
fn collect_refs(dir: &Path, body: &str) -> Result<Vec<(String, String)>, SkillError> {
    let refs_dir = dir.join("references");
    let mut out = Vec::new();
    if !refs_dir.is_dir() {
        return Ok(out);
    }
    let mut mentioned: Vec<String> = Vec::new();
    for part in body.split("[[ref:").skip(1) {
        if let Some(end) = part.find("]]") {
            mentioned.push(part[..end].trim().to_string());
        }
    }
    for fname in mentioned {
        if out.len() >= REFERENCES_MAX_COUNT {
            return Err(SkillError::TooLarge("too many references"));
        }
        if fname.contains("..") || fname.contains('/') {
            return Err(SkillError::Invalid("bad reference path"));
        }
        let p = refs_dir.join(&fname);
        let content = std::fs::read_to_string(&p).map_err(SkillError::Io)?;
        if content.len() > REFERENCE_MAX {
            return Err(SkillError::TooLarge("reference too large"));
        }
        check_injection(&content)?;
        out.push((fname, content));
    }
    Ok(out)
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
    check_injection(body)?;
    let refs = collect_refs(dir, body)?;
    Ok(SkillPack {
        id,
        name,
        description,
        version,
        body: body.to_string(),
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

/// Pack layout guard for fetched files: only the root `SKILL.md` and one flat
/// level of `references/<name>.md`. Anything else (subdirs, traversal, other
/// extensions) is refused — a remote pack can never choose its own paths.
fn check_pack_path(rel: &str) -> Result<(), SkillError> {
    if rel == "SKILL.md" {
        return Ok(());
    }
    let Some(name) = rel.strip_prefix("references/") else {
        return Err(SkillError::Invalid("bad pack path"));
    };
    if name.is_empty()
        || name.contains('/')
        || name.contains('\\')
        || name.contains("..")
        || !name.ends_with(".md")
    {
        return Err(SkillError::Invalid("bad pack path"));
    }
    Ok(())
}

/// Write a freshly fetched pack (relative path → content) into `root/<id>`,
/// then run the runtime loader; any failure removes the whole destination.
/// Used by the remote loader (skill_remote.rs) — network I/O stays out of
/// this module, so the disk/validation rules remain unit-testable.
pub fn install_pack_files(
    root: &Path,
    id: &str,
    files: &[(String, String)],
) -> Result<(), SkillError> {
    validate_id(id)?;
    if is_engine_pack(id) {
        return Err(SkillError::Reserved("engine pack id"));
    }
    if root.join(id).exists() {
        return Err(SkillError::Exists("skill id already exists"));
    }
    if !files.iter().any(|(p, _)| p == "SKILL.md") {
        return Err(SkillError::Invalid("missing SKILL.md"));
    }
    let dest = root.join(id);
    let rollback = |e: SkillError| {
        let _ = std::fs::remove_dir_all(&dest);
        e
    };
    for (rel, content) in files {
        check_pack_path(rel).map_err(rollback)?;
        let target = dest.join(rel);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| rollback(SkillError::Io(e)))?;
        }
        std::fs::write(&target, content).map_err(|e| rollback(SkillError::Io(e)))?;
    }
    if let Err(e) = load_skill(&dest) {
        return Err(rollback(e));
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

/// Import an external pack directory (spec-s5 §4 extension: add-external-skill).
/// `source` must be a directory whose own name is the id and which contains
/// `SKILL.md` (plus optional `references/*.md`). The copy is validated with
/// the same loader the runtime uses, and any failure rolls the destination
/// back to nothing — a broken import never lingers half-written. Returns the
/// imported id.
pub fn import_skill_dir(root: &Path, source: &Path) -> Result<String, SkillError> {
    if !source.is_dir() {
        return Err(SkillError::Invalid("source is not a directory"));
    }
    let id = source
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or(SkillError::Invalid("bad skill id"))?;
    validate_id(id)?;
    if is_engine_pack(id) {
        return Err(SkillError::Reserved("engine pack id"));
    }
    if root.join(id).exists() {
        return Err(SkillError::Exists("skill id already exists"));
    }
    let dest = root.join(id);
    copy_pack(source, &dest)?;
    if let Err(e) = load_skill(&dest) {
        let _ = std::fs::remove_dir_all(&dest);
        return Err(e);
    }
    Ok(id.to_string())
}

/// Copy `SKILL.md` + `references/*.md` from `source` into `dest`. Only `.md`
/// files travel (non-markdown refs would fail validation anyway); every
/// failure rolls the whole destination back.
fn copy_pack(source: &Path, dest: &Path) -> Result<(), SkillError> {
    let rollback = |e: SkillError| {
        let _ = std::fs::remove_dir_all(dest);
        e
    };
    std::fs::create_dir_all(dest).map_err(|e| rollback(SkillError::Io(e)))?;
    std::fs::copy(source.join("SKILL.md"), dest.join("SKILL.md"))
        .map_err(|e| rollback(SkillError::Io(e)))?;
    let refs_dir = source.join("references");
    if refs_dir.is_dir() {
        let target = dest.join("references");
        std::fs::create_dir_all(&target).map_err(|e| rollback(SkillError::Io(e)))?;
        let entries = std::fs::read_dir(&refs_dir)
            .map_err(|e| rollback(SkillError::Io(e)))?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file() && e.path().extension().is_some_and(|x| x == "md"));
        for entry in entries {
            let fname = entry.file_name();
            std::fs::copy(entry.path(), target.join(&fname))
                .map_err(|e| rollback(SkillError::Io(e)))?;
        }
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

/// Prompt-only provider (D4): execute is always unsupported — the pipeline
/// answers from the injected body, never from a tool call.
pub struct SkillProvider {
    pub packs: Vec<SkillPack>,
}

impl ToolProvider for SkillProvider {
    fn descriptors(&self) -> Vec<ToolDescriptor> {
        self.packs
            .iter()
            .map(|p| ToolDescriptor {
                name: p.name.clone(),
                summary: p.description.clone(),
                detail: {
                    let mut d = p.body.clone();
                    for (_, content) in &p.refs {
                        d.push_str("\n\n---\n");
                        d.push_str(content);
                    }
                    d
                },
                kind: ToolKind::Skill,
                remote: false,
                access: ToolAccess::Read,
            })
            .collect()
    }

    fn execute(&self, _call: &ToolCall) -> Result<ToolOutput, String> {
        Err("unsupported".into())
    }
}

// ---------------------------------------------------------------- tests


#[cfg(test)]
mod tests;
