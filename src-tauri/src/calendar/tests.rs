use chrono::{DateTime, Duration as ChronoDuration, Local, TimeZone, Utc};
use rusqlite::Connection;

use crate::memory::db;

use super::*;

fn mem() -> Connection {
    Connection::open_in_memory().unwrap_or_else(|e| panic!("{e}"))
}

fn item(id: &str, start_iso: &str, attendees: i64, all_day: bool) -> EventItem {
    EventItem {
        external_id: id.into(),
        start_at: start_iso.into(),
        end_at: start_iso.into(),
        title: format!("会 {id}"),
        calendar_name: None,
        all_day,
        attendee_count: attendees,
        declined: false,
        canceled: false,
        availability: Some("busy".into()),
        reminded: false,
    }
}

fn row(id: &str, start_iso: &str, attendees: i64) -> db::CalendarRow {
    db::CalendarRow {
        external_id: id.into(),
        start_at: start_iso.into(),
        end_at: start_iso.into(),
        title: format!("会 {id}"),
        calendar_name: None,
        all_day: false,
        attendee_count: attendees,
        declined: false,
        canceled: false,
        availability: Some("busy".into()),
        reminded_at: None,
        fetched_at: String::new(),
    }
}

fn at(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Local> {
    Local.with_ymd_and_hms(y, m, d, h, min, 0).single().unwrap()
}

fn ctx(today: usize, last: Option<DateTime<Local>>, muted: bool) -> ReminderContext {
    ReminderContext {
        today_count: today,
        last_remind_at: last,
        muted_today: muted,
    }
}

#[test]
fn denied_is_an_error_not_an_empty_list() {
    let source = MockCalendar::new(CalendarAccess::Denied);
    let mut conn = mem();
    db::init_schema_for_test(&conn).unwrap();
    let err = refresh(&mut conn, &source, at(2026, 11, 19, 9, 0)).unwrap_err();
    assert_eq!(err.code(), "calendar_denied");
    // And the write-only trap: "granted" but unreadable.
    let wo = MockCalendar::new(CalendarAccess::WriteOnly);
    assert_eq!(wo.access(), CalendarAccess::WriteOnly);
    assert!(!wo.access().can_read());
}

#[test]
fn write_only_never_reads_even_though_it_was_granted() {
    let src = MockCalendar::new(CalendarAccess::WriteOnly);
    let err = src.events_between(Utc::now(), Utc::now()).unwrap_err();
    assert_eq!(err.code(), "calendar_write_only");
}

#[test]
fn in_meeting_needs_a_second_human() {
    let mut conn = mem();
    db::init_schema_for_test(&conn).unwrap();
    let now = at(2026, 11, 19, 14, 5);
    let start = (now - ChronoDuration::minutes(5))
        .with_timezone(&Utc)
        .to_rfc3339();
    let end = (now + ChronoDuration::minutes(25))
        .with_timezone(&Utc)
        .to_rfc3339();
    let mut r = row("solo", &start, 1);
    r.start_at = start.clone();
    r.end_at = end.clone();
    db::calendar_replace(&mut conn, &[r], "2026-11-19T06:00:00+00:00").unwrap();
    // A solo "focus block" must not silence the companion.
    assert!(!in_meeting_now(&conn, now));

    let mut r2 = row("team", &start, 4);
    r2.start_at = start;
    r2.end_at = end;
    db::calendar_replace(&mut conn, &[r2], "2026-11-19T06:01:00+00:00").unwrap();
    assert!(in_meeting_now(&conn, now));
}

#[test]
fn reminder_window_is_ten_plus_minus_two() {
    let now = at(2026, 11, 19, 9, 0);
    // 16 min out → too early (break, no reminder).
    let rows = vec![row(
        "far",
        &(now + ChronoDuration::minutes(16))
            .with_timezone(&Utc)
            .to_rfc3339(),
        3,
    )];
    assert!(pick_reminder(now, &rows, &ctx(0, None, false)).is_none());

    // 11 min out → inside the window.
    let rows = vec![row(
        "near",
        &(now + ChronoDuration::minutes(11))
            .with_timezone(&Utc)
            .to_rfc3339(),
        3,
    )];
    let r = pick_reminder(now, &rows, &ctx(0, None, false)).unwrap();
    assert_eq!(r.minutes_left, 11);

    // 9 min out → still inside (±2 tolerance).
    let rows = vec![row(
        "near",
        &(now + ChronoDuration::minutes(9))
            .with_timezone(&Utc)
            .to_rfc3339(),
        3,
    )];
    assert!(pick_reminder(now, &rows, &ctx(0, None, false)).is_some());

    // Already started 3 min ago → never announce a meeting in progress.
    let rows = vec![row(
        "started",
        &(now - ChronoDuration::minutes(3))
            .with_timezone(&Utc)
            .to_rfc3339(),
        3,
    )];
    assert!(pick_reminder(now, &rows, &ctx(0, None, false)).is_none());
}

#[test]
fn reminder_respects_quota_gap_quiet_hours_and_mute() {
    let now = at(2026, 11, 19, 9, 0);
    let soon = (now + ChronoDuration::minutes(10))
        .with_timezone(&Utc)
        .to_rfc3339();
    let rows = vec![row("a", &soon, 3)];

    assert!(
        pick_reminder(now, &rows, &ctx(3, None, false)).is_none(),
        "daily cap"
    );
    assert!(
        pick_reminder(now, &rows, &ctx(0, None, true)).is_none(),
        "muted"
    );
    assert!(
        pick_reminder(
            now,
            &rows,
            &ctx(0, Some(now - ChronoDuration::minutes(4)), false)
        )
        .is_none(),
        "min gap"
    );
    assert!(
        pick_reminder(
            now,
            &rows,
            &ctx(0, Some(now - ChronoDuration::minutes(11)), false)
        )
        .is_some(),
        "gap cleared"
    );

    // Quiet hours: 23:00 and 07:00 say nothing.
    let late = at(2026, 11, 19, 23, 0);
    let rows_late = vec![row(
        "b",
        &(late + ChronoDuration::minutes(10))
            .with_timezone(&Utc)
            .to_rfc3339(),
        3,
    )];
    assert!(pick_reminder(late, &rows_late, &ctx(0, None, false)).is_none());
    let early = at(2026, 11, 19, 7, 0);
    let rows_early = vec![row(
        "c",
        &(early + ChronoDuration::minutes(10))
            .with_timezone(&Utc)
            .to_rfc3339(),
        3,
    )];
    assert!(pick_reminder(early, &rows_early, &ctx(0, None, false)).is_none());
}

#[test]
fn all_day_declined_canceled_and_free_blocks_stay_silent() {
    let now = at(2026, 11, 19, 9, 0);
    let soon = (now + ChronoDuration::minutes(10))
        .with_timezone(&Utc)
        .to_rfc3339();

    let mut all_day = row("x", &soon, 3);
    all_day.all_day = true;
    assert!(pick_reminder(now, &[all_day], &ctx(0, None, false)).is_none());

    let mut declined = row("x", &soon, 3);
    declined.declined = true;
    assert!(pick_reminder(now, &[declined], &ctx(0, None, false)).is_none());

    let mut canceled = row("x", &soon, 3);
    canceled.canceled = true;
    assert!(pick_reminder(now, &[canceled], &ctx(0, None, false)).is_none());

    let mut free_solo = row("x", &soon, 0);
    free_solo.availability = Some("free".into());
    assert!(pick_reminder(now, &[free_solo], &ctx(0, None, false)).is_none());
}

#[test]
fn tick_reminds_once_and_marks_the_row() {
    let mut conn = mem();
    db::init_schema_for_test(&conn).unwrap();
    let now = at(2026, 11, 19, 9, 0);
    let source = MockCalendar::with_items(
        CalendarAccess::Full,
        vec![item(
            "m1",
            &(now + ChronoDuration::minutes(10))
                .with_timezone(&Utc)
                .to_rfc3339(),
            3,
            false,
        )],
    );
    db::set_setting(&conn, SETTING_ENABLED, "1").unwrap();
    db::set_setting(&conn, SETTING_REMIND, "1").unwrap();

    let first = tick(&mut conn, &source, now).unwrap();
    assert!(first.is_some());
    // Second tick in the same minute: the row is marked, nothing fires.
    let second = tick(&mut conn, &source, now).unwrap();
    assert!(second.is_none());
}

#[test]
fn tick_stays_silent_when_switched_off() {
    let mut conn = mem();
    db::init_schema_for_test(&conn).unwrap();
    let now = at(2026, 11, 19, 9, 0);
    let source = MockCalendar::with_items(
        CalendarAccess::Full,
        vec![item(
            "m1",
            &(now + ChronoDuration::minutes(10))
                .with_timezone(&Utc)
                .to_rfc3339(),
            3,
            false,
        )],
    );
    assert!(tick(&mut conn, &source, now).unwrap().is_none());
}

#[test]
fn horizon_covers_today_and_tomorrow_only() {
    let (start, end) = horizon(at(2026, 11, 19, 15, 30)).unwrap();
    let s = start.with_timezone(&Local);
    let e = end.with_timezone(&Local);
    assert_eq!(s.format("%Y-%m-%d %H:%M").to_string(), "2026-11-19 00:00");
    assert_eq!(e.format("%Y-%m-%d %H:%M").to_string(), "2026-11-21 00:00");
}

// --- S1 calendar_create -------------------------------------------------

#[test]
fn create_requires_full_access() {
    use crate::agent_tools::{ToolCall, ToolProvider};
    use crate::calendar::CalendarToolsProvider;
    use serde_json::json;
    use std::sync::Arc;

    let conn = mem();
    db::init_schema_for_test(&conn).unwrap();
    db::set_setting(&conn, SETTING_ENABLED, "1").unwrap();
    db::set_setting(&conn, SETTING_WRITE, "1").unwrap();

    let denied = Arc::new(MockCalendar::new(CalendarAccess::Denied));
    let p = CalendarToolsProvider::new(CalendarAccess::Denied, denied, true);
    let call = ToolCall {
        name: "calendar_create".into(),
        args: json!({
            "title": "评审",
            "start": "2026-12-17T15:00",
            "end": "2026-12-17T16:00"
        }),
    };
    let err = p.execute_with_conn(&conn, &call).unwrap_err();
    assert!(err.starts_with("calendar_denied"), "{err}");

    let wo = Arc::new(MockCalendar::new(CalendarAccess::WriteOnly));
    let p = CalendarToolsProvider::new(CalendarAccess::WriteOnly, wo.clone(), true);
    let err = p.execute_with_conn(&conn, &call).unwrap_err();
    assert!(err.starts_with("calendar_write_only"), "{err}");
    assert!(wo.items.lock().unwrap().is_empty());
}

#[test]
fn create_full_writes_and_hides_when_write_off() {
    use crate::agent_tools::{ToolAccess, ToolCall, ToolProvider};
    use crate::calendar::CalendarToolsProvider;
    use serde_json::json;
    use std::sync::Arc;

    let conn = mem();
    db::init_schema_for_test(&conn).unwrap();
    db::set_setting(&conn, SETTING_ENABLED, "1").unwrap();
    db::set_setting(&conn, SETTING_WRITE, "1").unwrap();

    let src = Arc::new(MockCalendar::new(CalendarAccess::Full));
    let p = CalendarToolsProvider::new(CalendarAccess::Full, src.clone(), true);
    assert!(p
        .descriptors()
        .iter()
        .any(|d| d.name == "calendar_create" && d.access == ToolAccess::Ask));

    let call = ToolCall {
        name: "calendar_create".into(),
        args: json!({
            "title": "产品评审",
            "start": "2026-12-17T15:00",
            "end": "2026-12-17T16:00"
        }),
    };
    let out = p.execute_with_conn(&conn, &call).unwrap();
    assert!(out.summary.contains("产品评审"));
    assert_eq!(src.items.lock().unwrap().len(), 1);
    // 审计 detail 不含 title
    let rows = db::tool_calls_recent(&conn, 10).unwrap();
    let create = rows
        .iter()
        .find(|(_, tool, action, _, _)| tool == "calendar" && action == "create")
        .expect("create audit");
    assert_eq!(create.3, "ok");
    assert!(!create.4.as_deref().unwrap_or("").contains("产品评审"));

    let p_off = CalendarToolsProvider::new(CalendarAccess::Full, src, false);
    assert!(!p_off
        .descriptors()
        .iter()
        .any(|d| d.name == "calendar_create"));
}

#[test]
fn write_enabled_requires_calendar_on() {
    let conn = mem();
    db::init_schema_for_test(&conn).unwrap();
    assert!(!is_write_enabled(&conn));
    db::set_setting(&conn, SETTING_WRITE, "1").unwrap();
    // write=1 但 enabled 默认关 → 仍不可写
    assert!(!is_write_enabled(&conn));
    db::set_setting(&conn, SETTING_ENABLED, "1").unwrap();
    assert!(is_write_enabled(&conn));
}

#[test]
fn calendar_read_tools_fill_display_blocks_from_typed_items() {
    use crate::agent_tools::{ToolCall, ToolProvider};
    use crate::calendar::CalendarToolsProvider;
    use chrono::Datelike;
    use serde_json::json;
    use std::sync::Arc;

    let mut conn = mem();
    db::init_schema_for_test(&conn).unwrap();
    db::set_setting(&conn, SETTING_ENABLED, "1").unwrap();
    let today = Local::now().date_naive();
    let noon = at(today.year(), today.month(), today.day(), 12, 0);
    let _clock = crate::memory::clock::pinned(&noon.to_rfc3339());

    let mut past = row("alpha", &at(today.year(), today.month(), today.day(), 10, 0).to_rfc3339(), 1);
    past.end_at = at(today.year(), today.month(), today.day(), 11, 0).to_rfc3339();
    let mut next = row("beta", &at(today.year(), today.month(), today.day(), 13, 0).to_rfc3339(), 2);
    next.end_at = at(today.year(), today.month(), today.day(), 14, 0).to_rfc3339();
    db::calendar_replace(&mut conn, &[past, next], "2026-12-01T00:00:00Z").unwrap();

    let p = CalendarToolsProvider::new(
        CalendarAccess::Full,
        Arc::new(MockCalendar::new(CalendarAccess::Full)),
        false,
    );
    let call = |name: &str, args: serde_json::Value| ToolCall {
        name: name.into(),
        args,
    };
    let out = p
        .execute_with_conn(&conn, &call("calendar_agenda", json!({"day": "today"})))
        .unwrap();
    assert_eq!(out.display.len(), 1);
    let value = serde_json::to_value(&out.display[0]).unwrap();
    assert_eq!(value["kind"], "calendar_agenda");
    assert_eq!(value["day"], "today");
    assert_eq!(value["items"].as_array().unwrap().len(), 2);
    let item = value["items"][0].as_object().unwrap();
    assert!(!item.contains_key("external_id"));
    assert!(!item.contains_key("attendee_count"));

    let out = p
        .execute_with_conn(&conn, &call("calendar_next", json!({})))
        .unwrap();
    let value = serde_json::to_value(&out.display[0]).unwrap();
    assert_eq!(value["kind"], "calendar_next");
    assert_eq!(value["item"]["title"], "会 beta");

    let out = p
        .execute_with_conn(&conn, &call("calendar_search", json!({"query": "alpha"})))
        .unwrap();
    let value = serde_json::to_value(&out.display[0]).unwrap();
    assert_eq!(value["kind"], "calendar_search");
    assert_eq!(value["query"], "alpha");
    assert_eq!(value["items"].as_array().unwrap().len(), 1);
    assert_eq!(value["items"][0]["title"], "会 alpha");

    // 空结果不投影卡片。
    let out = p
        .execute_with_conn(&conn, &call("calendar_search", json!({"query": "不存在"})))
        .unwrap();
    assert!(out.display.is_empty());
}
