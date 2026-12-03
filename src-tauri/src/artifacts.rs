//! 产物投影（plan-task-delivery M2）：只读 `tool_calls`，无第二权威表。
//! UI：打开 / 访达显示；正文不进 IPC。

use std::path::{Path, PathBuf};
use std::process::Command;

use rusqlite::Connection;
use serde::Serialize;

use crate::filetools::{
    ensure_app_dirs, load_roots, memory_dir, resolve_in_roots, workspace_dir,
};
use crate::task_memory::deliverable_path;

const WRITE_TOOLS: &[&str] = &["fs_write", "fs_copy", "fs_move", "fs_edit"];
const READ_TOOLS: &[&str] = &["fs_read"];

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Artifact {
    pub path: String,
    pub op: String,
    pub task_id: Option<String>,
    pub session_id: String,
    pub created_at: String,
    pub bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DayFsCounts {
    pub day: String,
    pub writes: i64,
    pub reads: i64,
}

fn tool_op(tool: &str) -> Option<&'static str> {
    match tool {
        "fs_write" | "fs_edit" => Some("write"),
        "fs_copy" => Some("copy"),
        "fs_move" => Some("move"),
        "fs_read" => Some("read"),
        _ => None,
    }
}

fn push_unique(out: &mut Vec<Artifact>, item: Artifact) {
    if let Some(existing) = out.iter_mut().find(|a| a.path == item.path) {
        *existing = item;
    } else {
        out.push(item);
    }
}

fn map_write_row(
    ts: String,
    tool: String,
    summary: String,
    task_id: String,
    session_id: String,
) -> Option<Artifact> {
    let op = tool_op(&tool)?.to_string();
    if !WRITE_TOOLS.contains(&tool.as_str()) {
        return None;
    }
    let path = deliverable_path(&tool, &summary)?;
    Some(Artifact {
        path,
        op,
        task_id: Some(task_id),
        session_id,
        created_at: ts,
        bytes: None,
    })
}

/// 本任务成功写家族产物（路径去重，保留最后一次）。
pub fn task_artifacts(conn: &Connection, task_id: &str) -> Vec<Artifact> {
    let Ok(mut stmt) = conn.prepare(
        "SELECT tc.ts, tc.tool, COALESCE(tc.params_summary, ''),
                COALESCE(t.session_id, '')
         FROM tool_calls tc
         LEFT JOIN tasks t ON t.id = tc.task_id
         WHERE tc.task_id = ?1
           AND tc.outcome = 'ok'
           AND tc.tool IN ('fs_write', 'fs_copy', 'fs_move', 'fs_edit')
         ORDER BY tc.id ASC",
    ) else {
        return Vec::new();
    };
    let rows = stmt.query_map(rusqlite::params![task_id], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
        ))
    });
    let Ok(rows) = rows else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for row in rows.flatten() {
        let (ts, tool, summary, session_id) = row;
        if let Some(a) = map_write_row(ts, tool, summary, task_id.to_string(), session_id) {
            push_unique(&mut out, a);
        }
    }
    out
}

/// 本会话近期产物（最新在前）。
pub fn session_artifacts(conn: &Connection, session_id: &str, limit: i64) -> Vec<Artifact> {
    let lim = limit.clamp(1, 100);
    let Ok(mut stmt) = conn.prepare(
        "SELECT tc.ts, tc.tool, COALESCE(tc.params_summary, ''),
                COALESCE(tc.task_id, ''), COALESCE(t.session_id, '')
         FROM tool_calls tc
         JOIN tasks t ON t.id = tc.task_id
         WHERE t.session_id = ?1
           AND tc.outcome = 'ok'
           AND tc.tool IN ('fs_write', 'fs_copy', 'fs_move', 'fs_edit')
         ORDER BY tc.id DESC
         LIMIT ?2",
    ) else {
        return Vec::new();
    };
    let rows = stmt.query_map(rusqlite::params![session_id, lim], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
        ))
    });
    let Ok(rows) = rows else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for row in rows.flatten() {
        let (ts, tool, summary, task_id, sid) = row;
        if let Some(mut a) = map_write_row(ts, tool, summary, task_id, sid) {
            // DESC 扫描：首次见到的 path 即最新，后续同 path 跳过
            if out.iter().any(|x: &Artifact| x.path == a.path) {
                continue;
            }
            if a.task_id.as_deref() == Some("") {
                a.task_id = None;
            }
            out.push(a);
        }
    }
    out
}

