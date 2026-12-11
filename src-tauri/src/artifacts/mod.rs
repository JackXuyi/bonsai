//! 产物投影（plan-task-delivery M2）：只读 `tool_calls`，无第二权威表。
//! 打开 / 访达不回正文。预览（plan-artifact-preview）另走 `artifact_preview`：
//! 校验路径后只回有限文本，密钥类不回正文，也不写入日志。

mod media;
mod preview;
mod save;

pub use preview::ArtifactPreview;

#[tauri::command]
pub fn artifact_preview(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, crate::mcp_admin::AgentState>,
    path: String,
) -> Result<ArtifactPreview, String> {
    let conn = store.inner().read_guard().map_err(|e| e.to_string())?;
    preview::load_preview(&agent.app_data, &conn, &path)
}

#[tauri::command]
pub async fn artifact_save_as(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, crate::mcp_admin::AgentState>,
    path: String,
) -> Result<save::ArtifactSaveResult, String> {
    let src = {
        let conn = store.inner().read_guard().map_err(|e| e.to_string())?;
        save::resolve_save_as_source(&agent.app_data, &conn, &path)?
    };
    save::save_as_resolved(src).await
}

#[tauri::command]
pub async fn artifact_save_text(
    content: String,
    suggested_name: Option<String>,
) -> Result<save::ArtifactSaveResult, String> {
    save::save_text_with_dialog(content, suggested_name).await
}

#[tauri::command]
pub fn media_data_url(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, crate::mcp_admin::AgentState>,
    path: String,
) -> Result<String, String> {
    let conn = store.inner().read_guard().map_err(|e| e.to_string())?;
    media::media_data_url(&agent.app_data, &conn, &path)
}

/// 远程拉图走 blocking 线程，避免卡住 UI 线程（AGENTS §11）。
#[tauri::command]
pub async fn media_fetch_url(url: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || media::media_fetch_url(&url))
        .await
        .map_err(|e| format!("media_fetch_failed:{e}"))?
}

use std::path::{Path, PathBuf};
use std::process::Command;

use rusqlite::Connection;
use serde::Serialize;

use crate::filetools::{
    ensure_app_dirs, load_roots, memory_dir, project_workspace_rel_path, resolve_in_roots,
    workspace_dir,
};
use crate::task_memory::deliverable_path;

const WRITE_TOOLS: &[&str] = &["fs_write", "fs_copy", "fs_move", "fs_edit"];
const READ_TOOLS: &[&str] = &["fs_read"];
/// 运行时 `tool` 是种类（`builtin`），工具名在 `action`。测试与旧行把名字写在 `tool`。
const WRITE_MATCH: &str = "(tc.tool IN ('fs_write', 'fs_copy', 'fs_move', 'fs_edit') OR tc.action IN ('fs_write', 'fs_copy', 'fs_move', 'fs_edit'))";

fn named_tool<'a>(tool: &'a str, action: &'a str, names: &[&str]) -> Option<&'a str> {
    if names.contains(&action) {
        Some(action)
    } else if names.contains(&tool) {
        Some(tool)
    } else {
        None
    }
}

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
    conn: &Connection,
    ts: String,
    tool: String,
    action: String,
    summary: String,
    task_id: String,
    session_id: String,
) -> Option<Artifact> {
    let name = named_tool(&tool, &action, WRITE_TOOLS)?;
    let op = tool_op(name)?.to_string();
    let raw = deliverable_path(name, &summary)?;
    let bound = crate::memory::db::session_workspace(conn, &session_id);
    let path = project_workspace_rel_path(&session_id, bound.as_deref(), &raw);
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
pub fn task_artifacts(conn: &Connection, task_id: &str) -> Result<Vec<Artifact>, String> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT tc.ts, tc.tool, tc.action, COALESCE(tc.params_summary, ''),
                COALESCE(t.session_id, '')
         FROM tool_calls tc
         LEFT JOIN tasks t ON t.id = tc.task_id
         WHERE tc.task_id = ?1
           AND tc.outcome = 'ok'
           AND {WRITE_MATCH}
         ORDER BY tc.id ASC"
        ))
        .map_err(|e| format!("artifact_query:{e}"))?;
    let rows = stmt
        .query_map(rusqlite::params![task_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })
        .map_err(|e| format!("artifact_query:{e}"))?;
    let mut out = Vec::new();
    for row in rows {
        let (ts, tool, action, summary, session_id) =
            row.map_err(|e| format!("artifact_query:{e}"))?;
        if let Some(a) = map_write_row(
            conn,
            ts,
            tool,
            action,
            summary,
            task_id.to_string(),
            session_id,
        ) {
            push_unique(&mut out, a);
        }
    }
    Ok(out)
}

