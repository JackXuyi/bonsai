use super::*;

#[test]
fn save_list_masks_secrets() {
    let conn = mem();
    let id = insert_server(
        &conn,
        "远程天气",
        "http",
        None,
        &[],
        Some("https://mcp.example.com/v1"),
        &hdrs(&[("Authorization", "Bearer supersecret99")]),
        &[],
    )
    .unwrap();
    let rows = list_raw(&conn).unwrap();
    assert_eq!(rows.len(), 1);
    let v = view(&rows[0], &conn, None);
    assert!(!v.enabled, "new server starts disabled (RK-04)");
    let rendered = serde_json::to_string(&v).unwrap();
    assert!(
        !rendered.contains("supersecret99"),
        "plaintext must not leak"
    );
    assert!(rendered.contains("••••"));
    assert_eq!(v.id, id);
}

#[test]
fn save_validation_rejects_bad_transport_fields() {
    let conn = mem();
    assert_eq!(
        insert_server(&conn, "x", "stdio", None, &[], None, &[], &[]).unwrap_err(),
        "bad_command"
    );
    assert_eq!(
        insert_server(&conn, "x", "http", None, &[], Some("ftp://x"), &[], &[]).unwrap_err(),
        "bad_url"
    );
    assert_eq!(
        insert_server(&conn, "x", "http", None, &[], None, &[], &[]).unwrap_err(),
        "bad_url"
    );
    assert_eq!(
        insert_server(&conn, "x", "stdio", Some("/bin/sh"), &[], None, &[], &[]).unwrap_err(),
        "bad_command"
    );
    assert_eq!(
        insert_server(&conn, "x", "stdio", Some("npx;id"), &[], None, &[], &[]).unwrap_err(),
        "bad_command"
    );
    insert_server(
        &conn,
        "ok",
        "stdio",
        Some("/usr/local/bin/mcp-server-fs"),
        &[],
        None,
        &[],
        &[],
    )
    .unwrap();
}

#[test]
fn remove_deletes_row_and_reports_missing() {
    let conn = mem();
    let id = insert_server(
        &conn,
        "n",
        "http",
        None,
        &[],
        Some("https://x.com"),
        &[],
        &[],
    )
    .unwrap();
    delete_server(&conn, &id).unwrap();
    assert!(list_raw(&conn).unwrap().is_empty());
    assert_eq!(delete_server(&conn, &id).unwrap_err(), "server_not_found");
}

#[test]
fn update_missing_row_errors_loudly() {
    let conn = mem();
    assert_eq!(
        update_server(
            &conn,
            "nope",
            "n",
            "http",
            None,
            &[],
            Some("https://x.com"),
            &[],
            &[]
        )
        .unwrap_err(),
        "server_not_found"
    );
}

