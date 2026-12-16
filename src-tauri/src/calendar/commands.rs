use std::time::{Duration, Instant};

use chrono::{DateTime, Duration as ChronoDuration, Local, NaiveDate};
use rusqlite::Connection;

use crate::memory::{db, MemoryStore};

use super::cache::agenda_for_day;
use super::runtime::{log_read, status, CalendarState, CalendarStatus};
use super::types::{
    CalendarAccess, CalendarError, EventItem, REQUEST_TIMEOUT_SECS, SETTING_ENABLED,
    SETTING_MUTED_DATE, SETTING_REMIND, SETTING_WRITE,
};

// ---------------------------------------------------------------- commands

#[tauri::command]
pub fn calendar_status(
    store: tauri::State<'_, MemoryStore>,
    state: tauri::State<'_, CalendarState>,
) -> Result<CalendarStatus, String> {
    store
        .inner()
        .with_read(|conn| Ok(status(conn, state.inner().source(), Local::now())))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn calendar_request_access(
    store: tauri::State<'_, MemoryStore>,
    state: tauri::State<'_, CalendarState>,
) -> Result<CalendarStatus, String> {
    let started = Instant::now();
    let result = state
        .inner()
        .source()
        .request_access(Duration::from_secs(REQUEST_TIMEOUT_SECS));
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    match result {
        Ok(access) => {
            let _ = db::log_tool_call(
                &conn,
                "calendar",
                "authorize",
                if access.can_read() { "ok" } else { "denied" },
                Some(access.as_str()),
                Some(started.elapsed().as_millis() as i64),
            );
            // Switching permission off upstream must not leave titles cached.
            if !access.can_read() {
                let _ = db::clear_calendar_cache(&conn);
            }
            Ok(status(&conn, state.inner().source(), Local::now()))
        }
        Err(e) => {
            let _ = db::log_tool_call(
                &conn,
                "calendar",
                "authorize",
                "error",
                Some(e.code()),
                Some(started.elapsed().as_millis() as i64),
            );
            Err(e.code().to_string())
        }
    }
}

/// Turn the calendar on/off and the reminder switch. Turning it off clears
/// the cache immediately (nothing of the calendar survives the switch).
#[tauri::command]
pub fn calendar_set_config(
    store: tauri::State<'_, MemoryStore>,
    state: tauri::State<'_, CalendarState>,
    enabled: Option<bool>,
    remind: Option<bool>,
    write: Option<bool>,
) -> Result<CalendarStatus, String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    if let Some(v) = enabled {
        db::set_setting(&conn, SETTING_ENABLED, if v { "1" } else { "0" })
            .map_err(|e| e.to_string())?;
        if !v {
            let _ = db::clear_calendar_cache(&conn);
            // 总开关关时同步关掉写，避免下次打开静默可写。
            let _ = db::set_setting(&conn, SETTING_WRITE, "0");
        }
    }
    if let Some(v) = remind {
        db::set_setting(&conn, SETTING_REMIND, if v { "1" } else { "0" })
            .map_err(|e| e.to_string())?;
    }
    if let Some(v) = write {
        // 写开关仅在日历已启用时生效；未启用则强制 0。
        let on = v && super::runtime::is_enabled(&conn);
        db::set_setting(&conn, SETTING_WRITE, if on { "1" } else { "0" })
            .map_err(|e| e.to_string())?;
    }
    Ok(status(&conn, state.inner().source(), Local::now()))
}

#[tauri::command]
pub fn calendar_clear_cache(
    store: tauri::State<'_, MemoryStore>,
    state: tauri::State<'_, CalendarState>,
) -> Result<CalendarStatus, String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    db::clear_calendar_cache(&conn).map_err(|e| e.to_string())?;
    Ok(status(&conn, state.inner().source(), Local::now()))
}

/// "Don't remind me again today" — the control the user gets on every bubble.
#[tauri::command]
pub fn calendar_mute_today(
    store: tauri::State<'_, MemoryStore>,
    state: tauri::State<'_, CalendarState>,
) -> Result<CalendarStatus, String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    db::set_setting(
        &conn,
        SETTING_MUTED_DATE,
        &Local::now().date_naive().to_string(),
    )
    .map_err(|e| e.to_string())?;
    Ok(status(&conn, state.inner().source(), Local::now()))
}

/// Deep link into the calendar privacy pane. macOS has no programmatic grant
/// path — after a denial the user MUST flip the switch themselves (report
/// §3.3 #1), and sending them to the wrong pane is a support ticket.
#[tauri::command]
pub fn calendar_open_settings() -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Calendars")
            .status()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        Err("calendar settings are macOS only".into())
    }
}

/// Structured agenda for the conversation layer. Errors carry stable codes —
/// `"calendar_denied"` is a sentence, `Ok(vec![])` would be a lie.
pub fn agenda_for_intent(
    conn: &Connection,
    access: CalendarAccess,
    action: &str,
    query: Option<&str>,
    now: DateTime<Local>,
) -> Result<Vec<EventItem>, CalendarError> {
    let started = Instant::now();
    if !access.can_read() {
        log_read(conn, action, "denied", 0, started.elapsed().as_millis());
        return Err(CalendarError::Access(access));
    }
    let days: Vec<NaiveDate> = match action {
        "agenda_tomorrow" => vec![now.date_naive() + ChronoDuration::days(1)],
        "agenda_today" | "next" => vec![now.date_naive()],
        _ => vec![now.date_naive(), now.date_naive() + ChronoDuration::days(1)],
    };
    let mut items = Vec::new();
    for day in days {
        match agenda_for_day(conn, day) {
            Ok(list) => items.extend(list),
            Err(e) => {
                log_read(conn, action, e.code(), 0, started.elapsed().as_millis());
                return Err(e);
            }
        }
    }
    if let Some(q) = query {
        let q = q.to_lowercase();
        items.retain(|e| e.title.to_lowercase().contains(&q));
    }
    log_read(
        conn,
        action,
        "ok",
        items.len(),
        started.elapsed().as_millis(),
    );
    Ok(items)
}
