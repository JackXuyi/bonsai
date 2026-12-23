//! fs_write / copy / move / delete.
use std::path::{Path, PathBuf};

use crate::agent_tools::ToolOutput;

use super::app_workspace::{resolve_fs_path, PathIntent};
use super::caps::MAX_TRANSFER_BYTES;
use super::error::FileError;
use super::path::{resolve_in_roots, within_root};

// ---------------------------------------------------------------- write

pub(crate) const MAX_WRITE_BYTES: usize = 512 * 1024;
/// 同目录临时文件前缀（rename 原子落盘；崩溃残留由下次写入顺手清理）。
pub(crate) const TEMP_PREFIX: &str = ".bonsai-tmp-";

pub(crate) fn fs_write(
    roots: &[PathBuf],
    workspace: &Path,
    memory: Option<&Path>,
    readonly_roots: &[PathBuf],
    args: &serde_json::Value,
) -> Result<ToolOutput, FileError> {
    let content = args
        .get("content")
        .and_then(|v| v.as_str())
        .ok_or_else(|| FileError::new("fs_bad_content", "缺少要写入的文本 content"))?;
    if content.len() > MAX_WRITE_BYTES {
        return Err(FileError::too_large(MAX_WRITE_BYTES));
    }
    let (_, resolved) = resolve_fs_path(
        roots,
        workspace,
        memory,
        readonly_roots,
        args,
        PathIntent::Write,
    )?;
    if resolved.is_dir() {
        return Err(FileError::new("fs_is_dir", "目标是目录，不能写入"));
    }
    if resolved.exists() {
        return Err(FileError::exists());
    }
    let dir = resolved.parent().ok_or_else(FileError::relative)?;
    if !dir.is_dir() {
        // 嵌套目录不存在：不代建（plan §3.4，not_found 语义）
        return Err(FileError::not_found());
    }
    // 顺手清理同前缀崩溃残留（本进程或上次崩溃留下的 temp）。
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let name = e.file_name();
            if name.to_string_lossy().starts_with(TEMP_PREFIX) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    let temp = dir.join(format!(
        "{TEMP_PREFIX}{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default()
    ));
    {
        use std::io::Write;
        let mut f = std::fs::File::create(&temp).map_err(FileError::io)?;
        f.write_all(content.as_bytes()).map_err(FileError::io)?;
        f.sync_all().map_err(FileError::io)?;
    }
    std::fs::rename(&temp, &resolved).map_err(FileError::io)?;
    Ok(ToolOutput {
        display: Vec::new(),
        summary: format!("已新建 {}（{} 字节）", resolved.display(), content.len()),
        full: String::new(),
            images: Vec::new(),
    })
}

// ---------------------------------------------------------------- copy / move (plan-files/v2)

/// 解析 from/to：双路径均过 [`resolve_in_roots`]；源须为已存在文件；
/// 目标不得已存在；目标父目录须存在；不代建嵌套目录。
fn reject_readonly(resolved: &Path, readonly_roots: &[PathBuf]) -> Result<(), FileError> {
    for r in readonly_roots {
        let Ok(cr) = r.canonicalize() else {
            continue;
        };
        if within_root(resolved, &cr) {
            return Err(FileError::new(
                "fs_memory_readonly",
                "任务记忆目录只读，不能写入或删除",
            ));
        }
    }
    Ok(())
}

fn resolve_transfer(
    roots: &[PathBuf],
    readonly_roots: &[PathBuf],
    args: &serde_json::Value,
) -> Result<(PathBuf, PathBuf), FileError> {
    let from = args
        .get("from")
        .and_then(|v| v.as_str())
        .filter(|p| !p.is_empty())
        .ok_or_else(|| FileError::new("fs_bad_path", "缺少源路径 from"))?;
    let to = args
        .get("to")
        .and_then(|v| v.as_str())
        .filter(|p| !p.is_empty())
        .ok_or_else(|| FileError::new("fs_bad_path", "缺少目标路径 to"))?;
    let (_, src) = resolve_in_roots(roots, from)?;
    let (_, dst) = resolve_in_roots(roots, to)?;
    reject_readonly(&src, readonly_roots)?;
    reject_readonly(&dst, readonly_roots)?;
    if src == dst {
        return Err(FileError::same_path());
    }
    if !src.exists() {
        return Err(FileError::not_found());
    }
    if src.is_dir() {
        return Err(FileError::is_dir("源"));
    }
    if !src.is_file() {
        return Err(FileError::new("fs_not_file", "源不是普通文件"));
    }
    if dst.exists() {
        return Err(FileError::exists());
    }
    let parent = dst.parent().ok_or_else(FileError::relative)?;
    if !parent.is_dir() {
        return Err(FileError::not_found());
    }
    Ok((src, dst))
}

