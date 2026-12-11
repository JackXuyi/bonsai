//! 应用内默认工作区 / 任务日记忆目录（plan-task-delivery M0）。
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::error::FileError;
use super::path::{resolve_in_roots, within_root};

pub const WORKSPACE_DIR: &str = "workspace";
pub const MEMORY_DIR: &str = "memory";
pub const EXPORTS_SUB: &str = "exports";
pub const NOTES_SUB: &str = "notes";
/// 未绑用户目录时的会话隔离子树（plan-task-delivery M5 / Q3）。
pub const SESSIONS_SUB: &str = "sessions";

pub fn workspace_dir(app_data: &Path) -> PathBuf {
    app_data.join(WORKSPACE_DIR)
}

pub fn memory_dir(app_data: &Path) -> PathBuf {
    app_data.join(MEMORY_DIR)
}

/// 会话 id 作路径段：仅允许 ascii 小写/数字/连字符（含 `default` 与 uuid）。
pub fn session_path_id_ok(session_id: &str) -> bool {
    !session_id.is_empty()
        && session_id.len() <= 80
        && !session_id.contains("..")
        && session_id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// `workspace/sessions/<id>/`（不做 mkdir）。
pub fn session_workspace_dir(app_data: &Path, session_id: &str) -> Option<PathBuf> {
    if !session_path_id_ok(session_id) {
        return None;
    }
    Some(
        workspace_dir(app_data)
            .join(SESSIONS_SUB)
            .join(session_id),
    )
}

fn ensure_notes_exports(dir: &Path) -> Result<(), String> {
    for sub in [EXPORTS_SUB, NOTES_SUB] {
        std::fs::create_dir_all(dir.join(sub)).map_err(|e| format!("fs_workspace_mkdir:{e}"))?;
    }
    Ok(())
}

/// 确保工作区与约定子目录、日 memory 目录存在。
pub fn ensure_app_dirs(app_data: &Path) -> Result<(PathBuf, PathBuf), String> {
    let ws = workspace_dir(app_data);
    let mem = memory_dir(app_data);
    std::fs::create_dir_all(&ws).map_err(|e| format!("fs_workspace_mkdir:{e}"))?;
    ensure_notes_exports(&ws)?;
    std::fs::create_dir_all(&mem).map_err(|e| format!("fs_workspace_mkdir:{e}"))?;
    Ok((ws, mem))
}

/// 确保会话沙箱 `workspace/sessions/<id>/{notes,exports}` 存在，返回该沙箱根。
pub fn ensure_session_dirs(app_data: &Path, session_id: &str) -> Result<PathBuf, String> {
    let Some(dir) = session_workspace_dir(app_data, session_id) else {
        return Err("fs_bad_session:非法会话 id".into());
    };
    let _ = ensure_app_dirs(app_data)?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("fs_workspace_mkdir:{e}"))?;
    ensure_notes_exports(&dir)?;
    Ok(dir)
}

/// 本轮 `location=workspace` 的权威根：
/// - 已绑用户目录 → 共享应用 `workspace/`（任务目录走绝对路径）
/// - 未绑且会话 id 合法 → `workspace/sessions/<id>/`（M5 防并行互踩）
/// - 否则 → 共享应用 `workspace/`
pub fn effective_workspace(
    app_data: &Path,
    session_id: &str,
    bound_user_dir: Option<&Path>,
) -> Result<PathBuf, String> {
    let (shared, _) = ensure_app_dirs(app_data)?;
    if bound_user_dir.is_some() {
        return Ok(shared);
    }
    if session_path_id_ok(session_id) {
        return ensure_session_dirs(app_data, session_id);
    }
    Ok(shared)
}

