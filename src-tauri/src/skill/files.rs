//! 技能包落盘：路径白名单、导入目录 / zip、远端文件写入。
//!
//! 只带走 markdown（SKILL.md + 包内 `.md`）。`scripts/` 等可执行文件不拷、
//! 不跑——skill 在本产品里仍是提示包（D4）。

use std::io::Read;
use std::path::{Path, PathBuf};

use super::{
    check_skill_id, is_engine_pack, load_skill, parse_frontmatter, validate_id, SkillError,
    PACK_COPY_FILE_MAX, PACK_COPY_MAX_FILES,
};

const SKIP_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "evals",
    "scripts",
    "__pycache__",
    "target",
];

/// lowercase a-z/0-9 with `-` separators; anything else collapses to `-`.
pub fn sanitize_skill_id(raw: &str) -> Option<String> {
    let mut out = String::new();
    for c in raw.chars() {
        let c = c.to_ascii_lowercase();
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.chars().take(40).collect())
    }
}

/// Pack layout guard: root `SKILL.md` plus nested `.md` (depth ≤ 3), no
/// traversal / hidden / non-markdown.
pub(crate) fn check_pack_path(rel: &str) -> Result<(), SkillError> {
    if rel == "SKILL.md" {
        return Ok(());
    }
    if rel.is_empty()
        || rel.starts_with('/')
        || rel.contains('\\')
        || rel.contains("..")
        || rel.contains('\0')
        || !rel.ends_with(".md")
    {
        return Err(SkillError::Invalid("bad pack path"));
    }
    let segs: Vec<&str> = rel.split('/').filter(|s| !s.is_empty()).collect();
    if segs.is_empty() || segs.len() > 4 {
        return Err(SkillError::Invalid("bad pack path"));
    }
    if segs.iter().any(|s| s.starts_with('.') || SKIP_DIRS.contains(s)) {
        return Err(SkillError::Invalid("bad pack path"));
    }
    Ok(())
}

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

/// 导入目录或 zip。目录名不合法时改写成合法 id；父目录含多个技能包时列出 id。
pub fn import_skill_source(root: &Path, source: &Path) -> Result<String, SkillError> {
    if source.is_file()
        && source
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
    {
        return import_skill_zip(root, source);
    }
    import_skill_dir(root, source)
}

pub fn import_skill_dir(root: &Path, source: &Path) -> Result<String, SkillError> {
    if !source.is_dir() {
        return Err(SkillError::Invalid("source is not a directory"));
    }
    let pack_dir = resolve_pack_dir(source)?;
    let md = std::fs::read_to_string(pack_dir.join("SKILL.md")).map_err(SkillError::Io)?;
    let id = dest_id(&pack_dir, &md)?;
    install_from_dir(root, &id, &pack_dir)
}

fn resolve_pack_dir(source: &Path) -> Result<PathBuf, SkillError> {
    if source.join("SKILL.md").is_file() {
        return Ok(source.to_path_buf());
    }
    let mut found: Vec<PathBuf> = Vec::new();
    collect_child_packs(source, &mut found)?;
    match found.len() {
        0 => Err(SkillError::Invalid("missing SKILL.md")),
        1 => Ok(found.remove(0)),
        _ => Err(SkillError::Multi(child_ids(&found))),
    }
}

fn collect_child_packs(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), SkillError> {
    let entries = std::fs::read_dir(dir).map_err(SkillError::Io)?;
    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') || SKIP_DIRS.contains(&name.as_ref()) {
            continue;
        }
        if path.join("SKILL.md").is_file() {
            out.push(path);
        }
    }
    out.sort();
    Ok(())
}

fn child_ids(dirs: &[PathBuf]) -> String {
    dirs.iter()
        .filter_map(|p| p.file_name().and_then(|n| n.to_str()))
        .filter_map(sanitize_skill_id)
        .take(12)
        .collect::<Vec<_>>()
        .join(",")
}

fn dest_id(pack_dir: &Path, md: &str) -> Result<String, SkillError> {
    if let Some(name) = pack_dir.file_name().and_then(|n| n.to_str()) {
        if validate_id(name).is_ok() {
            return Ok(name.to_string());
        }
        if let Some(id) = sanitize_skill_id(name) {
            validate_id(&id)?;
            return Ok(id);
        }
    }
    if let Ok((name, _, _, _)) = parse_frontmatter(md) {
        if let Some(id) = sanitize_skill_id(&name) {
            return Ok(id);
        }
    }
    Err(SkillError::Invalid("bad skill id"))
}

