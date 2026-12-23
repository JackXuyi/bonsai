    use super::*;
    use crate::memory::clock;

    fn mem() -> Connection {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join("bonsai-predict-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("test-{}-{n}.sqlite3", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let conn = db::open(&path).unwrap();
        // 调度测试只验规则/时间窗；LM 默认开，会打到本机实际模型（结果随
        // 本地是否在跑而变），这里显式关掉保证确定性。
        db::set_setting(&conn, SETTING_PREDICT_LM, "0").unwrap();
        conn
    }

    fn habit(conn: &Connection, content: &str, conf: f64) -> i64 {
        db::add_preference(conn, "habit", content, conf).unwrap()
    }

    fn local(y: i32, m: u32, d: u32, h: u32) -> chrono::DateTime<chrono::Local> {
        use chrono::TimeZone;
        chrono::Local
            .with_ymd_and_hms(y, m, d, h, 0, 0)
            .single()
            .unwrap()
    }

    #[test]
    fn habit_rule_takes_priority_and_parses_hour() {
        let digest = PredictionDigest {
            habits: vec![(1, "用户 14 点左右开会".into(), 0.7)],
            ..Default::default()
        };
        let c = RulePredictor.predict(&digest).unwrap();
        assert_eq!(c.ask_after_hour, 14);
        assert_eq!(c.basis.len(), 1);
        assert!(c.guess.contains("开会"));
    }

    #[test]
    fn habit_without_parseable_hour_defaults_to_ten() {
        let digest = PredictionDigest {
            habits: vec![(2, "用户喜欢在写完代码后散步".into(), 0.6)],
            ..Default::default()
        };
        let c = RulePredictor.predict(&digest).unwrap();
        assert_eq!(c.ask_after_hour, 10);
    }

    #[test]
    fn no_evidence_means_no_guess() {
        let c = RulePredictor.predict(&PredictionDigest::default());
        assert!(c.is_none(), "宁缺毋滥: empty digest → None");
    }

    #[test]
    fn schedule_no_candidate_records_skip_and_can_upgrade_later() {
        let _clock = clock::pinned("2026-11-19T02:00:00+00:00");
        let conn = mem();
        let digest = PredictionDigest::default();
        let now = local(2026, 11, 19, 10);
        match schedule_iteration(&conn, &digest, now, false).unwrap() {
            ScheduleOutcome::Skipped(Some("no_candidate")) => {}
            other => panic!("expected no_candidate skip, got {other:?}"),
        }
        let row = db::prediction_on_day(&conn, "2026-11-19").unwrap().unwrap();
        assert!(row.asked_at.is_none());
        assert_eq!(row.skip_reason.as_deref(), Some("no_candidate"));
    }

    #[test]
    fn schedule_outside_window_waits_without_recording() {
        let _clock = clock::pinned("2026-11-19T02:00:00+00:00");
        let conn = mem();
        let digest = PredictionDigest {
            habits: vec![(1, "用户 16 点左右散步".into(), 0.7)],
            ..Default::default()
        };
        let now = local(2026, 11, 19, 9); // far from 16
        match schedule_iteration(&conn, &digest, now, false).unwrap() {
            ScheduleOutcome::Skipped(None) => {}
            other => panic!("expected silent wait, got {other:?}"),
        }
        assert!(db::prediction_on_day(&conn, "2026-11-19")
            .unwrap()
            .is_none());
    }

    #[test]
    fn schedule_delivers_once_then_never_again() {
        let _clock = clock::pinned("2026-11-19T06:00:00+00:00");
        let conn = mem();
        let digest = PredictionDigest {
            habits: vec![(1, "用户 14 点左右开会".into(), 0.7)],
            ..Default::default()
        };
        let now = local(2026, 11, 19, 14);
        let id = match schedule_iteration(&conn, &digest, now, false).unwrap() {
            ScheduleOutcome::Asked(id, g) => (id, g),
            other => panic!("expected asked, got {other:?}"),
        };
        assert!(id.1.contains("开会"));
        // Same hour again → already asked.
        match schedule_iteration(&conn, &digest, now, false).unwrap() {
            ScheduleOutcome::Skipped(None) => {}
            other => panic!("expected quiet skip, got {other:?}"),
        }
    }

    #[test]
    fn busy_and_spoke_today_record_respective_skips() {
        let _clock = clock::pinned("2026-11-19T06:00:00+00:00");
        let conn = mem();
        let digest = PredictionDigest {
            habits: vec![(1, "用户 14 点左右开会".into(), 0.7)],
            ..Default::default()
        };
        let now = local(2026, 11, 19, 14);
        match schedule_iteration(&conn, &digest, now, true).unwrap() {
            ScheduleOutcome::Skipped(Some("busy")) => {}
            other => panic!("expected busy skip, got {other:?}"),
        }
        // Simulate the proactive channel having spoken today.
        db::add_event_meta(
            &conn,
            "dialogue",
            "早",
            Some("assistant"),
            Some(crate::dialogue::PROACTIVE_SESSION),
        )
        .unwrap();
        match schedule_iteration(&conn, &digest, now, false).unwrap() {
            ScheduleOutcome::Skipped(Some("spoke_today")) => {}
            other => panic!("expected spoke_today skip, got {other:?}"),
        }
    }

    #[test]
    fn shut_up_backs_off_three_days() {
        let _clock = clock::pinned("2026-11-19T06:00:00+00:00");
        let conn = mem();
        let digest = PredictionDigest {
            habits: vec![(1, "用户 14 点左右开会".into(), 0.7)],
            ..Default::default()
        };
        let day1 = local(2026, 11, 19, 14);
        let id = match schedule_iteration(&conn, &digest, day1, false).unwrap() {
            ScheduleOutcome::Asked(id, _) => id,
            other => panic!("expected asked, got {other:?}"),
        };
        assert!(apply_feedback(&conn, id, "shut_up").unwrap());

        // Next 3 days: backoff.
        for offset in 1..=3 {
            let day = local(2026, 11, 19 + offset, 14);
            match schedule_iteration(&conn, &digest, day, false).unwrap() {
                ScheduleOutcome::Skipped(Some("backoff")) => {}
                other => panic!("day +{offset}: expected backoff, got {other:?}"),
            }
        }
        // Day 4: deliverable again.
        let day4 = local(2026, 11, 23, 14);
        assert!(matches!(
            schedule_iteration(&conn, &digest, day4, false).unwrap(),
            ScheduleOutcome::Asked(_, _)
        ));
    }

    #[test]
    fn feedback_after_48h_is_rejected() {
        let _clock = clock::pinned("2026-11-19T06:00:00+00:00");
        let conn = mem();
        let digest = PredictionDigest {
            habits: vec![(1, "用户 14 点左右开会".into(), 0.7)],
            ..Default::default()
        };
        let id = match schedule_iteration(&conn, &digest, local(2026, 11, 19, 14), false).unwrap() {
            ScheduleOutcome::Asked(id, _) => id,
            other => panic!("expected asked, got {other:?}"),
        };
        let _clock2 = clock::pinned("2026-11-23T06:00:00+00:00"); // > 48h later
        assert!(!apply_feedback(&conn, id, "hit").unwrap());
    }

    #[test]
    fn hit_feedback_bumps_preference_and_stats_track_accuracy() {
        let _clock = clock::pinned("2026-11-19T06:00:00+00:00");
        let conn = mem();
        let pid = habit(&conn, "用户 14 点左右开会", 0.6);
        let digest = PredictionDigest {
            habits: vec![(pid, "用户 14 点左右开会".into(), 0.6)],
            ..Default::default()
        };
        let id = match schedule_iteration(&conn, &digest, local(2026, 11, 19, 14), false).unwrap() {
            ScheduleOutcome::Asked(id, _) => id,
            other => panic!("expected asked, got {other:?}"),
        };
        assert!(apply_feedback(&conn, id, "hit").unwrap());
        let (_, _, conf) = db::active_habits(&conn).unwrap()[0];
        assert!((conf - 0.7).abs() < 1e-9, "hit bumps habit confidence +0.1");

        // Second day: miss.
        let _clock2 = clock::pinned("2026-11-20T06:00:00+00:00");
        let id2 = match schedule_iteration(&conn, &digest, local(2026, 11, 20, 14), false).unwrap()
        {
            ScheduleOutcome::Asked(id, _) => id,
            other => panic!("expected asked, got {other:?}"),
        };
        assert!(apply_feedback(&conn, id2, "miss").unwrap());

        let stats = db::prediction_stats(&conn).unwrap();
        assert_eq!(stats.hit, 1);
        assert_eq!(stats.miss, 1);
        assert_eq!(stats.asked, 2);
        assert!((stats.accuracy.unwrap() - 0.5).abs() < 1e-9);
        assert!((stats.accuracy_7d.unwrap() - 0.5).abs() < 1e-9);
        assert_eq!(stats.backoff_rate, Some(0.0));
    }

    #[test]
    fn record_skip_does_not_overwrite_an_asked_day() {
        let _clock = clock::pinned("2026-11-19T06:00:00+00:00");
        let conn = mem();
        let digest = PredictionDigest {
            habits: vec![(1, "用户 14 点左右开会".into(), 0.7)],
            ..Default::default()
        };
        schedule_iteration(&conn, &digest, local(2026, 11, 19, 14), false).unwrap();
        db::record_skip(&conn, "2026-11-19", "busy").unwrap();
        let row = db::prediction_on_day(&conn, "2026-11-19").unwrap().unwrap();
        assert!(row.asked_at.is_some(), "asked day must not be rewritten");
        assert!(row.skip_reason.is_none());
    }

    /// Release gates as a resident CI test (plan-predict.md §4): a compliant
    /// prediction history must read as 命中率 ≥ 50% and 退避率 < 10%; and the
    /// gate must actually reject a bad one (targets are enforced, not decor).
    const GATE_MIN_ACCURACY: f64 = 0.5;
    const GATE_MAX_BACKOFF: f64 = 0.1;

    #[test]
    fn metric_gates_accept_compliant_history_and_reject_bad() {
        let conn = mem();
        // 9 asked days: 8 hits, 1 miss, 0 shut_up → accuracy 0.89, backoff 0.
        for i in 0..9 {
            let _clock = clock::pinned(&format!("2026-11-{:02}T06:00:00+00:00", 10 + i));
            let row =
                db::record_prediction(&conn, &format!("2026-11-{:02}", 10 + i), "guess", "[]", 14)
                    .unwrap();
            let verdict = if i == 4 { "miss" } else { "hit" };
            assert!(apply_feedback(&conn, row, verdict).unwrap());
        }
        let s = db::prediction_stats(&conn).unwrap();
        assert!(s.accuracy.unwrap() >= GATE_MIN_ACCURACY);
        assert!(s.backoff_rate.unwrap() < GATE_MAX_BACKOFF);

        // Bad history: half shut_up → gate rejects.
        let conn2 = mem();
        for i in 0..4 {
            let _clock = clock::pinned(&format!("2026-12-{:02}T06:00:00+00:00", 1 + i));
            let row =
                db::record_prediction(&conn2, &format!("2026-12-{:02}", 1 + i), "guess", "[]", 14)
                    .unwrap();
            let verdict = if i < 2 { "shut_up" } else { "hit" };
            assert!(apply_feedback(&conn2, row, verdict).unwrap());
        }
        let s2 = db::prediction_stats(&conn2).unwrap();
        assert!(
            s2.backoff_rate.unwrap() >= GATE_MAX_BACKOFF,
            "50% shut_up must trip the back-off gate"
        );
    }