/// 把审计里的相对路径投影成相对应用 `workspace/` 根的可打开路径。
///
/// 未绑用户目录时，`location=workspace` 实际落在 `sessions/<id>/`，但
/// `params_summary` 常只记模型入参（如 `shoe-cabinet.html`）。产物预览 /
/// 打开若再拼到共享 `workspace/` 会「找不到该文件」。
pub fn project_workspace_rel_path(
    session_id: &str,
    bound_user_dir: Option<&Path>,
    raw: &str,
) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return trimmed.to_string();
    }
    let p = Path::new(trimmed);
    if p.is_absolute() {
        return trimmed.to_string();
    }
    let norm = trimmed.replace('\\', "/");
    if norm.starts_with("sessions/") {
        return trimmed.to_string();
    }
    if bound_user_dir.is_some() || !session_path_id_ok(session_id) {
        return trimmed.to_string();
    }
    let rel = trimmed.trim_start_matches('/');
    format!("{SESSIONS_SUB}/{session_id}/{rel}")
}

#[derive(Clone, Copy)]
pub enum PathIntent {
    Read,
    Write,
}

/// 解析 fs_read / fs_write 的 path（+ 可选 location）。
/// `location=workspace|memory` 时 path 为相对路径；缺省时仍要求绝对路径。
pub fn resolve_fs_path(
    roots: &[PathBuf],
    workspace: &Path,
    memory: Option<&Path>,
    readonly_roots: &[PathBuf],
    args: &Value,
    intent: PathIntent,
) -> Result<(usize, PathBuf), FileError> {
    let raw = args
        .get("path")
        .and_then(|v| v.as_str())
        .filter(|p| !p.is_empty())
        .ok_or_else(|| FileError::new("fs_bad_path", "缺少路径 path"))?;
    let location = args
        .get("location")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let absolute = match location {
        "" => {
            let p = Path::new(raw);
            if !p.is_absolute() {
                return Err(FileError::relative());
            }
            p.to_path_buf()
        }
        "workspace" => {
            if Path::new(raw).is_absolute() {
                return Err(FileError::new(
                    "fs_bad_path",
                    "location=workspace 时 path 须为相对路径",
                ));
            }
            if workspace.as_os_str().is_empty() || !workspace.exists() {
                return Err(FileError::new("fs_no_workspace", "应用工作区不可用"));
            }
            let _ = intent;
            workspace.join(raw)
        }
        "memory" => {
            if matches!(intent, PathIntent::Write) {
                return Err(FileError::new(
                    "fs_memory_readonly",
                    "任务记忆目录只读，不能写入",
                ));
            }
            let Some(mem) = memory.filter(|p| !p.as_os_str().is_empty()) else {
                return Err(FileError::new("fs_no_memory", "任务记忆目录不可用"));
            };
            if Path::new(raw).is_absolute() {
                return Err(FileError::new(
                    "fs_bad_path",
                    "location=memory 时 path 须为相对路径",
                ));
            }
            mem.join(raw)
        }
        other => {
            return Err(FileError::new(
                "fs_bad_location",
                &format!("未知 location={other}（仅支持 workspace / memory）"),
            ))
        }
    };

    let (idx, resolved) = resolve_in_roots(roots, &absolute.to_string_lossy())?;
    if matches!(intent, PathIntent::Write) {
        for r in readonly_roots {
            let Ok(cr) = r.canonicalize() else {
                continue;
            };
            if within_root(&resolved, &cr) {
                return Err(FileError::new(
                    "fs_memory_readonly",
                    "任务记忆目录只读，不能写入",
                ));
            }
        }
    }
    Ok((idx, resolved))
}

/// 目标是否落在应用工作区内（用于 fs_write 免 Ask）。
pub fn is_under_workspace(workspace: &Path, resolved: &Path) -> bool {
    let Ok(ws) = workspace.canonicalize() else {
        return false;
    };
    within_root(resolved, &ws)
}

/// 根据工具参数判断本次 fs_write 是否应免 Ask（仅应用工作区新建）。
pub fn write_skips_ask(workspace: Option<&Path>, args: &Value) -> bool {
    let Some(ws) = workspace.filter(|p| !p.as_os_str().is_empty()) else {
        return false;
    };
    let roots = vec![ws.to_path_buf()];
    let Ok((_, resolved)) =
        resolve_fs_path(&roots, ws, None, &[], args, PathIntent::Write)
    else {
        return false;
    };
    is_under_workspace(ws, &resolved)
}
