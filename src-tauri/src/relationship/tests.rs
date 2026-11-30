    use super::*;
    use crate::memory::clock;

    fn mem() -> Connection {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join("bonsai-relationship-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("test-{}-{n}.sqlite3", std::process::id()));
        let _ = std::fs::remove_file(&path);
        db::open(&path).unwrap()
    }

    fn local(y: i32, m: u32, d: u32, h: u32) -> DateTime<chrono::Local> {
        chrono::Local
            .with_ymd_and_hms(y, m, d, h, 0, 0)
            .single()
            .unwrap()
    }

    /// Put the plant's birth anchor at `y-m-d` so day_index is predictable.
    fn born_on(conn: &Connection, iso: &str) {
        db::ensure_growth(conn).unwrap();
        conn.execute(
            "UPDATE growth SET born_at = ?1 WHERE id = 1",
            rusqlite::params![iso],
        )
        .unwrap();
    }

    fn predict(conn: &Connection, date: &str, feedback: &str) {
        conn.execute(
            "INSERT INTO predictions (date, guess, basis, ask_after_hour, asked_at, feedback, feedback_at)
             VALUES (?1, 'g', '[]', 10, ?2, ?3, ?2)",
            rusqlite::params![date, format!("{date}T02:00:00+00:00"), feedback],
        )
        .unwrap();
    }

    // ------------------------------------------------ pure functions

    /// Release gate ① (plan §4): promotion needs BOTH conditions — day 9 with
    /// 11 evidence points must NOT promote, day 8 with 99 must NOT promote.
    #[test]
    fn stage_needs_day_and_evidence_together() {
        assert_eq!(derive_stage(0, 0), 0);
        assert_eq!(derive_stage(8, 99), 0, "day 8 is too early no matter what");
        assert_eq!(derive_stage(9, 11), 0, "one point short is short");
        assert_eq!(derive_stage(9, 12), 1);
        assert_eq!(derive_stage(21, 99), 1, "R2 waits for day 22");
        assert_eq!(derive_stage(22, 29), 1);
        assert_eq!(derive_stage(22, 30), 2);
        assert_eq!(derive_stage(365, 999), 2, "stage caps at R2");
    }

    #[test]
    fn scoring_never_punishes_control() {
        // "别烦我" alone: no penalty, no reward (the user exercised control).
        assert_eq!(score_day(true, 0, 0, 0, 3), 1);
        // A real push-back that was not waved off is worth as much as a hit.
        assert_eq!(score_day(true, 0, 0, 1, 0), 2);
        // ...but a push-back on a day the user waved things off is not evidence.
        assert_eq!(score_day(true, 0, 0, 1, 1), 1);
        // A wrong guess costs one point, never compounds.
        assert_eq!(score_day(true, 0, 3, 0, 0), 0);
        // Bare presence still counts — showing up matters.
        assert_eq!(score_day(true, 0, 0, 0, 0), 1);
        assert_eq!(score_day(false, 0, 0, 0, 0), 0);
    }

    #[test]
    fn cold_overrides_stage_in_prompt_mode() {
        assert_eq!(mode_of(0, false), RelationshipMode::Reserved);
        assert_eq!(mode_of(1, false), RelationshipMode::Familiar);
        assert_eq!(mode_of(2, false), RelationshipMode::Direct);
        // Rusty is a temperature, not a demotion.
        assert_eq!(mode_of(2, true), RelationshipMode::Rusty);
        assert_eq!(mode_of(2, true).as_str(), "rusty");
    }

    // ------------------------------------------------ evidence from sources

    #[test]
    fn day_evidence_reads_predictions_and_events() {
        let _c = clock::pinned("2026-11-19T02:00:00+00:00");
        let conn = mem();
        let now = local(2026, 11, 19, 10);
        predict(&conn, "2026-11-19", "hit");
        db::add_event(&conn, "dialogue", "hi").unwrap();
        db::add_event(&conn, "disagreement", "我不同意这个判断").unwrap();
        db::add_event(&conn, "disagreement_hedged", "虽然…但…").unwrap();

        let ev = day_evidence(&conn, now.date_naive(), now).unwrap();
        assert_eq!(ev.hits, 1);
        assert_eq!(ev.misses, 0);
        assert_eq!(ev.disagreements, 1, "hedged does NOT count as a push-back");
        assert_eq!(ev.present, 1);
        assert_eq!(ev.score, 3, "present + hit + push-back-not-waved-off");

        // A day with nothing is worth nothing.
        let ev2 = day_evidence(&conn, now.date_naive() - Duration::days(3), now).unwrap();
        assert_eq!(ev2, db::DayEvidence::default());
    }

    /// Release gate ② (plan §4): promotion pauses above the back-off rate,
    /// and pausing never rewinds the stage.
    #[test]
    fn backoff_pauses_promotion_without_rewinding() {
        let _c = clock::pinned("2026-11-01T02:00:00+00:00");
        let conn = mem();
        born_on(&conn, "2026-11-01T02:00:00+00:00");
        // Plenty of evidence BEFORE today.
        for d in 1..=9 {
            let day = format!("2026-11-{:02}", d);
            db::upsert_progress(
                &conn,
                &day,
                &db::DayEvidence {
                    present: 1,
                    hits: 1,
                    score: 2,
                    ..Default::default()
                },
            )
            .unwrap();
        }
        // ...but 3 of the last 4 asks were waved off → 75% back-off.
        for d in 16..=19 {
            predict(
                &conn,
                &format!("2026-11-{d}"),
                if d == 16 { "hit" } else { "shut_up" },
            );
        }
        let _c2 = clock::pinned("2026-11-19T02:00:00+00:00");
        let now = local(2026, 11, 19, 10);
        let out = tick(&conn, now).unwrap();
        assert!(out.paused, "75% back-off must pause promotion");
        assert_eq!(out.stage, 0, "paused means paused, not promoted");
        assert_eq!(out.unlocked, None);

        // A quiet week later the pause lifts and the (still valid) evidence
        // promotes — the stage was never subtracted in the meantime.
        let _c3 = clock::pinned("2026-11-27T02:00:00+00:00");
        let out2 = tick(&conn, local(2026, 11, 27, 10)).unwrap();
        assert!(!out2.paused);
        assert!(out2.stage >= 1, "evidence survives a pause");
    }

    #[test]
    fn promotion_is_once_per_day_and_idempotent() {
        let _c = clock::pinned("2026-11-01T02:00:00+00:00");
        let conn = mem();
        born_on(&conn, "2026-11-01T02:00:00+00:00");
        for d in 1..=9 {
            db::upsert_progress(
                &conn,
                &format!("2026-11-{:02}", d),
                &db::DayEvidence {
                    present: 1,
                    hits: 1,
                    score: 2,
                    ..Default::default()
                },
            )
            .unwrap();
        }
        let _c2 = clock::pinned("2026-11-10T02:00:00+00:00");
        let out = tick(&conn, local(2026, 11, 10, 10)).unwrap();
        assert_eq!(out.stage, 1, "day 9 + 18 evidence → R1");
        assert!(out.unlocked.is_some());
        assert_eq!(db::pending_relationship_logs(&conn).unwrap().len(), 1);

        // Same day, another tick: no duplicate log, no new promotion.
        let out2 = tick(&conn, local(2026, 11, 10, 15)).unwrap();
        assert_eq!(out2.unlocked, None);
        assert_eq!(db::pending_relationship_logs(&conn).unwrap().len(), 1);
    }

    /// Today's evidence must not promote mid-day (plan §3.3): cum excludes
    /// today, so a single lucky hit at noon changes nothing.
    #[test]
    fn today_never_counts_toward_promotion() {
        let _c = clock::pinned("2026-11-01T02:00:00+00:00");
        let conn = mem();
        born_on(&conn, "2026-11-01T02:00:00+00:00");
        // 11 points before today — one short of R1.
        db::upsert_progress(
            &conn,
            "2026-11-05",
            &db::DayEvidence {
                present: 1,
                hits: 1,
                score: 11,
                ..Default::default()
            },
        )
        .unwrap();
        let _c2 = clock::pinned("2026-11-10T02:00:00+00:00");
        let now = local(2026, 11, 10, 10);
        // Today: three hits (would be +2 if today counted).
        for _ in 0..3 {
            db::add_event(&conn, "dialogue", "hi").unwrap();
        }
        predict(&conn, "2026-11-10", "hit");
        let out = tick(&conn, now).unwrap();
        assert_eq!(out.stage, 0, "11 + today's 2 must not reach 12 today");
        let today = db::progress_on_day(&conn, "2026-11-10").unwrap().unwrap();
        assert!(
            today.score > 0,
            "the day is still recorded — just not counted"
        );
    }

    /// Release gate ③ (plan §4): cold needs a relationship to cool down,
    /// derived events are not activity, and the stage survives.
    #[test]
    fn cold_only_after_promotion_and_derived_events_do_not_count() {
        let _c = clock::pinned("2026-11-01T02:00:00+00:00");
        let conn = mem();
        born_on(&conn, "2026-11-01T02:00:00+00:00");
        db::add_event(&conn, "dialogue", "hi").unwrap();

        // Day 2, stage 0: seven quiet days must NOT make a polite stranger
        // "rusty" — there is no relationship to cool.
        let _c2 = clock::pinned("2026-11-10T02:00:00+00:00");
        let out = tick(&conn, local(2026, 11, 10, 10)).unwrap();
        assert_eq!(out.stage, 0, "no evidence → still 拘谨");
        assert_eq!(out.cold_changed, None);
        assert!(!status_payload(&conn).cold);

        // Promote by hand, then go quiet 8 days.
        db::set_relationship_stage(&conn, 1).unwrap();
        let _c3 = clock::pinned("2026-11-20T02:00:00+00:00");
        // Our own derived writes must not keep it warm.
        db::add_event(&conn, "relationship_stage", "{\"stage\":1}").unwrap();
        db::add_event(&conn, "disagreement", "我不同意").unwrap();
        let out2 = tick(&conn, local(2026, 11, 20, 10)).unwrap();
        assert_eq!(
            out2.cold_changed,
            Some(true),
            "derived events are not activity"
        );
        assert_eq!(out2.stage, 1, "cold never rewinds the stage");

        // One real interaction thaws it on the same tick.
        let _c4 = clock::pinned("2026-11-20T03:00:00+00:00");
        db::add_event(&conn, "dialogue", "我回来了").unwrap();
        let out3 = tick(&conn, local(2026, 11, 20, 11)).unwrap();
        assert_eq!(out3.cold_changed, Some(false));
        assert_eq!(out3.stage, 1);
    }

    #[test]
    fn old_user_backfill_announces_once_with_a_look_back_tone() {
        let _c = clock::pinned("2026-11-01T02:00:00+00:00");
        let conn = mem();
        born_on(&conn, "2026-11-01T02:00:00+00:00");
        // 25 days of strong evidence, backfilled.
        for d in 1..=25 {
            let day = if d <= 19 {
                format!("2026-11-{:02}", d)
            } else {
                format!("2026-11-{d}")
            };
            if d > 19 {
                continue;
            }
            db::upsert_progress(
                &conn,
                &day,
                &db::DayEvidence {
                    present: 1,
                    hits: 1,
                    score: 2,
                    ..Default::default()
                },
            )
            .unwrap();
        }
        let _c2 = clock::pinned("2026-11-25T02:00:00+00:00");
        let out = tick(&conn, local(2026, 11, 25, 10)).unwrap();
        assert_eq!(out.stage, 2, "day 24 with 38 evidence jumps straight to R2");
        let pending = db::pending_relationship_logs(&conn).unwrap();
        assert_eq!(pending.len(), 1, "one announcement, not two");
        assert!(
            pending[0].3.contains("处了一阵子"),
            "look-back tone: {}",
            pending[0].3
        );
    }

    #[test]
    fn first_refusal_fires_once_inside_the_window_only() {
        let _c = clock::pinned("2026-11-01T02:00:00+00:00");
        let conn = mem();
        born_on(&conn, "2026-10-01T02:00:00+00:00");
        db::add_event(&conn, "dialogue", "hi").unwrap();
        let _c2 = clock::pinned("2026-11-01T03:00:00+00:00");
        // The row must exist first — an UPDATE against no row is a silent
        // no-op (the same trap the form-line poke test hit).
        db::ensure_relationship(&conn).unwrap();
        db::set_relationship_stage(&conn, 1).unwrap(); // W1 D3：≥R1；stage_since = 11-01 03:00

        let now = local(2026, 11, 3, 10);
        // Stage ≥1, inside the window, no shut_up → fires.
        assert!(maybe_first_refusal(&conn, now).unwrap());
        // Second time → already fired.
        assert!(!maybe_first_refusal(&conn, now).unwrap());

        // Stage 0 (拘谨) never qualifies.
        let conn3 = mem();
        born_on(&conn3, "2026-10-01T02:00:00+00:00");
        db::add_event(&conn3, "dialogue", "hi").unwrap();
        db::ensure_relationship(&conn3).unwrap();
        db::set_relationship_stage(&conn3, 0).unwrap();
        assert!(!maybe_first_refusal(&conn3, local(2026, 11, 2, 10)).unwrap());

        // Outside the 7-day window it can never fire (fresh state, no log).
        let conn2 = mem();
        born_on(&conn2, "2026-10-01T02:00:00+00:00");
        db::add_event(&conn2, "dialogue", "hi").unwrap();
        db::ensure_relationship(&conn2).unwrap();
        db::set_relationship_stage(&conn2, 2).unwrap();
        let _c3 = clock::pinned("2026-11-20T03:00:00+00:00");
        assert!(!maybe_first_refusal(&conn2, local(2026, 11, 20, 10)).unwrap());
    }

    #[test]
    fn backoff_rate_is_none_without_asks_and_parses_recent_window() {
        let conn = mem();
        let now = local(2026, 11, 19, 10);
        assert_eq!(backoff_rate_recent(&conn, now, 7).unwrap(), None);
        predict(&conn, "2026-11-18", "shut_up");
        predict(&conn, "2026-11-17", "hit");
        let r = backoff_rate_recent(&conn, now, 7).unwrap().unwrap();
        assert!((r - 0.5).abs() < 1e-9);
        // Far in the past → outside the window → None again.
        assert_eq!(
            backoff_rate_recent(&conn, local(2026, 12, 19, 10), 7).unwrap(),
            None
        );
    }