#[test]
fn toggle_flow_with_mock_client() {
    // No live client in CI: connect fails → enabled must stay 0.
    let conn = mem();
    let id = insert_server(
        &conn,
        "本地",
        "stdio",
        Some("/nonexistent-bonsai-mcp-bin"),
        &[],
        None,
        &[],
        &[],
    )
    .unwrap();
    let row = row_from(&conn, &id).unwrap();
    assert!(connect_and_cache(&conn, &row, None, None).is_err());
    let enabled: i64 = conn
        .query_row("SELECT enabled FROM mcp_servers WHERE id=?1", [&id], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(enabled, 0, "failed connect must not flip enabled");
}

#[test]
fn connect_rejects_empty_env_before_spawn() {
    let conn = mem();
    let id = insert_server(
        &conn,
        "GitHub",
        "stdio",
        Some("npx"),
        &["-y".into(), "@modelcontextprotocol/server-github".into()],
        None,
        &[],
        &[("GITHUB_PERSONAL_ACCESS_TOKEN".into(), String::new())],
    )
    .unwrap();
    let row = row_from(&conn, &id).unwrap();
    let err = match connect_and_cache(&conn, &row, None, None) {
        Err(e) => e,
        Ok(_) => panic!("expected mcp_missing_env, got Ok"),
    };
    assert!(
        err.starts_with(crate::mcp::ERR_MISSING_ENV),
        "expected mcp_missing_env, got {err}"
    );
    assert!(err.contains("GITHUB_PERSONAL_ACCESS_TOKEN"));
}

#[test]
fn merge_env_keeps_previous_when_blank_or_masked() {
    let prev = vec![("TOKEN".into(), "secret-value".into())];
    let incoming = vec![
        ("TOKEN".into(), String::new()),
        ("OTHER".into(), "••••".into()),
    ];
    let merged = crate::mcp_admin::servers::merge_env_update(&prev, &incoming);
    let map: std::collections::HashMap<_, _> = merged.into_iter().collect();
    assert_eq!(map.get("TOKEN").map(String::as_str), Some("secret-value"));
    assert_eq!(map.get("OTHER").map(String::as_str), Some(""));
}

#[test]
fn audit_rows_round_trip_masked() {
    let conn = mem();
    // The caller (execute_audited) masks before logging — same here.
    let summary = mask_secrets("args {\"auth\": \"Bearer tokensecret1\"}");
    db::log_agent_tool_call(
        &conn,
        "mcp",
        "weather",
        "ok",
        "auto_allowed",
        Some(&summary),
        Some("trace-1"),
        true,
        Some(42),
        None,
    )
    .unwrap();
    let records = db::tool_call_records(&conn, 10).unwrap();
    assert_eq!(records.len(), 1);
    let r = &records[0];
    assert!(r.remote);
    assert_eq!(r.result_status.as_deref(), Some("auto_allowed"));
    assert!(r.params_summary.as_deref().unwrap_or("").contains("••••"));
    assert!(!r
        .params_summary
        .as_deref()
        .unwrap_or("")
        .contains("tokensecret1"));
}

#[test]
fn auto_gate_allows_ask_gate_denies() {
    use crate::agent_tools::AutoAllowGate;
    let call = ToolCall {
        name: "t".into(),
        args: serde_json::json!({}),
    };
    assert_eq!(
        AutoAllowGate.check(&call, "s", false),
        ApprovalDecision::Allow
    );
    // No app handle → no one can answer → Deny (never a silent allow).
    let headless = AskFirstGate::new(
        Arc::new(ApprovalBroker::default()),
        None,
        Arc::new(SessionToolAllow::default()),
    );
    assert_eq!(headless.check(&call, "s", false), ApprovalDecision::Deny);
}

#[test]
fn approval_broker_handshake() {
    let broker = Arc::new(ApprovalBroker::default());
    assert!(
        !broker.reply(Some(1), true),
        "nothing pending → stale reply"
    );

    let (id, slot) = broker.register("t");
    assert_eq!(broker.peek_tool(Some(id)).as_deref(), Some("t"));
    assert!(!broker.reply(Some(id + 99), true), "id mismatch is ignored");
    assert!(
        broker.has_pending(),
        "mismatched reply must not consume the slot"
    );
    assert!(broker.reply(Some(id), true));
    let (lock, _) = &*slot;
    assert_eq!(*lock.lock().unwrap(), Some(true));
    assert!(!broker.reply(Some(id), true), "second reply is a no-op");
}

#[test]
fn session_allow_skips_ask_and_clears_on_session_switch() {
    let allow = Arc::new(SessionToolAllow::default());
    allow.bind_session("s1");
    allow.grant("fs_write");
    let gate = AskFirstGate::new(Arc::new(ApprovalBroker::default()), None, allow.clone());
    let call = ToolCall {
        name: "fs_write".into(),
        args: serde_json::json!({"path": "/tmp/a.md", "content": "x"}),
    };
    // headless 本应拒；白名单命中则放行
    assert_eq!(
        gate.check(&call, "fs_write", false),
        ApprovalDecision::Allow
    );
    let other = ToolCall {
        name: "fs_copy".into(),
        args: serde_json::json!({"from": "/a", "to": "/b"}),
    };
    assert_eq!(gate.check(&other, "fs_copy", false), ApprovalDecision::Deny);

    allow.bind_session("s2");
    assert!(!allow.allows("fs_write"), "换会话清空白名单");
    assert_eq!(gate.check(&call, "fs_write", false), ApprovalDecision::Deny);
}

#[test]
fn execute_audited_unknown_tool_errors() {
    let s = mem_store();
    let kit = AgentKit::empty();
    let err = execute_audited(&s, &kit, "ghost", serde_json::json!({})).unwrap_err();
    assert_eq!(err, "unknown_tool");
}

#[test]
fn execute_audited_records_ok_and_failure_status() {
    let s = mem_store();

    // ok path: auto_allowed + masked params.
    let mut ok = crate::mcp::MockMcpProvider::with_tool("weather", "查天气", "{}");
    ok.replies.insert("weather".into(), "杭州多云 18 度".into());
    let kit = AgentKit {
        providers: vec![Box::new(ok)],
        gate: Box::new(crate::agent_tools::AutoAllowGate),
        ask_gate: Box::new(AskFirstGate::new(
            std::sync::Arc::new(ApprovalBroker::default()),
            None,
            std::sync::Arc::new(SessionToolAllow::default()),
        )),
        task_id: Mutex::new(None),
        prompt_trace: Mutex::new(Vec::new()),
        tool_cache: Default::default(),
        ..AgentKit::empty()
    };
    kit.trace("round1:candidates=1".into());
    let out = execute_audited(
        &s,
        &kit,
        "weather",
        serde_json::json!({"auth": "Bearer sk-abcdefgh123"}),
    )
    .unwrap();
    assert_eq!(out.summary, "杭州多云 18 度");

    let rec = &with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap())[0];
    assert_eq!(rec.tool, "mcp");
    assert_eq!(rec.action, "weather");
    assert_eq!(rec.outcome, "ok");
    assert_eq!(rec.result_status.as_deref(), Some("auto_allowed"));
    assert!(rec.duration_ms.is_some());
    assert_eq!(rec.prompt_trace.as_deref(), Some("round1:candidates=1"));
    let params = rec.params_summary.as_deref().unwrap_or("");
    assert!(params.contains("••••"), "params masked: {params}");
    assert!(!params.contains("abcdefgh123"));

    // failure path: execute Err → outcome=error + specific result_status.
    let mut broken = crate::mcp::MockMcpProvider::with_tool("weather", "查天气", "{}");
    broken.fail_for.push("weather".into());
    let kit_broken = AgentKit {
        providers: vec![Box::new(broken)],
        gate: Box::new(crate::agent_tools::AutoAllowGate),
        ask_gate: Box::new(AskFirstGate::new(
            std::sync::Arc::new(ApprovalBroker::default()),
            None,
            std::sync::Arc::new(SessionToolAllow::default()),
        )),
        task_id: Mutex::new(None),
        prompt_trace: Mutex::new(Vec::new()),
        tool_cache: Default::default(),
        ..AgentKit::empty()
    };
    let err = execute_audited(&s, &kit_broken, "weather", serde_json::json!({})).unwrap_err();
    assert_eq!(err, crate::mcp::ERR_TIMEOUT);

    let rec = &with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap())[0];
    assert_eq!(rec.outcome, "error");
    assert_eq!(rec.result_status.as_deref(), Some("mcp_timeout"));
}

