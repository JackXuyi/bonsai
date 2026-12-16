use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Local, NaiveDate, Utc};
use rusqlite::Connection;
use serde::Serialize;

use crate::memory::db;

use super::types::{
    CalendarSource, EventItem, POLL_SECS, SETTING_ENABLED, SETTING_MUTED_DATE, SETTING_REMIND,
    SETTING_WRITE,
};

// ---------------------------------------------------------------- managed state

pub struct CalendarState {
    pub source: Arc<dyn CalendarSource>,
}

impl CalendarState {
    pub fn source(&self) -> &dyn CalendarSource {
        self.source.as_ref()
    }
}

// ---------------------------------------------------------------- config

fn setting_bool(conn: &Connection, key: &str, default: bool) -> bool {
    match db::get_setting(conn, key) {
        Ok(Some(v)) => v == "1" || v == "true",
        Ok(None) => default,
        Err(_) => default,
    }
}

pub fn is_enabled(conn: &Connection) -> bool {
    setting_bool(conn, SETTING_ENABLED, false)
}

/// Reminders default ON once the calendar itself is enabled — a user who
/// switched the calendar on wants the one thing it is for.
pub fn is_remind_on(conn: &Connection) -> bool {
    setting_bool(conn, SETTING_REMIND, true)
}

/// `calendar_create` 开关；默认关。须同时 `is_enabled`。
pub fn is_write_enabled(conn: &Connection) -> bool {
    is_enabled(conn) && setting_bool(conn, SETTING_WRITE, false)
}

pub fn muted_today(conn: &Connection, today: NaiveDate) -> bool {
    matches!(
        db::get_setting(conn, SETTING_MUTED_DATE),
        Ok(Some(v)) if v == today.to_string()
    )
}

/// Count audit rows in `[start_iso, end_iso)` — parsed, not string-compared:
/// RFC3339 strings with different offsets do not sort lexicographically.
pub(crate) fn count_audit(
    conn: &Connection,
    tool: &str,
    action: Option<&str>,
    start_iso: &str,
    end_iso: &str,
) -> i64 {
    let start = match DateTime::parse_from_rfc3339(start_iso) {
        Ok(t) => t.with_timezone(&Utc),
        Err(_) => return 0,
    };
    let end = match DateTime::parse_from_rfc3339(end_iso) {
        Ok(t) => t.with_timezone(&Utc),
        Err(_) => return 0,
    };
    db::tool_calls_recent(conn, 500)
        .map(|rows| {
            rows.into_iter()
                .filter(|(ts, t, a, outcome, _)| {
                    if t != tool || outcome != "ok" {
                        return false;
                    }
                    if let Some(want) = action {
                        if a != want {
                            return false;
                        }
                    }
                    match DateTime::parse_from_rfc3339(ts) {
                        Ok(when) => {
                            let when = when.with_timezone(&Utc);
                            when >= start && when < end
                        }
                        Err(_) => false,
                    }
                })
                .count() as i64
        })
        .unwrap_or(0)
}

pub(crate) fn count_reminders_today(conn: &Connection, start_iso: &str, end_iso: &str) -> usize {
    count_audit(conn, "calendar", Some("remind"), start_iso, end_iso) as usize
}

// ---------------------------------------------------------------- runtime

pub fn spawn(app: tauri::AppHandle) {
    // plan-loop-supervisor D3：calendar 仍计入齐套 8 行。
    // P3-5（docs/zh/plan-jobs/v1）：提醒执行权迁入统一 `scheduler` jobs
    // （`calendar_remind`）；本 loop **只保活心跳**，不再 `tick` / emit，
    // 避免与 jobs 双发。
    crate::failure::spawn_guarded("calendar", move || {
        crate::failure::try_register(&app, "calendar");
        let mut guard = crate::failure::PanicGuard::new("calendar");
        loop {
            std::thread::sleep(Duration::from_secs(POLL_SECS));
            crate::failure::try_heartbeat(&app, "calendar");
            let _ = guard.tick(|| {
                // heartbeat-only
            });
            if guard.stopped() {
                if crate::failure::on_loop_cap(&app, "calendar", "consecutive panic cap") {
                    spawn(app.clone());
                }
                break;
            }
        }
    });
}

// ---------------------------------------------------------------- status

#[derive(Debug, Clone, Serialize)]
pub struct CalendarStatus {
    pub access: &'static str,
    pub can_read: bool,
    pub enabled: bool,
    pub remind: bool,
    /// 允许创建日程（`tools.calendar.write`）。
    pub write: bool,
    pub muted_today: bool,
    pub last_fetch: Option<String>,
    pub cache_count: usize,
    pub today_reads: i64,
    pub today_reminds: i64,
    /// 今日成功 create 次数（审计，无标题）。
    pub today_creates: i64,
    pub next: Option<EventItem>,
    /// True when the platform has no calendar bridge at all.
    pub supported: bool,
}

pub fn status(
    conn: &Connection,
    source: &dyn CalendarSource,
    now: DateTime<Local>,
) -> CalendarStatus {
    let access = source.access();
    let (day_start, day_end) = crate::report::local_day_window(now.date_naive())
        .map(|(a, b)| (a, b))
        .unwrap_or_default();
    let today_reads = [
        "agenda",
        "agenda_today",
        "agenda_tomorrow",
        "next",
        "search",
    ]
    .iter()
    .map(|a| count_audit(conn, "calendar", Some(a), &day_start, &day_end))
    .sum();
    let today_reminds = count_reminders_today(conn, &day_start, &day_end) as i64;
    let today_creates = count_audit(conn, "calendar", Some("create"), &day_start, &day_end);
    let next = db::calendar_next_after(conn, &now.with_timezone(&Utc).to_rfc3339())
        .ok()
        .flatten()
        .map(|r| EventItem::from_row(&r));
    let cache_count = db::calendar_between(
        conn,
        "1970-01-01T00:00:00+00:00",
        "2999-01-01T00:00:00+00:00",
    )
    .map(|r| r.len())
    .unwrap_or(0);
    CalendarStatus {
        access: access.as_str(),
        can_read: access.can_read(),
        enabled: is_enabled(conn),
        remind: is_remind_on(conn),
        write: is_write_enabled(conn),
        muted_today: muted_today(conn, now.date_naive()),
        last_fetch: db::calendar_last_fetch(conn).ok().flatten(),
        cache_count,
        today_reads,
        today_reminds,
        today_creates,
        next,
        supported: cfg!(target_os = "macos"),
    }
}

/// Record a read intent (agenda/next/search) so the tools page can show
/// "it read your calendar 3 times today" without storing any content.
pub fn log_read(conn: &Connection, action: &str, outcome: &str, count: usize, ms: u128) {
    let detail = format!("{count} events, {ms}ms");
    let _ = db::log_tool_call(
        conn,
        "calendar",
        action,
        outcome,
        Some(&detail),
        Some(ms as i64),
    );
}
