use super::*;

#[test]
fn promotion_is_idempotent() {
    let conn = mem();
    let e = add_event(&conn, "chat", "rain").unwrap();
    assert!(promote_fact(&conn, "like", "user loves rainy days", 0.9, &[e]).unwrap());
    assert!(!promote_fact(&conn, "like", "user loves rainy days", 0.9, &[e]).unwrap());
}

#[test]
fn preference_api_rejects_boundary_category() {
    let conn = mem();
    let e = add_event(&conn, "chat", "no popup").unwrap();
    let err = add_preference(&conn, "boundary", "不准弹窗", 0.9).unwrap_err();
    assert!(
        err.to_string().contains("forbidden"),
        "add_preference 应拒 boundary：{err}"
    );
    let err = promote_fact(&conn, "boundary", "不准弹窗", 0.9, &[e]).unwrap_err();
    assert!(
        err.to_string().contains("forbidden"),
        "promote_fact 应拒 boundary：{err}"
    );
    let n: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM preferences WHERE category = 'boundary'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(n, 0);
}

#[test]
fn growth_anchor_backfills_from_earliest_event_and_never_moves() {
    let conn = mem();
    let _clock = clock::pinned("2026-11-01T00:00:00Z");
    add_event(&conn, "chat", "oldest").unwrap();
    let _clock2 = clock::pinned("2026-11-18T00:00:00Z");
    add_event(&conn, "chat", "newer").unwrap();

    let s = ensure_growth(&conn).unwrap();
    assert_eq!(s.born_at, "2026-11-01T00:00:00Z", "anchor = earliest event");
    assert_eq!(s.stage, 0);

    // The anchor is written once; later calls never move it.
    let s2 = ensure_growth(&conn).unwrap();
    assert_eq!(s2.born_at, s.born_at);
}

#[test]
fn growth_stage_monotonic_and_announcement_idempotent() {
    let conn = mem();
    ensure_growth(&conn).unwrap();
    set_growth_stage(&conn, 2).unwrap();
    // A smaller stage must not rewind the state (invariant 1).
    set_growth_stage(&conn, 0).unwrap();
    assert_eq!(growth_state(&conn).unwrap().unwrap().stage, 2);

    let id = add_growth_log(&conn, 2, "成形了。").unwrap();
    assert_eq!(pending_growth_logs(&conn).unwrap().len(), 1);
    assert!(mark_growth_notified(&conn, id).unwrap());
    // Second window open: the row is already announced → no-op.
    assert!(!mark_growth_notified(&conn, id).unwrap());
    assert!(pending_growth_logs(&conn).unwrap().is_empty());
}

#[test]
fn dormancy_flips_are_guards_against_double_write() {
    let conn = mem();
    ensure_growth(&conn).unwrap();
    assert_eq!(set_dormant(&conn, Some("2026-11-19T00:00:00Z")).unwrap(), 1);
    // Already dormant: the second sleep write is a no-op.
    assert_eq!(set_dormant(&conn, Some("2026-11-20T00:00:00Z")).unwrap(), 0);
    let s = growth_state(&conn).unwrap().unwrap();
    assert_eq!(s.dormant_since.as_deref(), Some("2026-11-19T00:00:00Z"));
    assert_eq!(set_dormant(&conn, None).unwrap(), 1);
    // Awake: a second wake is a no-op.
    assert_eq!(set_dormant(&conn, None).unwrap(), 0);
}

#[test]
fn forget_all_cascades_growth_tables() {
    let conn = mem();
    ensure_growth(&conn).unwrap();
    set_growth_stage(&conn, 1).unwrap();
    add_growth_log(&conn, 1, "抽枝了。").unwrap();
    forget_all(&conn).unwrap();
    assert!(growth_state(&conn).unwrap().is_none());
    // A later ensure re-anchors from scratch (events are gone too).
    let s = ensure_growth(&conn).unwrap();
    assert_eq!(s.stage, 0);
}

#[test]
fn relationship_stage_is_monotonic_and_cold_flips_once() {
    let conn = mem();
    assert!(relationship_state(&conn).unwrap().is_none());
    let s = ensure_relationship(&conn).unwrap();
    assert_eq!(s.stage, 0);
    // Second ensure is a no-op (single row, no duplicate insert).
    ensure_relationship(&conn).unwrap();

    set_relationship_stage(&conn, 1).unwrap();
    let s = relationship_state(&conn).unwrap().unwrap();
    assert_eq!(s.stage, 1);
    assert!(s.stage_since.is_some(), "promotion stamps stage_since");

    // Going backwards is a silent no-op — invariant 1 (never rewinds).
    set_relationship_stage(&conn, 0).unwrap();
    assert_eq!(relationship_state(&conn).unwrap().unwrap().stage, 1);
    set_relationship_stage(&conn, 2).unwrap();
    assert_eq!(relationship_state(&conn).unwrap().unwrap().stage, 2);

    // Cold stamps once, thaws once (double writes are no-ops).
    assert_eq!(
        set_relationship_cold(&conn, Some("2026-11-19T00:00:00Z")).unwrap(),
        1
    );
    assert_eq!(
        set_relationship_cold(&conn, Some("2026-11-20T00:00:00Z")).unwrap(),
        0
    );
    assert_eq!(set_relationship_cold(&conn, None).unwrap(), 1);
    assert_eq!(set_relationship_cold(&conn, None).unwrap(), 0);
    assert_eq!(
        relationship_state(&conn).unwrap().unwrap().stage,
        2,
        "cold never rewinds stage"
    );
}