/// 本会话近期产物（最新在前）。
pub fn session_artifacts(
    conn: &Connection,
    session_id: &str,
    limit: i64,
) -> Result<Vec<Artifact>, String> {
    let lim = limit.clamp(1, 100);
    let mut stmt = conn
        .prepare(&format!(
            "SELECT tc.ts, tc.tool, tc.action, COALESCE(tc.params_summary, ''),
                COALESCE(tc.task_id, ''), COALESCE(t.session_id, '')
         FROM tool_calls tc
         JOIN tasks t ON t.id = tc.task_id
         WHERE t.session_id = ?1
           AND tc.outcome = 'ok'
           AND {WRITE_MATCH}
         ORDER BY tc.id DESC
         LIMIT ?2"
        ))
        .map_err(|e| format!("artifact_query:{e}"))?;
    let rows = stmt
        .query_map(rusqlite::params![session_id, lim], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
            ))
        })
        .map_err(|e| format!("artifact_query:{e}"))?;
    let mut out = Vec::new();
    for row in rows {
        let (ts, tool, action, summary, task_id, sid) =
            row.map_err(|e| format!("artifact_query:{e}"))?;
        if let Some(mut a) = map_write_row(conn, ts, tool, action, summary, task_id, sid) {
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
    Ok(out)
}

/// 某日写家族产物（按 tool ts 的日期）。
pub fn day_artifacts(conn: &Connection, day: &str) -> Result<Vec<Artifact>, String> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT tc.ts, tc.tool, tc.action, COALESCE(tc.params_summary, ''),
                COALESCE(tc.task_id, ''), COALESCE(t.session_id, '')
         FROM tool_calls tc
         LEFT JOIN tasks t ON t.id = tc.task_id
         WHERE tc.outcome = 'ok'
           AND {WRITE_MATCH}
           AND substr(tc.ts, 1, 10) = ?1
         ORDER BY tc.id ASC"
        ))
        .map_err(|e| format!("artifact_query:{e}"))?;
    let rows = stmt
        .query_map(rusqlite::params![day], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
            ))
        })
        .map_err(|e| format!("artifact_query:{e}"))?;
    let mut out = Vec::new();
    for row in rows {
        let (ts, tool, action, summary, task_id, sid) =
            row.map_err(|e| format!("artifact_query:{e}"))?;
        if let Some(mut a) = map_write_row(conn, ts, tool, action, summary, task_id, sid) {
            if a.task_id.as_deref() == Some("") {
                a.task_id = None;
            }
            push_unique(&mut out, a);
        }
    }
    Ok(out)
}

fn count_tools(conn: &Connection, day: &str, tools: &[&str]) -> Result<i64, String> {
    let n = tools.len();
    let tool_ph = (0..n)
        .map(|i| format!("?{}", i + 2))
        .collect::<Vec<_>>()
        .join(", ");
    let action_ph = (0..n)
        .map(|i| format!("?{}", i + 2 + n))
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "SELECT COUNT(*) FROM tool_calls
         WHERE outcome = 'ok'
           AND substr(ts, 1, 10) = ?1
           AND (tool IN ({tool_ph}) OR action IN ({action_ph}))"
    );
    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("artifact_query:{e}"))?;
    let mut params: Vec<rusqlite::types::Value> = Vec::with_capacity(1 + n * 2);
    params.push(day.to_string().into());
    for t in tools {
        params.push((*t).to_string().into());
    }
    for t in tools {
        params.push((*t).to_string().into());
    }
    stmt.query_row(rusqlite::params_from_iter(params), |row| row.get(0))
        .map_err(|e| format!("artifact_query:{e}"))
}

