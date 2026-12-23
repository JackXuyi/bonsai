use super::*;

#[test]
fn v9_creates_trace_tables() {
    let _conn = mem();
    // Fresh schema carries the v9 tables; migrate on a legacy v1 db too.
    let legacy = Connection::open_in_memory().unwrap();
    legacy
        .execute_batch(
            "CREATE TABLE events (id INTEGER PRIMARY KEY AUTOINCREMENT, ts TEXT NOT NULL,
                     kind TEXT NOT NULL, content TEXT NOT NULL);
                 CREATE TABLE facts (id INTEGER PRIMARY KEY AUTOINCREMENT, ts TEXT NOT NULL,
                     content TEXT NOT NULL, source_event_id INTEGER, invalid_at TEXT);
                 CREATE TABLE boundaries (id INTEGER PRIMARY KEY AUTOINCREMENT,
                     content TEXT NOT NULL)",
        )
        .unwrap();
    migrate(&legacy).unwrap();
    assert_eq!(user_version(&legacy).unwrap(), SCHEMA_VERSION);
    let n: i64 = legacy
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table'
                 AND name IN ('turn_trace','trace_steps')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(n, 2, "migrated db must carry both trace tables");
}

#[test]
fn trace_turn_persist_get_and_find_by_event_roundtrip() {
    let conn = mem();
    let draft = TraceTurnDraft {
        session_id: "s1".into(),
        kind: "model".into(),
        model_used: true,
        error_kind: None,
        attempts: None,
        prompt_tokens_est: Some(800),
        prompt_tokens_actual: Some(1200),
        dropped_turns: Some(2),
        completion_tokens: Some(40),
        cache_read_tokens: Some(100),
        cache_write_tokens: Some(0),
        ttft_ms: Some(420),
        ttft_steps: Some(1),
        decode_ms: Some(900),
        decode_tokens: Some(40),
        tool_label: Some("builtin:memory_search".into()),
        filter_report: Some(r#"{"explicit":false,"hedged":false}"#.into()),
        duration_ms: Some(1234),
        user_text: Some("帮我看看明天安排".into()),
        reply_text: Some("明天上午有两条".into()),
        blocks_json: None,
        steps: vec![
            TraceStepDraft {
                step_kind: "crisis_check".into(),
                title: "危机拦截检查".into(),
                prompt: None,
                output: None,
                args_json: None,
                summary: None,
                outcome: Some("miss".into()),
                duration_ms: None,
                user_text: None,
            },
            TraceStepDraft {
                step_kind: "llm_round".into(),
                title: "直接对话".into(),
                prompt: Some("SYS".into()),
                output: Some("REPLY".into()),
                args_json: None,
                summary: None,
                outcome: Some("answered".into()),
                duration_ms: Some(900),
                user_text: Some("在吗".into()),
            },
        ],
    };
    let uid = add_event(&conn, "dialogue", "user text").unwrap();
    let aid = add_event(&conn, "dialogue", "assistant reply").unwrap();
    let turn_id = trace_turn_persist(&conn, &draft, Some(uid), Some(aid)).unwrap();

    // Full readback: master + ordered steps.
    let trace = turn_trace_get(&conn, turn_id)
        .unwrap()
        .expect("turn exists");
    assert_eq!(trace.kind, "model");
    assert!(trace.model_used);
    assert_eq!(trace.user_event_id, Some(uid));
    assert_eq!(trace.assistant_event_id, Some(aid));
    assert_eq!(trace.prompt_tokens_actual, Some(1200));
    assert_eq!(trace.completion_tokens, Some(40));
    assert_eq!(trace.ttft_ms, Some(420));
    assert_eq!(trace.dropped_turns, Some(2));
    assert_eq!(trace.steps.len(), 2);
    assert_eq!(trace.steps[0].seq, 1);
    assert_eq!(trace.steps[0].step_kind, "crisis_check");
    assert_eq!(trace.steps[1].seq, 2);
    assert_eq!(trace.steps[1].prompt.as_deref(), Some("SYS"));

    // Both sides of the dialogue resolve to the same turn; a stranger id
    // resolves to nothing.
    assert_eq!(turn_trace_find_by_event(&conn, uid).unwrap(), Some(turn_id));
    assert_eq!(turn_trace_find_by_event(&conn, aid).unwrap(), Some(turn_id));
    assert_eq!(turn_trace_find_by_event(&conn, 999_999).unwrap(), None);
    assert!(turn_trace_get(&conn, 999_999).unwrap().is_none());
}

#[test]
fn last_turn_tool_calls_reads_only_latest_turn() {
    let conn = mem();
    let older = TraceTurnDraft {
        session_id: "s1".into(),
        kind: "model".into(),
        model_used: true,
        error_kind: None,
        attempts: None,
        prompt_tokens_est: None,
        prompt_tokens_actual: None,
        dropped_turns: None,
        completion_tokens: None,
        cache_read_tokens: None,
        cache_write_tokens: None,
        ttft_ms: None,
        ttft_steps: None,
        decode_ms: None,
        decode_tokens: None,
        tool_label: None,
        filter_report: None,
        duration_ms: None,
        user_text: Some("旧".into()),
        reply_text: Some("旧答".into()),
        blocks_json: None,
        steps: vec![TraceStepDraft {
            step_kind: "tool_call".into(),
            title: "工具调用 · memory_search".into(),
            prompt: None,
            output: None,
            args_json: Some(r#"{"q":"旧"}"#.into()),
            summary: Some("旧检索".into()),
            outcome: Some("ok".into()),
            duration_ms: Some(10),
            user_text: None,
        }],
    };
    let newer = TraceTurnDraft {
        session_id: "s1".into(),
        kind: "model".into(),
        model_used: true,
        error_kind: None,
        attempts: None,
        prompt_tokens_est: None,
        prompt_tokens_actual: None,
        dropped_turns: None,
        completion_tokens: None,
        cache_read_tokens: None,
        cache_write_tokens: None,
        ttft_ms: None,
        ttft_steps: None,
        decode_ms: None,
        decode_tokens: None,
        tool_label: None,
        filter_report: None,
        duration_ms: None,
        user_text: Some("新".into()),
        reply_text: Some("新答".into()),
        blocks_json: None,
        steps: vec![
            TraceStepDraft {
                step_kind: "tool_call".into(),
                title: "工具调用 · fs_read".into(),
                prompt: None,
                output: None,
                args_json: Some(r#"{"path":"/tmp/a"}"#.into()),
                summary: Some("读了 /tmp/a".into()),
                outcome: Some("ok".into()),
                duration_ms: Some(12),
                user_text: None,
            },
            TraceStepDraft {
                step_kind: "llm_round".into(),
                title: "直接对话".into(),
                prompt: None,
                output: Some("done".into()),
                args_json: None,
                summary: None,
                outcome: Some("answered".into()),
                duration_ms: Some(20),
                user_text: None,
            },
        ],
    };
    let _ = trace_turn_persist(&conn, &older, None, None).unwrap();
    let _ = trace_turn_persist(&conn, &newer, None, None).unwrap();

    let calls = last_turn_tool_calls(&conn, "s1", 4).unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "fs_read");
    assert_eq!(calls[0].1, "读了 /tmp/a");
    assert!(last_turn_tool_calls(&conn, "missing", 4).unwrap().is_empty());
}

#[test]
fn window_stats_rolls_up_tools_predictions_and_relationship() {
    let conn = mem();
    // In-window tool calls: same action twice, another once.
    log_tool_call(&conn, "calendar", "agenda_today", "ok", None, None).unwrap();
    log_tool_call(&conn, "calendar", "agenda_today", "ok", None, None).unwrap();
    log_tool_call(&conn, "memory_search", "search", "ok", None, None).unwrap();
    // Out-of-window call (1990) must not be counted.
    conn.execute(
            "INSERT INTO tool_calls (ts, tool, action, outcome) VALUES ('1990-01-01T00:00:00+00:00','x','y','ok')",
            [],
        )
        .unwrap();

    conn.execute(
        "INSERT INTO predictions (date, guess, basis, ask_after_hour, asked_at, feedback)
             VALUES ('2026-11-17','g','[]',9,'2026-11-17T09:00:00+00:00','hit'),
                    ('2026-11-18','g','[]',9,'2026-11-18T09:00:00+00:00','miss'),
                    ('2026-11-19','g','[]',9,NULL,NULL)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO relationship_progress (date, present, score, computed_at)
             VALUES ('2026-11-17',1,1,'x'), ('2026-11-18',1,2,'x')",
        [],
    )
    .unwrap();

    let s = window_stats(
        &conn,
        "2020-01-01T00:00:00+00:00",
        "2030-01-01T00:00:00+00:00",
        "2026-11-17",
        "2026-11-19",
    )
    .unwrap();
    assert_eq!(s.tools[0], ("calendar:agenda_today".to_string(), 2));
    assert_eq!(s.tools.len(), 2);
    assert_eq!(s.predictions_asked, 2, "unasked row is not a guess made");
    assert_eq!((s.predictions_hit, s.predictions_miss), (1, 1));
    assert_eq!(s.relationship_score, 3);
    assert_eq!(s.relationship_days, 2);

    // Empty window → zeroed, never an error.
    let empty = window_stats(
        &conn,
        "1995-01-01T00:00:00+00:00",
        "1995-02-01T00:00:00+00:00",
        "1995-01-01",
        "1995-01-31",
    )
    .unwrap();
    assert_eq!(empty, WindowStats::default());
}
