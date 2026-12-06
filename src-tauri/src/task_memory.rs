//! 任务日记忆投影（plan-task-delivery M0 / plan-app-workspace-memory）。
//! SQLite（tasks + tool_calls）仍是权威；markdown 可丢可重建。

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use chrono::Local;
use rusqlite::Connection;

use crate::filetools::memory_dir;

const REPLY_CHARS: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsTouch {
    pub path: String,
    pub op: &'static str,
    pub ts: String,
    pub outcome: String,
}

/// 从审计投影本任务成功触达的文件路径（只路径，无正文）。
pub fn task_fs_touches(conn: &Connection, task_id: &str) -> Vec<FsTouch> {
    let Ok(mut stmt) = conn.prepare(
        "SELECT ts, tool, action, outcome, COALESCE(params_summary, '')
         FROM tool_calls
         WHERE task_id = ?1
           AND outcome = 'ok'
           AND (tool IN ('fs_write', 'fs_copy', 'fs_move', 'fs_delete', 'fs_edit', 'fs_read')
                OR action IN ('fs_write', 'fs_copy', 'fs_move', 'fs_delete', 'fs_edit', 'fs_read'))
         ORDER BY id ASC",
    ) else {
        return Vec::new();
    };
    let rows = stmt.query_map(rusqlite::params![task_id], |row| {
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
        let (ts, tool, action, outcome, summary) = row;
        let name = if matches!(
            tool.as_str(),
            "fs_write" | "fs_copy" | "fs_move" | "fs_delete" | "fs_edit" | "fs_read"
        ) {
            tool
        } else {
            action
        };
        let op = match name.as_str() {
            "fs_write" | "fs_edit" => "write",
            "fs_copy" => "copy",
            "fs_move" => "move",
            "fs_delete" => "delete",
            "fs_read" => "read",
            _ => continue,
        };
        for path in paths_from_summary(&name, &summary) {
            out.push(FsTouch {
                path,
                op,
                ts: ts.clone(),
                outcome: outcome.clone(),
            });
        }
    }
    out
}

/// 从 params_summary 抽出路径行（日 memory / 产物投影共用）。
pub(crate) fn paths_from_summary(tool: &str, summary: &str) -> Vec<String> {
    match tool {
        "fs_copy" | "fs_move" => {
            let mut paths = Vec::new();
            for line in summary.lines() {
                if let Some(rest) = line.strip_prefix("从：").or_else(|| line.strip_prefix("到："))
                {
                    let p = rest.trim();
                    if !p.is_empty() {
                        paths.push(p.to_string());
                    }
                }
            }
            paths
        }
        _ => {
            for line in summary.lines() {
                if let Some(rest) = line
                    .strip_prefix("路径：")
                    .or_else(|| line.strip_prefix("删除："))
                    .or_else(|| line.strip_prefix("path："))
                {
                    let p = rest.trim();
                    if !p.is_empty() {
                        return vec![p.to_string()];
                    }
                }
            }
            Vec::new()
        }
    }
}

/// 写家族交付路径：write/edit → 目标；copy/move →「到：」；其余无。
pub(crate) fn deliverable_path(tool: &str, summary: &str) -> Option<String> {
    match tool {
        "fs_write" | "fs_edit" => paths_from_summary(tool, summary).into_iter().next(),
        "fs_copy" | "fs_move" => {
            for line in summary.lines() {
                if let Some(rest) = line.strip_prefix("到：") {
                    let p = rest.trim();
                    if !p.is_empty() {
                        return Some(p.to_string());
                    }
                }
            }
            None
        }
        _ => None,
    }
}

fn clip_chars(s: &str, max: usize) -> String {
    let count = s.chars().count();
    if count <= max {
        return s.to_string();
    }
    let truncated: String = s.chars().take(max).collect();
    format!("{truncated}…[截断]")
}

/// 锁内抄好的一段日记忆。写文件不再碰数据库。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayBlock {
    pub day: String,
    pub body: String,
    pub task_id: String,
}

fn mem_file_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

