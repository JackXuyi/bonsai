//! 失败 / 循环观测相关 Tauri commands（plan-retry §7.4）。

use serde::Serialize;

use crate::memory::MemoryStore;

use super::kind::{Failure, FailureKind};
use super::loop_guard::{LoopRegistry, LoopStatusDto, SETTING_AUTORESTART};

// ---------------------------------------------------------------- commands

/// 设置页「诊断」只读行（plan-retry §7.4）：turn 失败 + 巩固失败合并，按时间倒序。
#[derive(Debug, Clone, Serialize)]
pub struct FailureRecentDto {
    /// `"turn"` | `"consolidate"`
    pub source: String,
    pub kind: String,
    pub hint: String,
    /// ISO 时间（turn=`ts`；consolidate=`finished_at`/`started_at`）
    pub at: String,
}

/// 合并 `turn_trace.error_kind`（仅未落 assistant 的失败轮）与
/// `consolidate_runs.error`，取最近 `limit` 条（默认 10，上限 50）。
pub fn list_recent_failures(
    conn: &rusqlite::Connection,
    limit: u32,
) -> rusqlite::Result<Vec<FailureRecentDto>> {
    let cap = limit.clamp(1, 50) as usize;
    let fetch = (cap * 2).max(20) as i64; // 每源多取一点再归并截断

    let mut rows: Vec<(String, FailureRecentDto)> = Vec::new();

    {
        let mut stmt = conn.prepare(
            "SELECT error_kind, ts FROM turn_trace
             WHERE error_kind IS NOT NULL AND TRIM(error_kind) != ''
               AND assistant_event_id IS NULL
             ORDER BY ts DESC LIMIT ?1",
        )?;
        let iter = stmt.query_map(rusqlite::params![fetch], |r| {
            let kind_raw: String = r.get(0)?;
            let at: String = r.get(1)?;
            Ok((kind_raw, at))
        })?;
        for item in iter {
            let (kind_raw, at) = item?;
            let kind = FailureKind::parse(&kind_raw).unwrap_or(FailureKind::Internal);
            rows.push((
                at.clone(),
                FailureRecentDto {
                    source: "turn".into(),
                    kind: kind.as_str().into(),
                    hint: kind.hint().into(),
                    at,
                },
            ));
        }
    }

    {
        let mut stmt = conn.prepare(
            "SELECT error, COALESCE(finished_at, started_at) AS at
             FROM consolidate_runs
             WHERE status IN ('error', 'failed')
               AND error IS NOT NULL AND TRIM(error) != ''
             ORDER BY at DESC LIMIT ?1",
        )?;
        let iter = stmt.query_map(rusqlite::params![fetch], |r| {
            let detail: String = r.get(0)?;
            let at: String = r.get(1)?;
            Ok((detail, at))
        })?;
        for item in iter {
            let (detail, at) = item?;
            let f = Failure::from_tool(&detail);
            rows.push((
                at.clone(),
                FailureRecentDto {
                    source: "consolidate".into(),
                    kind: f.kind.as_str().into(),
                    hint: f.hint.into(),
                    at,
                },
            ));
        }
    }

    rows.sort_by(|a, b| b.0.cmp(&a.0));
    Ok(rows.into_iter().take(cap).map(|(_, dto)| dto).collect())
}

#[tauri::command]
pub fn failures_recent(
    store: tauri::State<'_, MemoryStore>,
    limit: Option<u32>,
) -> Result<Vec<FailureRecentDto>, String> {
    let n = limit.unwrap_or(10);
    store
        .with_read(|conn| list_recent_failures(conn, n))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn loops_status(registry: tauri::State<'_, LoopRegistry>) -> Vec<LoopStatusDto> {
    registry.snapshot()
}

#[tauri::command]
pub fn loop_autorestart_get(store: tauri::State<'_, MemoryStore>) -> Result<bool, String> {
    store
        .with_read(|conn| {
            Ok(matches!(
                crate::memory::db::get_setting(conn, SETTING_AUTORESTART)?.as_deref(),
                Some("on")
            ))
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn loop_autorestart_set(
    store: tauri::State<'_, MemoryStore>,
    enabled: bool,
) -> Result<bool, String> {
    let conn = store.write_guard().map_err(|e| e.to_string())?;
    let val = if enabled { "on" } else { "off" };
    crate::memory::db::set_setting(&conn, SETTING_AUTORESTART, val).map_err(|e| e.to_string())?;
    Ok(enabled)
}