fn transfer_size_ok(src: &Path) -> Result<u64, FileError> {
    let meta = std::fs::metadata(src).map_err(FileError::io)?;
    let len = meta.len();
    if len > MAX_TRANSFER_BYTES {
        return Err(FileError::too_large(MAX_TRANSFER_BYTES as usize));
    }
    Ok(len)
}

/// Unix EXDEV=18；Windows ERROR_NOT_SAME_DEVICE=17。不依赖未稳定/过新 ErrorKind。
fn is_cross_device(e: &std::io::Error) -> bool {
    match e.raw_os_error() {
        #[cfg(unix)]
        Some(18) => true,
        #[cfg(windows)]
        Some(17) => true,
        _ => false,
    }
}

pub(crate) fn fs_copy(
    roots: &[PathBuf],
    readonly_roots: &[PathBuf],
    args: &serde_json::Value,
) -> Result<ToolOutput, FileError> {
    let (src, dst) = resolve_transfer(roots, readonly_roots, args)?;
    let len = transfer_size_ok(&src)?;
    std::fs::copy(&src, &dst).map_err(FileError::io)?;
    Ok(ToolOutput {
        display: Vec::new(),
        summary: format!(
            "已复制 {} → {}（{} 字节）",
            src.display(),
            dst.display(),
            len
        ),
        full: String::new(),
            images: Vec::new(),
    })
}

pub(crate) fn fs_move(
    roots: &[PathBuf],
    readonly_roots: &[PathBuf],
    args: &serde_json::Value,
) -> Result<ToolOutput, FileError> {
    let (src, dst) = resolve_transfer(roots, readonly_roots, args)?;
    let len = transfer_size_ok(&src)?;
    match std::fs::rename(&src, &dst) {
        Ok(()) => {}
        Err(e) if is_cross_device(&e) => {
            // EXDEV：跨卷 rename 失败 → 拷贝后删源（仍不覆盖：dst 已闸门）。
            std::fs::copy(&src, &dst).map_err(FileError::io)?;
            if let Err(rm) = std::fs::remove_file(&src) {
                let _ = std::fs::remove_file(&dst);
                return Err(FileError::io(rm));
            }
        }
        Err(e) => return Err(FileError::io(e)),
    }
    Ok(ToolOutput {
        display: Vec::new(),
        summary: format!(
            "已移动 {} → {}（{} 字节）",
            src.display(),
            dst.display(),
            len
        ),
        full: String::new(),
            images: Vec::new(),
    })
}

// ---------------------------------------------------------------- delete (plan-files/v3)

pub(crate) fn fs_delete(
    roots: &[PathBuf],
    readonly_roots: &[PathBuf],
    args: &serde_json::Value,
) -> Result<ToolOutput, FileError> {
    let path = args
        .get("path")
        .and_then(|v| v.as_str())
        .filter(|p| !p.is_empty())
        .ok_or_else(|| FileError::new("fs_bad_path", "缺少要删除的文件路径 path"))?;
    let (_, resolved) = resolve_in_roots(roots, path)?;
    reject_readonly(&resolved, readonly_roots)?;
    if !resolved.exists() {
        return Err(FileError::not_found());
    }
    if resolved.is_dir() {
        return Err(FileError::is_dir("目标"));
    }
    if !resolved.is_file() {
        return Err(FileError::new("fs_not_file", "目标不是普通文件"));
    }
    let len = std::fs::metadata(&resolved).map(|m| m.len()).unwrap_or(0);
    std::fs::remove_file(&resolved).map_err(FileError::io)?;
    Ok(ToolOutput {
        display: Vec::new(),
        summary: format!("已删除 {}（{} 字节）", resolved.display(), len),
        full: String::new(),
            images: Vec::new(),
    })
}
