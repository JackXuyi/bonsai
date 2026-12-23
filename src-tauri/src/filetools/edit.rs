//! `fs_edit`：已有文件里恰好出现一次的片段替换（plan-agent-seams D6）。

use std::io::Write;
use std::path::PathBuf;

use crate::agent_tools::{ToolAccess, ToolDescriptor, ToolKind, ToolOutput};

use super::error::FileError;
use super::mutate::MAX_WRITE_BYTES;
use super::path::resolve_in_roots;

pub fn descriptor() -> ToolDescriptor {
    ToolDescriptor {
        name: "fs_edit".into(),
        summary: "替换授权目录内已有文件里恰好出现一次的文本片段".into(),
        detail: r#"{"type":"object","properties":{"path":{"type":"string"},"old_string":{"type":"string"},"new_string":{"type":"string"}},"required":["path","old_string","new_string"]}"#.into(),
        kind: ToolKind::Builtin,
        remote: false,
        access: ToolAccess::Ask,
    }
}

pub(crate) fn fs_edit(roots: &[PathBuf], args: &serde_json::Value) -> Result<ToolOutput, FileError> {
    let path = arg_str(args, "path").ok_or_else(|| FileError::new("fs_bad_path", "缺少 path"))?;
    let old = arg_str(args, "old_string")
        .ok_or_else(|| FileError::new("fs_edit_missing", "缺少 old_string"))?;
    let new = arg_str(args, "new_string")
        .ok_or_else(|| FileError::new("fs_edit_missing", "缺少 new_string"))?;
    if old.is_empty() {
        return Err(FileError::new("fs_edit_missing", "old_string 为空"));
    }
    let (_, resolved) = resolve_in_roots(roots, path)?;
    if !resolved.is_file() {
        if resolved.is_dir() {
            return Err(FileError::new("fs_is_dir", "目标是目录"));
        }
        return Err(FileError::not_found());
    }
    let text = std::fs::read_to_string(&resolved).map_err(FileError::io)?;
    let count = text.matches(old).count();
    if count == 0 {
        return Err(FileError::new("fs_edit_missing", "片段不存在"));
    }
    if count != 1 {
        return Err(FileError::new(
            "fs_edit_not_unique",
            "片段出现了不止一次",
        ));
    }
    let updated = text.replacen(old, new, 1);
    if updated.len() > MAX_WRITE_BYTES {
        return Err(FileError::too_large(MAX_WRITE_BYTES));
    }
    let dir = resolved.parent().ok_or_else(FileError::relative)?;
    let temp = dir.join(format!(
        ".bonsai-tmp-edit-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    {
        let mut f = std::fs::File::create(&temp).map_err(FileError::io)?;
        f.write_all(updated.as_bytes()).map_err(FileError::io)?;
        f.sync_all().map_err(FileError::io)?;
    }
    if let Err(e) = std::fs::rename(&temp, &resolved) {
        let _ = std::fs::remove_file(&temp);
        return Err(FileError::io(e));
    }
    Ok(ToolOutput {
        display: Vec::new(),
        summary: format!("已修改 {}（{} 字节）", resolved.display(), updated.len()),
        full: String::new(),
            images: Vec::new(),
    })
}

fn arg_str<'a>(args: &'a serde_json::Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(|v| v.as_str())
}
