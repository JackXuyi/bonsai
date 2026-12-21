//! 从 SKILL.md 正文收集可加载的 markdown 引用。
//!
//! 兼容两种写法：bonsai 的 `[[ref:file.md]]`，以及 Agent Skills 的相对路径
//! （`references/foo.md`、`[文](./rules/bar.md)`）。缺文件或超预算的引用跳过，
//! 不让整包安装失败；路径穿越仍然拒载。

use std::path::{Path, PathBuf};

use super::{check_injection, SkillError, REFERENCE_MAX, REFERENCES_MAX_COUNT};

pub(crate) fn collect_refs(dir: &Path, body: &str) -> Result<Vec<(String, String)>, SkillError> {
    let mentions = mentioned_paths(body)?;
    let mut out = Vec::new();
    for rel in mentions {
        if out.len() >= REFERENCES_MAX_COUNT {
            break;
        }
        let Some(path) = resolve_ref(dir, &rel) else {
            continue;
        };
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        if content.len() > REFERENCE_MAX {
            continue;
        }
        check_injection(&content)?;
        out.push((rel, content));
    }
    Ok(out)
}

/// 正文里点名的相对 `.md` 路径（去重、保序）。含 `..` 直接拒。
pub(crate) fn mentioned_paths(body: &str) -> Result<Vec<String>, SkillError> {
    let mut out: Vec<String> = Vec::new();
    for part in body.split("[[ref:").skip(1) {
        if let Some(end) = part.find("]]") {
            push_mention(&mut out, part[..end].trim(), true)?;
        }
    }
    for part in body.split("](").skip(1) {
        if let Some(end) = part.find(')') {
            let target = part[..end].trim().split([' ', '#']).next().unwrap_or("");
            push_mention(&mut out, target, false)?;
        }
    }
    for part in body.split('`').skip(1).step_by(2) {
        push_mention(&mut out, part.trim(), false)?;
    }
    Ok(out)
}

fn push_mention(out: &mut Vec<String>, raw: &str, legacy_ref: bool) -> Result<(), SkillError> {
    let Some(rel) = normalize_mention(raw, legacy_ref)? else {
        return Ok(());
    };
    if !out.iter().any(|x| x == &rel) {
        out.push(rel);
    }
    Ok(())
}

fn normalize_mention(raw: &str, legacy_ref: bool) -> Result<Option<String>, SkillError> {
    let raw = raw.trim().trim_matches(|c| c == '"' || c == '\'');
    if raw.is_empty() || raw.starts_with("http://") || raw.starts_with("https://") {
        return Ok(None);
    }
    if raw.contains("..") || raw.contains('\\') || raw.starts_with('/') {
        return Err(SkillError::Invalid("bad reference path"));
    }
    let trimmed = raw.strip_prefix("./").unwrap_or(raw);
    if !trimmed.ends_with(".md") {
        return Ok(None);
    }
    if trimmed.contains('\0') {
        return Err(SkillError::Invalid("bad reference path"));
    }
    if legacy_ref && !trimmed.contains('/') {
        return Ok(Some(format!("references/{trimmed}")));
    }
    Ok(Some(trimmed.to_string()))
}

fn resolve_ref(dir: &Path, rel: &str) -> Option<PathBuf> {
    let direct = dir.join(rel);
    if direct.is_file() {
        return Some(direct);
    }
    if !rel.contains('/') {
        let nested = dir.join("references").join(rel);
        if nested.is_file() {
            return Some(nested);
        }
    }
    None
}