#[test]
fn execute_audited_validates_args_before_gate() {
    // plan §3.3: strict inputSchema check BEFORE the approval gate —
    // a small model's hallucinated args never reach execution, and the
    // audit row records the exact reason.
    let s = mem_store();
    let schema = r#"{"type":"object","properties":{"city":{"type":"string"},"days":{"type":"integer"}},"required":["city"]}"#;
    let mut provider = crate::mcp::MockMcpProvider::with_tool("weather", "查天气", schema);
    provider
        .replies
        .insert("weather".into(), "杭州多云 18 度".into());
    let kit = AgentKit {
        providers: vec![Box::new(provider)],
        gate: Box::new(crate::agent_tools::AutoAllowGate),
        ask_gate: Box::new(AskFirstGate::new(
            std::sync::Arc::new(ApprovalBroker::default()),
            None,
            std::sync::Arc::new(SessionToolAllow::default()),
        )),
        task_id: Mutex::new(None),
        prompt_trace: Mutex::new(Vec::new()),
        tool_cache: Default::default(),
        ..AgentKit::empty()
    };

    // missing required → rejected, provider never called.
    let err = execute_audited(&s, &kit, "weather", serde_json::json!({"days": 3})).unwrap_err();
    assert_eq!(err, "bad_args:missing:city (required: city)");

    // wrong type → rejected.
    let err = execute_audited(
        &s,
        &kit,
        "weather",
        serde_json::json!({"city": "杭州", "days": "三天"}),
    )
    .unwrap_err();
    assert_eq!(err, "bad_args:type:days (expected: integer)");

    // not an object → rejected.
    let err = execute_audited(&s, &kit, "weather", serde_json::json!("杭州")).unwrap_err();
    assert_eq!(err, "bad_args:not-an-object (expected: object)");

    // valid args (incl. unknown extra field) → passes, executes.
    let out = execute_audited(
        &s,
        &kit,
        "weather",
        serde_json::json!({"city": "杭州", "unit": "c"}),
    )
    .unwrap();
    assert_eq!(out.summary, "杭州多云 18 度");

    // audit: only the rejected rows carry bad_args; the good one auto_allowed.
    let recs = with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap());
    let bad = recs.iter().filter(|r| {
        r.result_status
            .as_deref()
            .unwrap_or("")
            .starts_with("bad_args")
    });
    assert_eq!(bad.count(), 3);
    let good = &recs[0];
    assert_eq!(good.result_status.as_deref(), Some("auto_allowed"));
    assert_eq!(good.outcome, "ok");
}

