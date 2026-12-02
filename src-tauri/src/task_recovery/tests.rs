    use super::*;
    use crate::memory::db;

    fn step(seq: i32, status: &str, tcid: Option<i64>) -> PlanStep {
        PlanStep {
            seq,
            intent: format!("s{seq}"),
            tool_hint: "fs_read".into(),
            status: status.into(),
            attempts: 1,
            tool_call_id: tcid,
            idempotency_key: None,
            effect_class: None,
        }
    }

    #[test]
    fn checkpoint_requires_done_and_ok_audit() {
        let s = step(0, "done", Some(9));
        assert!(is_checkpoint_complete(&s, Some("ok")));
        assert!(!is_checkpoint_complete(&s, Some("error")));
        assert!(!is_checkpoint_complete(
            &step(0, "running", Some(9)),
            Some("ok")
        ));
        assert!(!is_checkpoint_complete(&step(0, "done", None), Some("ok")));
    }

    #[test]
    fn heal_audit_ok_promotes_plan_done() {
        let mut plan = PlanJson {
            version: 1,
            goal: "g".into(),
            steps: vec![step(0, "running", Some(1))],
            replans: 0,
        };
        let lookup = |id: i64| if id == 1 { Some("ok".into()) } else { None };
        assert!(heal_plan_checkpoints(&mut plan, &lookup));
        assert_eq!(plan.steps[0].status, "done");
    }

    #[test]
    fn heal_done_without_audit_demotes() {
        let mut plan = PlanJson {
            version: 1,
            goal: "g".into(),
            steps: vec![step(0, "done", None)],
            replans: 0,
        };
        let lookup = |_id: i64| None;
        assert!(heal_plan_checkpoints(&mut plan, &lookup));
        assert_eq!(plan.steps[0].status, "pending");
    }

    #[test]
    fn reentry_write_without_proof_asks_user() {
        assert_eq!(
            reentry_decision("pending", None, EffectClass::Write, false),
            ReentryDecision::AskUser
        );
        assert_eq!(
            reentry_decision("pending", None, EffectClass::Unknown, false),
            ReentryDecision::AskUser
        );
    }

    #[test]
    fn reentry_read_retries() {
        assert_eq!(
            reentry_decision("pending", None, EffectClass::Read, false),
            ReentryDecision::Retry
        );
    }

    #[test]
    fn reentry_idempotent_key_skips() {
        assert_eq!(
            reentry_decision("pending", None, EffectClass::Write, true),
            ReentryDecision::Skip
        );
    }

    #[test]
    fn user_cancel_never_resumes() {
        assert!(!may_resume("interrupted", Some("user")));
        assert!(may_resume("interrupted", None));
        assert!(may_resume("interrupted", Some("budget")));
        assert!(!may_resume("done", None));
    }

    #[test]
    fn last_safe_and_next_step() {
        let plan = PlanJson {
            version: 1,
            goal: "g".into(),
            steps: vec![
                step(0, "done", Some(1)),
                step(1, "pending", None),
                step(2, "pending", None),
            ],
            replans: 0,
        };
        let lookup = |id: i64| if id == 1 { Some("ok".into()) } else { None };
        let safe = last_safe_seq(&plan, &lookup);
        assert_eq!(safe, 0);
        assert_eq!(next_resume_step(&plan, safe).unwrap().seq, 1);
    }

    #[test]
    fn prepare_resume_db_roundtrip() {
        let conn = Connection::open_in_memory().unwrap();
        db::init_schema_for_test(&conn).unwrap();
        // migrate additive cols for in-memory fresh SCHEMA (v20 in SCHEMA string)
        let id = "t-resume-1";
        conn.execute(
            "INSERT INTO tasks (id, created_at, goal, status, plan_mode, interrupt_kind)
             VALUES (?1, ?2, '读再写', 'interrupted', 'planned', 'crash')",
            params![id, clock::now_iso()],
        )
        .unwrap();
        let plan = PlanJson {
            version: 1,
            goal: "读再写".into(),
            steps: vec![
                {
                    let mut s = step(0, "done", Some(1));
                    s.effect_class = Some("read".into());
                    s
                },
                {
                    let mut s = step(1, "pending", None);
                    s.effect_class = Some("read".into());
                    s.tool_hint = "fs_read".into();
                    s
                },
            ],
            replans: 0,
        };
        db::plan_put(&conn, id, &plan).unwrap();
        conn.execute(
            "INSERT INTO tool_calls (id, ts, tool, action, outcome, task_id)
             VALUES (1, ?1, 'builtin', 'fs_read', 'ok', ?2)",
            params![clock::now_iso(), id],
        )
        .unwrap();

        let r = prepare_resume(&conn, id).unwrap();
        assert_eq!(r.outcome, "ready");
        assert_eq!(r.resume_cursor, Some(1));
        assert_eq!(r.last_safe_seq, 0);
        assert!(r.message.contains("云端对话"), "{}", r.message);

        // 无 session_id 时不可按会话挂载
        assert!(session_ready_resume(&conn, "s-resume").unwrap().is_none());
        conn.execute(
            "UPDATE tasks SET session_id = 's-resume' WHERE id = ?1",
            params![id],
        )
        .unwrap();
        let mount = session_ready_resume(&conn, "s-resume").unwrap().expect("mounted");
        assert_eq!(mount.task_id, id);
        assert_eq!(mount.resume_cursor, 1);
        assert!(mount.pending_intents.iter().any(|i| i.contains("读") || !i.is_empty()));

        // 用户取消后拒绝
        db::task_set_cancel_reason(&conn, id, "user").unwrap();
        conn.execute(
            "UPDATE tasks SET status = 'canceled' WHERE id = ?1",
            params![id],
        )
        .unwrap();
        let r2 = prepare_resume(&conn, id).unwrap();
        assert_eq!(r2.outcome, "refused");
    }

    #[test]
    fn write_step_prepare_asks_user() {
        let conn = Connection::open_in_memory().unwrap();
        db::init_schema_for_test(&conn).unwrap();
        let id = "t-write";
        conn.execute(
            "INSERT INTO tasks (id, created_at, goal, status, plan_mode)
             VALUES (?1, ?2, '写文件', 'interrupted', 'planned')",
            params![id, clock::now_iso()],
        )
        .unwrap();
        let plan = PlanJson {
            version: 1,
            goal: "写文件".into(),
            steps: vec![{
                let mut s = step(0, "pending", None);
                s.effect_class = Some("write".into());
                s
            }],
            replans: 0,
        };
        db::plan_put(&conn, id, &plan).unwrap();
        let r = prepare_resume(&conn, id).unwrap();
        assert_eq!(r.outcome, "ask_user");
    }
