use chrono::{DateTime, Duration as ChronoDuration, Local, NaiveDate, TimeZone, Utc};
use rusqlite::Connection;
use serde::Serialize;

use crate::memory::{clock, db};

use super::runtime::{count_reminders_today, is_enabled, is_remind_on, muted_today};
use super::types::{
    CalendarError, CalendarSource, EventItem, CACHE_TTL_SECS, DAILY_REMIND_LIMIT, LEAD_MINUTES,
    MIN_GAP_MINUTES, QUIET_END_HOUR, QUIET_START_HOUR, WINDOW_SLACK_MINUTES,
};

// ---------------------------------------------------------------- windows

fn local_midnight(day: NaiveDate) -> Option<DateTime<Local>> {
    Local
        .from_local_datetime(&day.and_hms_opt(0, 0, 0)?)
        .single()
}

/// Read window: today 00:00 → day after tomorrow 00:00 (plan §1: never
/// past events, never next week).
pub fn horizon(now: DateTime<Local>) -> Option<(DateTime<Utc>, DateTime<Utc>)> {
    let start = local_midnight(now.date_naive())?;
    let end = local_midnight(now.date_naive() + ChronoDuration::days(2))?;
    Some((start.with_timezone(&Utc), end.with_timezone(&Utc)))
}

// ---------------------------------------------------------------- cache

fn row_from_item(item: &EventItem) -> db::CalendarRow {
    db::CalendarRow {
        external_id: item.external_id.clone(),
        start_at: item.start_at.clone(),
        end_at: item.end_at.clone(),
        title: item.title.clone(),
        calendar_name: item.calendar_name.clone(),
        all_day: item.all_day,
        attendee_count: item.attendee_count,
        declined: item.declined,
        canceled: item.canceled,
        availability: item.availability.clone(),
        reminded_at: None,
        fetched_at: String::new(),
    }
}

/// Is the cache older than the TTL? Missing/играunparsable stamps always
/// mean "stale" — a cache we cannot date is a cache we cannot trust.
pub fn cache_is_stale(conn: &Connection, now: DateTime<Local>) -> bool {
    let last = match db::calendar_last_fetch(conn) {
        Ok(Some(v)) => v,
        _ => return true,
    };
    match DateTime::parse_from_rfc3339(&last) {
        Ok(t) => (now.with_timezone(&Utc) - t.with_timezone(&Utc)).num_seconds() >= CACHE_TTL_SECS,
        Err(_) => true,
    }
}

/// Pull one window into the cache. Errors bubble up — never `unwrap_or_default`.
pub fn refresh(
    conn: &mut Connection,
    source: &dyn CalendarSource,
    now: DateTime<Local>,
) -> Result<usize, CalendarError> {
    let (start, end) =
        horizon(now).ok_or_else(|| CalendarError::Unavailable("bad clock".into()))?;
    let items = source.events_between(start, end)?;
    let rows: Vec<db::CalendarRow> = items.iter().map(row_from_item).collect();
    let stamp = clock::now_iso();
    db::calendar_replace(conn, &rows, &stamp)
        .map_err(|e| CalendarError::Unavailable(e.to_string()))?;
    Ok(rows.len())
}

/// Refresh only when the TTL expired. Returns `Ok(false)` = served from cache.
pub fn refresh_if_stale(
    conn: &mut Connection,
    source: &dyn CalendarSource,
    now: DateTime<Local>,
) -> Result<bool, CalendarError> {
    if !cache_is_stale(conn, now) {
        return Ok(false);
    }
    refresh(conn, source, now)?;
    Ok(true)
}

pub fn agenda(
    conn: &Connection,
    start: DateTime<Local>,
    end: DateTime<Local>,
) -> Result<Vec<EventItem>, CalendarError> {
    let rows = db::calendar_between(
        conn,
        &start.with_timezone(&Utc).to_rfc3339(),
        &end.with_timezone(&Utc).to_rfc3339(),
    )
    .map_err(|e| CalendarError::Unavailable(e.to_string()))?;
    Ok(rows.iter().map(EventItem::from_row).collect())
}

/// Events overlapping `now` for a given day, oldest first.
pub fn agenda_for_day(conn: &Connection, day: NaiveDate) -> Result<Vec<EventItem>, CalendarError> {
    let start = local_midnight(day).ok_or_else(|| CalendarError::Unavailable("bad day".into()))?;
    let end = local_midnight(day + ChronoDuration::days(1))
        .ok_or_else(|| CalendarError::Unavailable("bad day".into()))?;
    agenda(conn, start, end)
}

/// L4 input: is the user in a real meeting right now? Reads the cache only.
/// No permission → `false`: a wrong silence is worse than a wrong word, but
/// a permanent silence is a bug, so the UI must show the missing permission.
pub fn in_meeting_now(conn: &Connection, now: DateTime<Local>) -> bool {
    let iso = now.with_timezone(&Utc).to_rfc3339();
    match db::calendar_between(conn, &iso, &iso) {
        Ok(rows) => rows
            .iter()
            .map(EventItem::from_row)
            .any(|e| !e.all_day && e.is_meeting()),
        Err(_) => false,
    }
}