fn install_from_dir(root: &Path, id: &str, source: &Path) -> Result<String, SkillError> {
    validate_id(id)?;
    check_skill_id(id)?;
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

fn copy_pack(source: &Path, dest: &Path) -> Result<(), SkillError> {
    let rollback = |e: SkillError| {
        let _ = std::fs::remove_dir_all(dest);
        e
    };
    std::fs::create_dir_all(dest).map_err(|e| rollback(SkillError::Io(e)))?;
    let md_path = source.join("SKILL.md");
    std::fs::copy(&md_path, dest.join("SKILL.md")).map_err(|e| rollback(SkillError::Io(e)))?;
    let body = std::fs::read_to_string(&md_path).map_err(|e| rollback(SkillError::Io(e)))?;
    let mentioned = super::refs::mentioned_paths(&body).unwrap_or_default();
    let mut copied = 1usize;
    for rel in &mentioned {
        if copied >= PACK_COPY_MAX_FILES {
            break;
        }
        if copy_one_md(source, dest, rel).map_err(&rollback)? {
            copied += 1;
        }
    }
    copy_remaining_md(source, dest, source, &mut copied).map_err(rollback)?;
    Ok(())
}

fn copy_remaining_md(
    pack_root: &Path,
    dest_root: &Path,
    dir: &Path,
    copied: &mut usize,
) -> Result<(), SkillError> {
    let entries = std::fs::read_dir(dir).map_err(SkillError::Io)?;
    let mut kids: Vec<PathBuf> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    kids.sort();
    for path in kids {
        if *copied >= PACK_COPY_MAX_FILES {
            break;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        if path.is_dir() {
            if name.starts_with('.') || SKIP_DIRS.contains(&name) {
                continue;
            }
            copy_remaining_md(pack_root, dest_root, &path, copied)?;
            continue;
        }
        if !path.is_file() || path.extension().and_then(|x| x.to_str()) != Some("md") {
            continue;
        }
        let rel = path
            .strip_prefix(pack_root)
            .ok()
            .and_then(|p| p.to_str())
            .unwrap_or("")
            .replace('\\', "/");
        if rel == "SKILL.md" || check_pack_path(&rel).is_err() {
            continue;
        }
        if dest_root.join(&rel).is_file() {
            continue;
        }
        if copy_one_md(pack_root, dest_root, &rel)? {
            *copied += 1;
        }
    }
    Ok(())
}

fn copy_one_md(source: &Path, dest: &Path, rel: &str) -> Result<bool, SkillError> {
    if check_pack_path(rel).is_err() {
        return Ok(false);
    }
    let from = source.join(rel);
    if !from.is_file() {
        return Ok(false);
    }
    let meta = std::fs::metadata(&from).map_err(SkillError::Io)?;
    if meta.len() as usize > PACK_COPY_FILE_MAX {
        return Ok(false);
    }
    let target = dest.join(rel);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(SkillError::Io)?;
    }
    std::fs::copy(&from, &target).map_err(SkillError::Io)?;
    Ok(true)
}

fn import_skill_zip(root: &Path, zip_path: &Path) -> Result<String, SkillError> {
    let entries = read_zip_markdown(zip_path)?;
    if entries.iter().any(|(p, _)| p == "SKILL.md") {
        let md = skill_md_of(&entries);
        let stem = zip_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("imported-skill");
        let id = dest_id(Path::new(stem), md)?;
        install_pack_files(root, &id, &entries)?;
        return Ok(id);
    }
    let mut folders: Vec<String> = Vec::new();
    for (rel, _) in &entries {
        if let Some((folder, inner)) = rel.split_once('/') {
            if inner == "SKILL.md" && !folders.iter().any(|f| f == folder) {
                folders.push(folder.to_string());
            }
        }
    }
    match folders.len() {
        0 => Err(SkillError::Invalid("missing SKILL.md")),
        1 => {
            let folder = &folders[0];
            let prefix = format!("{folder}/");
            let files: Vec<(String, String)> = entries
                .into_iter()
                .filter_map(|(rel, content)| {
                    rel.strip_prefix(&prefix)
                        .map(|inner| (inner.to_string(), content))
                })
                .filter(|(inner, _)| inner == "SKILL.md" || check_pack_path(inner).is_ok())
                .collect();
            let md = skill_md_of(&files);
            let id = dest_id(Path::new(folder), md)?;
            install_pack_files(root, &id, &files)?;
            Ok(id)
        }
        _ => Err(SkillError::Multi(
            folders
                .iter()
                .filter_map(|f| sanitize_skill_id(f))
                .take(12)
                .collect::<Vec<_>>()
                .join(","),
        )),
    }
}

fn skill_md_of(files: &[(String, String)]) -> &str {
    files
        .iter()
        .find(|(p, _)| p == "SKILL.md")
        .map(|(_, c)| c.as_str())
        .unwrap_or("")
}

fn read_zip_markdown(zip_path: &Path) -> Result<Vec<(String, String)>, SkillError> {
    let file = std::fs::File::open(zip_path).map_err(SkillError::Io)?;
    let mut archive = zip::ZipArchive::new(file).map_err(|_| SkillError::Invalid("bad skill zip"))?;
    let mut files: Vec<(String, String)> = Vec::new();
    let mut total = 0usize;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|_| SkillError::Invalid("bad skill zip"))?;
        if entry.is_dir() {
            continue;
        }
        let Some(raw) = entry.enclosed_name() else {
            return Err(SkillError::Invalid("bad pack path"));
        };
        let rel = raw.to_string_lossy().replace('\\', "/");
        if !rel.ends_with(".md") {
            continue;
        }
        if files.len() >= PACK_COPY_MAX_FILES {
            break;
        }
        let mut buf = Vec::new();
        entry
            .by_ref()
            .take(PACK_COPY_FILE_MAX as u64 + 1)
            .read_to_end(&mut buf)
            .map_err(SkillError::Io)?;
        if buf.len() > PACK_COPY_FILE_MAX {
            continue;
        }
        total += buf.len();
        if total > PACK_COPY_FILE_MAX * 8 {
            return Err(SkillError::TooLarge("zip too large"));
        }
        let Ok(text) = String::from_utf8(buf) else {
            continue;
        };
        files.push((rel, text));
    }
    Ok(files)
}