/// 某日写家族产物（按任务时间日：`substr(created_at,1,10)` 或 tool ts）。
pub fn day_artifacts(conn: &Connection, day: &str) -> Vec<Artifact> {
    let Ok(mut stmt) = conn.prepare(
        "SELECT tc.ts, tc.tool, COALESCE(tc.params_summary, ''),
                COALESCE(tc.task_id, ''), COALESCE(t.session_id, '')
         FROM tool_calls tc
         LEFT JOIN tasks t ON t.id = tc.task_id
         WHERE tc.outcome = 'ok'
           AND tc.tool IN ('fs_write', 'fs_copy', 'fs_move', 'fs_edit')
           AND substr(tc.ts, 1, 10) = ?1
         ORDER BY tc.id ASC",
    ) else {
        return Vec::new();
    };
    let rows = stmt.query_map(rusqlite::params![day], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
        ))
    });
    let Ok(rows) = rows else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for row in rows.flatten() {
        let (ts, tool, summary, task_id, sid) = row;
        if let Some(mut a) = map_write_row(ts, tool, summary, task_id, sid) {
            if a.task_id.as_deref() == Some("") {
                a.task_id = None;
            }
            push_unique(&mut out, a);
        }
    }
    out
}

fn count_tools(conn: &Connection, day: &str, tools: &[&str]) -> i64 {
    let placeholders = tools
        .iter()
        .enumerate()
        .map(|(i, _)| format!("?{}", i + 2))
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "SELECT COUNT(*) FROM tool_calls
         WHERE outcome = 'ok'
           AND substr(ts, 1, 10) = ?1
           AND tool IN ({placeholders})"
    );
    let Ok(mut stmt) = conn.prepare(&sql) else {
        return 0;
    };
    let mut params: Vec<rusqlite::types::Value> = Vec::with_capacity(1 + tools.len());
    params.push(day.to_string().into());
    for t in tools {
        params.push((*t).to_string().into());
    }
    stmt.query_row(rusqlite::params_from_iter(params), |row| row.get(0))
        .unwrap_or(0)
}

pub fn day_fs_counts(conn: &Connection, day: &str) -> DayFsCounts {
    DayFsCounts {
        day: day.to_string(),
        writes: count_tools(conn, day, WRITE_TOOLS),
        reads: count_tools(conn, day, READ_TOOLS),
    }
}

/// 将审计路径解析为可打开的绝对路径，并校验落在工作区 / memory / 用户 roots。
pub fn resolve_openable(
    app_data: &Path,
    conn: &Connection,
    raw: &str,
) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("artifact_path_empty:路径为空".into());
    }
    let ws = workspace_dir(app_data);
    let mem = memory_dir(app_data);
    let _ = ensure_app_dirs(app_data);

    let candidate = {
        let p = Path::new(trimmed);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            ws.join(p)
        }
    };
    let candidate_str = candidate.to_string_lossy().to_string();

    let mut roots = load_roots(conn);
    roots.push(ws);
    roots.push(mem);

    resolve_in_roots(&roots, &candidate_str)
        .map(|(_, path)| path)
        .map_err(|_| "artifact_outside:路径不在授权目录".into())
}

fn open_path(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(path)
            .status()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(path)
            .status()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "", &path.to_string_lossy()])
            .status()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = path;
        Err("unsupported platform".into())
    }
}

fn reveal_path(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .args(["-R"])
            .arg(path)
            .status()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        // 无统一「显示文件」；打开父目录
        let parent = path.parent().unwrap_or(path);
        Command::new("xdg-open")
            .arg(parent)
            .status()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .status()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = path;
        Err("unsupported platform".into())
    }
}

// ------------------------------------------------------------------ commands

#[tauri::command]
pub fn artifact_list_task(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    task_id: String,
) -> Result<Vec<Artifact>, String> {
    if task_id.trim().is_empty() {
        return Err("artifact_bad_task:缺少 task_id".into());
    }
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    Ok(task_artifacts(&conn, &task_id))
}