#[test]
fn progress_upsert_is_recompute_not_accumulate() {
    let conn = mem();
    let ev = DayEvidence {
        present: 1,
        hits: 1,
        misses: 0,
        disagreements: 1,
        shut_ups: 0,
        score: 3,
    };
    upsert_progress(&conn, "2026-11-19", &ev).unwrap();
    // Same source data recomputed → the row is replaced, not summed.
    upsert_progress(&conn, "2026-11-19", &ev).unwrap();
    let got = progress_on_day(&conn, "2026-11-19").unwrap().unwrap();
    assert_eq!(got, ev, "double recompute must not double the score");

    // A changed source (one more miss) overwrites the day honestly.
    let ev2 = DayEvidence {
        misses: 1,
        score: 2,
        ..ev.clone()
    };
    upsert_progress(&conn, "2026-11-19", &ev2).unwrap();
    assert_eq!(
        progress_on_day(&conn, "2026-11-19").unwrap().unwrap().score,
        2
    );
}

#[test]
fn progress_sum_before_excludes_today() {
    let conn = mem();
    for (d, score) in [("2026-11-17", 2), ("2026-11-18", 1), ("2026-11-19", 3)] {
        upsert_progress(
            &conn,
            d,
            &DayEvidence {
                score,
                ..Default::default()
            },
        )
        .unwrap();
    }
    // Today (11-19) never counts toward promotion — no mid-day jump.
    assert_eq!(progress_sum_before(&conn, "2026-11-19").unwrap(), 3);
    assert_eq!(progress_sum_before(&conn, "2026-11-20").unwrap(), 6);
    assert_eq!(progress_sum_before(&conn, "2026-11-17").unwrap(), 0);
}

#[test]
fn relationship_reset_keeps_memory_and_growth() {
    let conn = mem();
    ensure_growth(&conn).unwrap();
    set_growth_stage(&conn, 2).unwrap();
    add_event(&conn, "dialogue", "hi").unwrap();
    ensure_relationship(&conn).unwrap();
    set_relationship_stage(&conn, 2).unwrap();
    add_relationship_log(&conn, 2, "会顶嘴了。").unwrap();
    upsert_progress(
        &conn,
        "2026-11-19",
        &DayEvidence {
            score: 2,
            ..Default::default()
        },
    )
    .unwrap();

    forget_relationship(&conn).unwrap();
    assert!(relationship_state(&conn).unwrap().is_none());
    assert!(pending_relationship_logs(&conn).unwrap().is_empty());
    assert!(progress_on_day(&conn, "2026-11-19").unwrap().is_none());
    // Memory and the plant are untouched — "start over socially" only.
    assert_eq!(growth_state(&conn).unwrap().unwrap().stage, 2);
    let n: i64 = conn
        .query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 1);

    // forget_all still cascades the relationship tables.
    ensure_relationship(&conn).unwrap();
    add_relationship_log(&conn, 1, "熟络了。").unwrap();
    // P4-4：能力线一并清掉。
    ensure_ability(&conn).unwrap();
    add_ability_log(&conn, 1, "能办事了。").unwrap();
    forget_all(&conn).unwrap();
    assert!(relationship_state(&conn).unwrap().is_none());
    assert!(pending_relationship_logs(&conn).unwrap().is_empty());
    assert!(ability_state(&conn).unwrap().is_none());
    assert!(pending_ability_logs(&conn).unwrap().is_empty());
}