pub fn day_fs_counts(conn: &Connection, day: &str) -> Result<DayFsCounts, String> {
    Ok(DayFsCounts {
        day: day.to_string(),
        writes: count_tools(conn, day, WRITE_TOOLS)?,
        reads: count_tools(conn, day, READ_TOOLS)?,
    })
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

fn command_ok(status: std::process::ExitStatus) -> Result<(), String> {
    if status.success() {
        Ok(())
    } else {
        Err("artifact_open_failed:系统打不开这个文件".into())
    }
}

fn open_path(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let status = Command::new("open")
            .arg(path)
            .status()
            .map_err(|e| e.to_string())?;
        return command_ok(status);
    }
    #[cfg(target_os = "linux")]
    {
        let status = Command::new("xdg-open")
            .arg(path)
            .status()
            .map_err(|e| e.to_string())?;
        return command_ok(status);
    }
    #[cfg(target_os = "windows")]
    {
        let status = Command::new("cmd")
            .args(["/C", "start", "", &path.to_string_lossy()])
            .status()
            .map_err(|e| e.to_string())?;
        return command_ok(status);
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
        let status = Command::new("open")
            .args(["-R"])
            .arg(path)
            .status()
            .map_err(|e| e.to_string())?;
        return command_ok(status);
    }
    #[cfg(target_os = "linux")]
    {
        // 无统一「显示文件」；打开父目录
        let parent = path.parent().unwrap_or(path);
        let status = Command::new("xdg-open")
            .arg(parent)
            .status()
            .map_err(|e| e.to_string())?;
        return command_ok(status);
    }
    #[cfg(target_os = "windows")]
    {
        let status = Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .status()
            .map_err(|e| e.to_string())?;
        return command_ok(status);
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
    let conn = store.inner().read_guard().map_err(|e| e.to_string())?;
    task_artifacts(&conn, &task_id)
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
    let conn = store.inner().read_guard().map_err(|e| e.to_string())?;
    session_artifacts(&conn, &session_id, limit.unwrap_or(20))
}

#[tauri::command]
pub fn artifact_day_counts(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    day: Option<String>,
) -> Result<DayFsCounts, String> {
    let day = day.unwrap_or_else(|| chrono::Local::now().date_naive().to_string());
    let conn = store.inner().read_guard().map_err(|e| e.to_string())?;
    day_fs_counts(&conn, &day)
}

#[tauri::command]
pub fn artifact_open(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    agent: tauri::State<'_, crate::mcp_admin::AgentState>,
    path: String,
) -> Result<(), String> {
    let resolved = {
        let conn = store.inner().read_guard().map_err(|e| e.to_string())?;
        resolve_openable(&agent.app_data, &conn, &path)?
    };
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
    let resolved = {
        let conn = store.inner().read_guard().map_err(|e| e.to_string())?;
        resolve_openable(&agent.app_data, &conn, &path)?
    };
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

        let arts = task_artifacts(&conn, &id).unwrap();
        assert_eq!(arts.len(), 2, "{arts:?}");
        // 未绑用户目录 → 投影到 sessions/<id>/（与 effective_workspace 一致）
        assert_eq!(arts[0].path, "sessions/sess-a/notes/a.md");
        assert_eq!(arts[0].op, "write");
        assert_eq!(arts[0].session_id, "sess-a");
        assert_eq!(arts[1].path, "sessions/sess-a/exports/y.md");
        assert_eq!(arts[1].op, "copy");
        assert!(arts.iter().all(|a| a.task_id.as_deref() == Some(id.as_str())));

        let sess = session_artifacts(&conn, "sess-a", 10).unwrap();
        assert_eq!(sess.len(), 2);

        let day = arts[0].created_at.get(..10).unwrap_or("");
        let counts = day_fs_counts(&conn, day).unwrap();
        assert_eq!(counts.writes, 2);
        assert_eq!(counts.reads, 1);
        drop(conn);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn task_artifacts_reads_action_when_tool_is_kind() {
        let dir = std::env::temp_dir().join(format!(
            "bonsai-art-kind-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let store = crate::memory::MemoryStore::open(&dir.join("t.sqlite3")).unwrap();
        let conn = store.write_guard().unwrap();
        let id = db::task_start_in(&conn, "改笔记", Some("sess-b")).unwrap();
        db::log_agent_tool_call(
            &conn,
            "builtin",
            "fs_edit",
            "ok",
            "ok",
            Some("path：notes/lake.md\nnew_string：正文"),
            None,
            false,
            Some(1),
            Some(&id),
        )
        .unwrap();
        let arts = task_artifacts(&conn, &id).unwrap();
        assert_eq!(arts.len(), 1, "{arts:?}");
        assert_eq!(arts[0].path, "sessions/sess-b/notes/lake.md");
        assert_eq!(arts[0].op, "write");
        let sess = session_artifacts(&conn, "sess-b", 10).unwrap();
        assert_eq!(sess.len(), 1);
        let day = arts[0].created_at.get(..10).unwrap_or("");
        assert_eq!(day_fs_counts(&conn, day).unwrap().writes, 1);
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

    #[test]
    fn resolve_openable_session_sandbox_html() {
        let dir = std::env::temp_dir().join(format!(
            "bonsai-art-sess-html-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let sess = crate::filetools::ensure_session_dirs(&dir, "sess-html").unwrap();
        let file = sess.join("shoe-cabinet.html");
        std::fs::write(&file, "<p>hi</p>").unwrap();
        let store = crate::memory::MemoryStore::open(&dir.join("t.sqlite3")).unwrap();
        let conn = store.write_guard().unwrap();
        // 裸相对路径拼到共享 workspace/ → 文件不存在
        let bare = preview::load_preview(&dir, &conn, "shoe-cabinet.html").unwrap_err();
        assert!(bare.starts_with("artifact_not_found:"), "{bare}");
        let resolved =
            resolve_openable(&dir, &conn, "sessions/sess-html/shoe-cabinet.html").unwrap();
        assert_eq!(resolved, file.canonicalize().unwrap());
        let preview = preview::load_preview(
            &dir,
            &conn,
            "sessions/sess-html/shoe-cabinet.html",
        )
        .unwrap();
        assert_eq!(preview.kind, "html");
        assert!(preview.text.as_deref().unwrap_or("").contains("<p>hi</p>"));
        drop(conn);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn task_artifacts_surfaces_query_errors() {
        let dir = std::env::temp_dir().join(format!(
            "bonsai-art-bad-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let store = crate::memory::MemoryStore::open(&dir.join("t.sqlite3")).unwrap();
        let conn = store.write_guard().unwrap();
        conn.execute_batch("DROP TABLE tool_calls;").unwrap();
        let err = task_artifacts(&conn, "missing").unwrap_err();
        assert!(err.starts_with("artifact_query:"), "{err}");
        drop(conn);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