fn day_hm_from_created(created: &str) -> (String, String) {
    if created.len() >= 10 && created.as_bytes().get(4) == Some(&b'-') {
        let day = created[..10].to_string();
        let hm = created.get(11..16).filter(|s| s.len() == 5).unwrap_or("00:00");
        return (day, hm.to_string());
    }
    let now = Local::now();
    (now.date_naive().to_string(), now.format("%H:%M").to_string())
}

fn render_block(
    hm: &str,
    task_id: &str,
    status: &str,
    goal: &str,
    tool_calls: i64,
    touches: &[FsTouch],
    reply: &str,
) -> String {
    let mut block = format!("## {hm} · {task_id} · {status}\n\n");
    block.push_str(&format!("- **目标**：{}\n", clip_chars(goal, 80)));
    block.push_str(&format!("- **工具调用**：{tool_calls}\n"));
    if touches.is_empty() {
        block.push_str("- **读写文件**：（无）\n");
    } else {
        block.push_str("- **读写文件**：\n");
        for t in touches {
            block.push_str(&format!("  - {}: {}\n", t.op, t.path));
        }
    }
    block.push_str(&format!(
        "- **回复摘要**：{}\n\n---\n\n",
        clip_chars(reply, REPLY_CHARS)
    ));
    block
}