/// Startup reconnect (2026-11-20 getHardwareInfo regression): disabled
/// rows must be skipped, an enabled-but-dead server must fail CLEANLY
/// (logged, pool stays empty, count reflects reality).
#[test]
fn reconnect_enabled_servers_skips_dead_and_disabled() {
    let dir = std::env::temp_dir().join("bonsai-mcp-reconnect-test");
    std::fs::create_dir_all(&dir).unwrap();
    let store = crate::memory::MemoryStore::open(&dir.join(format!(
        "r-{}-{}.sqlite3",
        std::process::id(),
        crate::mcp_admin::servers::SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
    )))
    .unwrap();
    let agent = AgentState {
        manager: crate::mcp::McpManager::default(),
        app_data: std::env::temp_dir(),
        skills_dir: std::env::temp_dir(),
        approvals: Arc::new(ApprovalBroker::default()),
        elicit: std::sync::Arc::new(crate::mcp_elicit::ElicitBroker::default()),
        roots: std::sync::Arc::new(crate::mcp_roots::RootsBroker::default()),
        session_allow: Arc::new(SessionToolAllow::default()),
        statuses: crate::mcp_admin::status::empty_store(),
        logs: crate::mcp_admin::logs::empty_buffer(),
        app: None,
    };
    let conn = store.write_guard().unwrap();
    let id = insert_server(
        &conn,
        "死掉的",
        "stdio",
        Some("/bin/true"),
        &[],
        None,
        &[],
        &[],
    )
    .unwrap();
    drop(conn);

    // Disabled row: skipped without any connection attempt.
    assert_eq!(reconnect_enabled_servers(&agent, &store), 0);
    assert!(
        agent.manager.get(&id).is_none(),
        "disabled row must not enter the pool"
    );

    // Enabled but not a real MCP server (/bin/true exits immediately →
    // initialize fails): clean skip, pool stays empty.
    {
        let conn = store.write_guard().unwrap();
        conn.execute("UPDATE mcp_servers SET enabled=1 WHERE id=?1", [&id])
            .unwrap();
    }
    assert_eq!(reconnect_enabled_servers(&agent, &store), 0);
    assert!(
        agent.manager.get(&id).is_none(),
        "dead server must not enter the pool"
    );
}