#[tauri::command]
pub fn artifact_list_session(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    session_id: String,
    limit: Option<i64>,
) -> Result<Vec<Artifact>, String> {
    if session_id.trim().is_empty() {
        return Err("artifact_bad_session:缺少 session_id".into());
    }
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    Ok(session_artifacts(&conn, &session_id, limit.unwrap_or(20)))
}

#[tauri::command]
pub fn artifact_day_counts(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    day: Option<String>,
) -> Result<DayFsCounts, String> {
    let day = day.unwrap_or_else(|| chrono::Local::now().date_naive().to_string());
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    Ok(day_fs_counts(&conn, &day))
}

#[tauri::command]
pub fn artifact_open(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, crate::mcp_admin::AgentState>,
    path: String,
) -> Result<(), String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    let resolved = resolve_openable(&agent.app_data, &conn, &path)?;
    if !resolved.exists() {
        return Err("artifact_not_found:找不到该文件".into());
    }
    open_path(&resolved)
}

#[tauri::command]
pub fn artifact_reveal(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, crate::mcp_admin::AgentState>,
    path: String,
) -> Result<(), String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    let resolved = resolve_openable(&agent.app_data, &conn, &path)?;
    if !resolved.exists() {
        return Err("artifact_not_found:找不到该文件".into());
    }
    reveal_path(&resolved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::db;

    #[test]
    fn task_artifacts_write_and_copy_dest_only() {
        let dir = std::env::temp_dir().join(format!(
            "bonsai-art-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let store = crate::memory::MemoryStore::open(&dir.join("t.sqlite3")).unwrap();
        let conn = store.write_guard().unwrap();
        let id = db::task_start_in(&conn, "写笔记", Some("sess-a")).unwrap();
        db::log_agent_tool_call(
            &conn,
            "fs_write",
            "fs_write",
            "ok",
            "ok",
            Some("路径：notes/a.md\n内容预览：secret"),
            None,
            false,
            Some(1),
            Some(&id),
        )
        .unwrap();
        db::log_agent_tool_call(
            &conn,
            "fs_copy",
            "fs_copy",
            "ok",
            "ok",
            Some("从：/tmp/x\n到：exports/y.md"),
            None,
            false,
            Some(1),
            Some(&id),
        )
        .unwrap();
        db::log_agent_tool_call(
            &conn,
            "fs_read",
            "fs_read",
            "ok",
            "ok",
            Some("路径：notes/a.md"),
            None,
            false,
            Some(1),
            Some(&id),
        )
        .unwrap();

        let arts = task_artifacts(&conn, &id);
        assert_eq!(arts.len(), 2, "{arts:?}");
        assert_eq!(arts[0].path, "notes/a.md");
        assert_eq!(arts[0].op, "write");
        assert_eq!(arts[0].session_id, "sess-a");
        assert_eq!(arts[1].path, "exports/y.md");
        assert_eq!(arts[1].op, "copy");
        assert!(arts.iter().all(|a| a.task_id.as_deref() == Some(id.as_str())));

        let sess = session_artifacts(&conn, "sess-a", 10);
        assert_eq!(sess.len(), 2);

        let day = arts[0].created_at.get(..10).unwrap_or("");
        let counts = day_fs_counts(&conn, day);
        assert_eq!(counts.writes, 2);
        assert_eq!(counts.reads, 1);
        drop(conn);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_openable_workspace_relative() {
        let dir = std::env::temp_dir().join(format!(
            "bonsai-art-open-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let (ws, _) = crate::filetools::ensure_app_dirs(&dir).unwrap();
        let file = ws.join("notes").join("hi.md");
        std::fs::write(&file, "hi").unwrap();
        let store = crate::memory::MemoryStore::open(&dir.join("t.sqlite3")).unwrap();
        let conn = store.write_guard().unwrap();
        let resolved = resolve_openable(&dir, &conn, "notes/hi.md").unwrap();
        assert_eq!(resolved, file.canonicalize().unwrap());
        assert!(resolve_openable(&dir, &conn, "/etc/passwd").is_err());
        drop(conn);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