// ---------------------------------------------------------------- reminders

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Reminder {
    /// Not shown to the user — used to mark the cached row as announced.
    #[serde(skip)]
    pub external_id: String,
    pub title: String,
    pub start_at: String,
    pub minutes_left: i64,
    pub calendar_name: Option<String>,
}

/// Everything the pure reminder picker needs (no clock, no DB inside).
pub struct ReminderContext {
    pub today_count: usize,
    pub last_remind_at: Option<DateTime<Local>>,
    pub muted_today: bool,
}

/// Pick at most one occurrence to announce. Pure: the four gates from
/// plan §3.6 are all decided here, so the CI test can drive every branch.
pub fn pick_reminder(
    now: DateTime<Local>,
    rows: &[db::CalendarRow],
    ctx: &ReminderContext,
) -> Option<Reminder> {
    if ctx.muted_today || ctx.today_count >= DAILY_REMIND_LIMIT {
        return None;
    }
    let hour = chrono::Timelike::hour(&now);
    if hour >= QUIET_START_HOUR || hour < QUIET_END_HOUR {
        return None;
    }
    if let Some(last) = ctx.last_remind_at {
        let gap = now.with_timezone(&Utc) - last.with_timezone(&Utc);
        if gap.num_minutes() < MIN_GAP_MINUTES {
            return None;
        }
    }

    for r in rows {
        if r.all_day || r.declined || r.canceled || r.reminded_at.is_some() {
            continue;
        }
        // A "free" block with nobody else in it is not worth a word.
        if r.availability.as_deref() == Some("free") && r.attendee_count == 0 {
            continue;
        }
        let start = match DateTime::parse_from_rfc3339(&r.start_at) {
            Ok(t) => t.with_timezone(&Local),
            Err(_) => continue,
        };
        let minutes_left = (start.with_timezone(&Utc) - now.with_timezone(&Utc)).num_minutes();
        // Already started (or over): never announce a meeting in progress.
        if minutes_left < LEAD_MINUTES - WINDOW_SLACK_MINUTES {
            continue;
        }
        // Too far out: rows are sorted by start, so everything after is later.
        if minutes_left > LEAD_MINUTES + WINDOW_SLACK_MINUTES {
            break;
        }
        return Some(Reminder {
            external_id: r.external_id.clone(),
            title: r.title.clone(),
            start_at: r.start_at.clone(),
            minutes_left,
            calendar_name: r.calendar_name.clone(),
        });
    }
    None
}

/// CandidateGen 用：只 peek，不 refresh / 不 mark / 不审计。
pub fn peek_reminder(conn: &Connection, now: DateTime<Local>) -> Option<Reminder> {
    if !is_enabled(conn) || !is_remind_on(conn) {
        return None;
    }
    if muted_today(conn, now.date_naive()) {
        return None;
    }
    let (day_start, day_end) = crate::report::local_day_window(now.date_naive())?;
    let today_count = count_reminders_today(conn, &day_start, &day_end);
    let last_remind_at = db::last_tool_call_ts(conn, "calendar", "remind")
        .ok()
        .flatten()
        .and_then(|ts| DateTime::parse_from_rfc3339(&ts).ok())
        .map(|t| t.with_timezone(&Local));
    let rows = db::calendar_between(
        conn,
        &now.with_timezone(&Utc).to_rfc3339(),
        &(now.with_timezone(&Utc) + ChronoDuration::hours(12)).to_rfc3339(),
    )
    .ok()?;
    let ctx = ReminderContext {
        today_count,
        last_remind_at,
        muted_today: false,
    };
    pick_reminder(now, &rows, &ctx)
}

/// One reminder tick, testable without a runtime: refresh-if-stale → pick →
/// mark → audit. Returns the reminder that should be announced, if any.
pub fn tick(
    conn: &mut Connection,
    source: &dyn CalendarSource,
    now: DateTime<Local>,
) -> Result<Option<Reminder>, CalendarError> {
    if !is_enabled(conn) || !is_remind_on(conn) {
        return Ok(None);
    }
    let refreshed = match refresh_if_stale(conn, source, now) {
        Ok(v) => v,
        Err(e) => {
            // A revocation must not leave yesterday's titles lying around.
            if matches!(e, CalendarError::Access(_)) {
                let _ = db::clear_calendar_cache(conn);
            }
            return Err(e);
        }
    };
    if refreshed {
        let _ = db::log_tool_call(conn, "calendar", "refresh", "ok", None, None);
    }

    let Some(reminder) = peek_reminder(conn, now) else {
        return Ok(None);
    };

    if !db::mark_calendar_reminded(conn, &reminder.external_id, &reminder.start_at).unwrap_or(false)
    {
        return Ok(None); // already announced
    }
    let _ = db::log_tool_call(
        conn,
        "calendar",
        "remind",
        "ok",
        Some(&format!("{} min ahead", reminder.minutes_left)),
        None,
    );
    Ok(Some(reminder))
}