/// 只查库。调用方放下写锁后再 [`write_day_block`]。
pub fn prepare_day_block(
    conn: &Connection,
    task_id: &str,
    status: &str,
    final_reply: &str,
) -> Result<DayBlock, String> {
    let (goal, tool_calls, created) = conn
        .query_row(
            "SELECT COALESCE(goal, ''), COALESCE(tool_calls, 0), COALESCE(created_at, '')
             FROM tasks WHERE id = ?1",
            rusqlite::params![task_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )
        .unwrap_or_else(|_| (task_id.to_string(), 0, String::new()));
    let touches = task_fs_touches(conn, task_id);
    let (day, hm) = day_hm_from_created(&created);
    Ok(DayBlock {
        day,
        body: render_block(&hm, task_id, status, &goal, tool_calls, &touches, final_reply),
        task_id: task_id.to_string(),
    })
}

/// 追加日文件。同一 `task_id` 已存在则跳过。失败只打日志。
pub fn write_day_block(app_data: &Path, block: &DayBlock) {
    if let Err(e) = write_day_block_inner(app_data, block) {
        log::warn!("task_memory append failed task={}: {e}", block.task_id);
    }
}

fn write_day_block_inner(app_data: &Path, block: &DayBlock) -> Result<(), String> {
    let _guard = mem_file_lock()
        .lock()
        .unwrap_or_else(|p| p.into_inner());
    let mem = memory_dir(app_data);
    std::fs::create_dir_all(&mem).map_err(|e| e.to_string())?;
    let path = mem.join(format!("{}.md", block.day));
    let marker = format!("· {} ·", block.task_id);
    if path.exists() {
        let existing = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        if existing.contains(&marker) {
            return Ok(());
        }
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .map_err(|e| e.to_string())?;
        f.write_all(block.body.as_bytes())
            .map_err(|e| e.to_string())?;
    } else {
        let header = format!("# {} 任务记忆\n\n", block.day);
        std::fs::write(&path, header + &block.body).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// `task_finish` 后追加当日 memory 文件（失败只打日志，不阻断对话）。
/// 生产路径应先 [`prepare_day_block`]、放下数据库锁，再 [`write_day_block`]。
pub fn append_day_memory(
    app_data: &Path,
    conn: &Connection,
    task_id: &str,
    status: &str,
    final_reply: &str,
) {
    match prepare_day_block(conn, task_id, status, final_reply) {
        Ok(block) => write_day_block(app_data, &block),
        Err(e) => log::warn!("task_memory append failed task={task_id}: {e}"),
    }
}

/// 管理/测试：从 DB 重建某日 memory 文件。
pub fn rebuild_day(app_data: &Path, conn: &Connection, day: &str) -> Result<PathBuf, String> {
    let mem = memory_dir(app_data);
    std::fs::create_dir_all(&mem).map_err(|e| e.to_string())?;
    let path = mem.join(format!("{day}.md"));
    let mut body = format!("# {day} 任务记忆\n\n");

    let mut stmt = conn
        .prepare(
            "SELECT id, COALESCE(status,''), COALESCE(goal,''), COALESCE(final_reply,''), COALESCE(created_at,'')
             FROM tasks
             WHERE substr(COALESCE(created_at,''), 1, 10) = ?1
             ORDER BY created_at ASC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(rusqlite::params![day], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    for row in rows.flatten() {
        let (id, status, goal, reply, created) = row;
        let hm = created.get(11..16).unwrap_or("--:--");
        body.push_str(&format!("## {hm} · {id} · {status}\n\n"));
        body.push_str(&format!("- **目标**：{}\n", clip_chars(&goal, 80)));
        let touches = task_fs_touches(conn, &id);
        if touches.is_empty() {
            body.push_str("- **读写文件**：（无）\n");
        } else {
            body.push_str("- **读写文件**：\n");
            for t in &touches {
                body.push_str(&format!("  - {}: {}\n", t.op, t.path));
            }
        }
        body.push_str(&format!(
            "- **回复摘要**：{}\n\n---\n\n",
            clip_chars(&reply, REPLY_CHARS)
        ));
    }
    std::fs::write(&path, body).map_err(|e| e.to_string())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::db;

    fn temp_app() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "bonsai-task-mem-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn append_writes_day_file_with_paths_only() {
        let app = temp_app();
        let store = crate::memory::MemoryStore::open(&app.join("t.sqlite3")).unwrap();
        let conn = store.write_guard().unwrap();
        let id = db::task_start_in(&conn, "整理笔记", Some("s1")).unwrap();
        db::log_agent_tool_call(
            &conn,
            "fs_write",
            "fs_write",
            "ok",
            "ok",
            Some("路径：/tmp/workspace/notes/a.md\n内容预览：secret body"),
            None,
            false,
            Some(1),
            Some(&id),
        )
        .unwrap();
        db::task_finish(&conn, &id, "done", 1, Some("写好了")).unwrap();
        append_day_memory(&app, &conn, &id, "done", "写好了");
        let day = Local::now().date_naive();
        let text = std::fs::read_to_string(memory_dir(&app).join(format!("{day}.md"))).unwrap();
        assert!(text.contains("notes/a.md"), "{text}");
        assert!(text.contains("整理笔记") || text.contains(&id), "{text}");
        assert!(
            !text.contains("secret body"),
            "日 memory 不得含文件正文: {text}"
        );
        drop(conn);
    }

    #[test]
    fn append_uses_created_at_day_and_skips_duplicate() {
        let app = temp_app();
        let store = crate::memory::MemoryStore::open(&app.join("t.sqlite3")).unwrap();
        let conn = store.write_guard().unwrap();
        let id = db::task_start_in(&conn, "跨日", Some("s1")).unwrap();
        conn.execute(
            "UPDATE tasks SET created_at = '2020-01-02 08:15:00' WHERE id = ?1",
            rusqlite::params![id],
        )
        .unwrap();
        append_day_memory(&app, &conn, &id, "done", "写好了");
        append_day_memory(&app, &conn, &id, "done", "写好了");
        let text =
            std::fs::read_to_string(memory_dir(&app).join("2020-01-02.md")).unwrap();
        assert!(text.contains("08:15"), "{text}");
        assert!(text.contains(&id), "{text}");
        assert_eq!(
            text.matches(&format!("· {id} ·")).count(),
            1,
            "同一任务不得重复追加: {text}"
        );
        assert!(!memory_dir(&app)
            .join(format!("{}.md", Local::now().date_naive()))
            .exists()
            || !std::fs::read_to_string(
                memory_dir(&app).join(format!("{}.md", Local::now().date_naive()))
            )
            .unwrap_or_default()
            .contains(&id));
        drop(conn);
    }

    #[test]
    fn paths_from_summary_parses_write_and_copy() {
        assert_eq!(
            paths_from_summary("fs_write", "路径：/a/b.md\n内容预览：x"),
            vec!["/a/b.md".to_string()]
        );
        assert_eq!(
            paths_from_summary("fs_copy", "从：/a/x\n到：/b/y"),
            vec!["/a/x".to_string(), "/b/y".to_string()]
        );
    }
}