#[test]
fn settings_upsert_remove_and_onboarding_cascade() {
    let conn = mem();
    // Missing key reads as None — that's the "old user" signal.
    assert!(get_setting(&conn, "onboarding_done").unwrap().is_none());
    set_setting(&conn, "onboarding_done", "1").unwrap();
    // Upsert overwrites, never duplicates.
    set_setting(&conn, "onboarding_done", "0").unwrap();
    assert_eq!(
        get_setting(&conn, "onboarding_done").unwrap().as_deref(),
        Some("0")
    );
    assert_eq!(remove_setting(&conn, "onboarding_done").unwrap(), 1);
    assert!(get_setting(&conn, "onboarding_done").unwrap().is_none());

    // Skipped answers are recorded too (skipped=1 is a signal).
    record_onboarding_answer(&conn, "q1", "我妈", false).unwrap();
    record_onboarding_answer(&conn, "q4", "", true).unwrap();
    let answers = onboarding_answers(&conn).unwrap();
    assert_eq!(answers.len(), 2);
    assert_eq!(answers[0], ("q1".into(), "我妈".into(), false));
    assert_eq!(answers[1], ("q4".into(), "".into(), true));

    // Nuclear forget clears the onboarding state: the honest reading of
    // "forget everything" includes "re-introduce yourself".
    set_setting(&conn, "age_group", "adult").unwrap();
    forget_all(&conn).unwrap();
    assert!(get_setting(&conn, "age_group").unwrap().is_none());
    assert!(onboarding_answers(&conn).unwrap().is_empty());
}

#[test]
fn pinned_clock_is_used_for_writes() {
    let _guard = clock::pinned("2026-11-18T00:00:00Z");
    let conn = mem();
    add_event(&conn, "chat", "x").unwrap();
    let rows = all_events(&conn);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].ts, "2026-11-18T00:00:00Z");
}

fn cal_row(external_id: &str, start: &str, title: &str) -> CalendarRow {
    CalendarRow {
        external_id: external_id.into(),
        start_at: start.into(),
        end_at: start.into(),
        title: title.into(),
        calendar_name: Some("工作".into()),
        all_day: false,
        attendee_count: 3,
        declined: false,
        canceled: false,
        availability: Some("busy".into()),
        reminded_at: None,
        fetched_at: String::new(),
    }
}

#[test]
fn calendar_replace_preserves_reminded_at_and_sweeps_cancelled() {
    let mut conn = mem();
    let t0 = "2026-11-19T06:00:00+00:00";
    calendar_replace(
        &mut conn,
        &[cal_row("a", t0, "评审"), cal_row("b", t0, "一对一")],
        "2026-11-19T05:00:00+00:00",
    )
    .unwrap();
    assert_eq!(
        calendar_between(
            &conn,
            "2026-11-19T00:00:00+00:00",
            "2026-11-20T00:00:00+00:00"
        )
        .unwrap()
        .len(),
        2
    );

    // Reminder fired, then a refresh arrives: the flag must survive,
    // otherwise the same meeting is announced again 5 minutes later.
    assert!(mark_calendar_reminded(&conn, "a", t0).unwrap());
    assert!(!mark_calendar_reminded(&conn, "a", t0).unwrap()); // idempotent
                                                               // "b" was cancelled upstream: absent from the next fetch.
    calendar_replace(
        &mut conn,
        &[cal_row("a", t0, "评审")],
        "2026-11-19T05:05:00+00:00",
    )
    .unwrap();
    let rows = calendar_between(
        &conn,
        "2026-11-19T00:00:00+00:00",
        "2026-11-20T00:00:00+00:00",
    )
    .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].external_id, "a");
    assert!(rows[0].reminded_at.is_some());
    assert_eq!(
        calendar_last_fetch(&conn).unwrap().as_deref(),
        Some("2026-11-19T05:05:00+00:00")
    );
}

#[test]
fn calendar_next_after_picks_the_earliest_upcoming() {
    let mut conn = mem();
    calendar_replace(
        &mut conn,
        &[
            cal_row("late", "2026-11-19T09:00:00+00:00", "下午"),
            cal_row("early", "2026-11-19T06:00:00+00:00", "上午"),
        ],
        "2026-11-19T05:00:00+00:00",
    )
    .unwrap();
    let next = calendar_next_after(&conn, "2026-11-19T05:00:00+00:00")
        .unwrap()
        .unwrap();
    assert_eq!(next.external_id, "early");
    assert!(calendar_next_after(&conn, "2026-11-19T10:00:00+00:00")
        .unwrap()
        .is_none());
}

#[test]
fn tool_audit_counts_and_cascades_on_forget() {
    let conn = mem();
    log_tool_call(
        &conn,
        "calendar",
        "agenda",
        "ok",
        Some("2 events, 40ms"),
        Some(40),
    )
    .unwrap();
    log_tool_call(&conn, "calendar", "next", "denied", None, None).unwrap();
    let (ok, total) = tool_calls_summary(
        &conn,
        "calendar",
        "1970-01-01T00:00:00Z",
        "2999-01-01T00:00:00Z",
    )
    .unwrap();
    assert_eq!((ok, total), (1, 2));
    assert_eq!(tool_calls_recent(&conn, 5).unwrap().len(), 2);
    forget_all(&conn).unwrap();
    assert!(tool_calls_recent(&conn, 5).unwrap().is_empty());
    assert!(calendar_last_fetch(&conn).unwrap().is_none());
}