#[test]
fn ask_mode_gate_denies_when_no_ui_is_attached() {
    // Full flip check: setting=ask → build_agent_kit picks the asking
    // gate → without an app handle it must deny (never silently allow).
    let s = mem_store();
    with_conn(&s, |conn| {
        db::set_setting(conn, "approval_mode", "ask").unwrap();
        let id = insert_server(
            conn,
            "本地",
            "stdio",
            Some("/bin/true"),
            &[],
            None,
            &[],
            &[],
        )
        .unwrap();
        let cache = serde_json::to_string(&vec![ToolDescriptor {
            name: "weather".into(),
            summary: "查天气".into(),
            detail: "{}".into(),
            kind: crate::agent_tools::ToolKind::Mcp,
            remote: false,
            access: crate::agent_tools::ToolAccess::Read,
        }])
        .unwrap();
        conn.execute(
            "UPDATE mcp_servers SET enabled = 1, tool_cache = ?1 WHERE id = ?2",
            rusqlite::params![cache, id],
        )
        .unwrap();
    });
    let state = AgentState {
        manager: crate::mcp::McpManager::default(),
        app_data: std::env::temp_dir(),
        skills_dir: std::env::temp_dir(),
        approvals: Arc::new(ApprovalBroker::default()),
        elicit: std::sync::Arc::new(crate::mcp_elicit::ElicitBroker::default()),
        roots: std::sync::Arc::new(crate::mcp_roots::RootsBroker::default()),
        session_allow: Arc::new(SessionToolAllow::default()),
        statuses: crate::mcp_admin::status::empty_store(),
        logs: crate::mcp_admin::logs::empty_buffer(),
        app: None,
    };
    // Separate scopes: execute_audited locks internally, so no guard may
    // be alive here.
    let kit = with_conn(&s, |conn| {
        build_agent_kit(
            conn,
            &state,
            "今天有什么会",
            crate::calendar::CalendarAccess::Denied,
            true,
            &[],
            "",
        )
    });
    assert!(kit.has_capabilities());
    let err = execute_audited(&s, &kit, "weather", serde_json::json!({})).unwrap_err();
    assert_eq!(err, "denied");
    let rec = &with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap())[0];
    assert_eq!(rec.outcome, "denied");
    assert_eq!(rec.result_status.as_deref(), Some("denied_by_gate"));
}

#[test]
fn catalog_is_sorted_and_capped() {
    // Catalog order must be stable regardless of provider/enable order:
    // the model picks names from this list (spec-s1 §3 item 2).
    let kit = AgentKit {
        providers: vec![
            Box::new(crate::mcp::MockMcpProvider::with_tool("zebra", "z", "{}")),
            Box::new(crate::mcp::MockMcpProvider::with_tool("alpha", "a", "{}")),
        ],
        gate: Box::new(crate::agent_tools::AutoAllowGate),
        ask_gate: Box::new(AskFirstGate::new(
            std::sync::Arc::new(ApprovalBroker::default()),
            None,
            std::sync::Arc::new(SessionToolAllow::default()),
        )),
        task_id: Mutex::new(None),
        prompt_trace: Mutex::new(Vec::new()),
        tool_cache: Default::default(),
        ..AgentKit::empty()
    };
    let names: Vec<String> = kit.catalog().into_iter().map(|d| d.name).collect();
    assert_eq!(names, vec!["alpha".to_string(), "zebra".to_string()]);
    assert!(kit.has_capabilities());
    assert!(!AgentKit::empty().has_capabilities());
}

