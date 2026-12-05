use super::*;

// ---- built-in memory_search (plan-agent P3)

fn memory_kit() -> crate::mcp_admin::AgentKit {
    crate::mcp_admin::AgentKit {
        providers: vec![Box::new(crate::memory_search::MemorySearchProvider)],
        gate: Box::new(crate::agent_tools::AutoAllowGate),
        ask_gate: Box::new(crate::mcp_admin::AskFirstGate::new(
            std::sync::Arc::new(crate::mcp_admin::ApprovalBroker::default()),
            None,
            std::sync::Arc::new(crate::mcp_admin::SessionToolAllow::default()),
        )),
        task_id: std::sync::Mutex::new(None),
        prompt_trace: std::sync::Mutex::new(Vec::new()),
        ..crate::mcp_admin::AgentKit::empty()
    }
}

fn perception_kit() -> crate::mcp_admin::AgentKit {
    crate::mcp_admin::AgentKit {
        providers: vec![Box::new(crate::perception_search::PerceptionSearchProvider)],
        gate: Box::new(crate::agent_tools::AutoAllowGate),
        ask_gate: Box::new(crate::mcp_admin::AskFirstGate::new(
            std::sync::Arc::new(crate::mcp_admin::ApprovalBroker::default()),
            None,
            std::sync::Arc::new(crate::mcp_admin::SessionToolAllow::default()),
        )),
        task_id: std::sync::Mutex::new(None),
        prompt_trace: std::sync::Mutex::new(Vec::new()),
        ..crate::mcp_admin::AgentKit::empty()
    }
}

fn insert_perception(conn: &rusqlite::Connection, ts: &str, content: &str) {
    conn.execute(
        "INSERT INTO events (ts, kind, content, role, session_id)
             VALUES (?1, 'perception', ?2, NULL, NULL)",
        rusqlite::params![ts, content],
    )
    .unwrap();
}

/// 云端强制召回（plan-cloud-forced-recall v2）：引擎代调 memory_search 后
/// 模型可空 `tool_calls` 直答；label / 审计仍为 builtin。
#[test]
fn builtin_memory_search_full_chain_is_audited_and_labeled() {
    let _g = crate::memory::clock::pinned("2026-11-20T07:00:00Z");
    let s = mem();
    with_conn(&s, |conn| {
        conn.execute(
                "INSERT INTO events (ts, kind, content, role, session_id)
                 VALUES ('2026-11-18T01:00:00+00:00', 'dialogue', '聊了报销流程怎么走', 'user', 's1')",
                [],
            )
            .unwrap();
    });
    let c = card();
    let (client, seen) = tool_client(vec![content_reply(
        "18 号那天聊了报销流程怎么走，找谁审批。",
    )]);
    let mut backend =
        crate::persona::eval::LocalBackend::with_client(client, crate::llm::ClientKind::Cloud);
    let mut kit = memory_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "总结一下我18号说了啥",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(out.reply.contains("报销"));
    assert_eq!(out.tool.as_deref(), Some("builtin:memory_search"));
    assert!(
        kit.trace_ref().contains("cloud:forced-memory_search"),
        "trace={}",
        kit.trace_ref()
    );
    let cap = seen.lock().unwrap();
    // v3：资料进 user 消息，不再伪造 assistant/tool 协议对。
    assert!(
        !cap[0].0.iter().any(|r| r == "tool"),
        "强制腿不应再伪造 tool 角色: {:?}",
        cap[0].0
    );
    assert!(
        cap[0].2.contains("系统已检索") || cap[0].2.contains("untrusted"),
        "强制腿资料应在首轮 msgs: {}",
        cap[0].2
    );
    let records = with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap());
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].tool, "builtin");
    assert_eq!(records[0].action, "memory_search");
    assert_eq!(records[0].result_status.as_deref(), Some("auto_allowed"));
    assert!(records[0]
        .params_summary
        .as_deref()
        .unwrap_or("")
        .contains("18号"));
}

/// Pass-3 prompt over a JSON payload must demand interpretation, not
/// echo (2026-11-20 mem_leaks regression: summary was raw JSON, model
/// parroted it, user saw JSON in the fallback template).
#[test]
fn summary_round_prompt_demands_interpretation_for_json() {
    let p = summary_round_prompt("SYS", "mem_leaks", r#"{"below":43,"benign":115}"#);
    assert!(p.contains("JSON 数据，不是答案"));
    assert!(p.contains("解读"));
    let q = summary_round_prompt("SYS", "weather", "杭州今天多云 18 度");
    assert!(q.contains("结果摘要"));
    assert!(
        !q.contains("解读"),
        "prose summaries keep the plain instruction"
    );
}

/// Third JSON-leak guard (v0.2 本地 recall 路径沿用)：summarize 轮模型
/// 复读 JSON 的场景——流式 delta 遇 `{` 静音 + 一次散文重试。
#[test]
fn pass3_json_echo_is_muted_and_retried_as_prose() {
    let s = mem();
    let c = card();
    let mut kit = memory_kit();
    // 本地 recall 路径：唯一的模型轮是结果解读（pass-3）。
    let mut backend = SeqBackend::new(&[
        r#"{"echo": true}"#,                     // JSON 泄漏（会被静音）
        "18 号聊了报销流程，找谁审批都记着呢。", // 散文重试
    ]);
    let deltas: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    let mut emit = |d: &str| deltas.lock().unwrap().push(d.to_string());
    let mut no_task = |_v: serde_json::Value| {};
    let mut no_stats = |_v: serde_json::Value| {};
    let out = chat_turn_streaming_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "总结一下我18号说了啥",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
        &mut emit,
        &mut no_task,
        &mut no_stats,
    )
    .unwrap();
    assert_eq!(out.reply, "18 号聊了报销流程，找谁审批都记着呢。");
    assert_eq!(out.tool.as_deref(), Some("builtin:memory_search"));
    let seen = deltas.into_inner().unwrap().join("");
    assert!(
        !seen.contains('{'),
        "JSON must never reach the UI stream: {seen}"
    );
    assert!(kit.trace_ref().contains("level3:json-not-prose"));
}

/// Pass-3 echo where even the prose retry is JSON → summary template
/// fallback (never the raw JSON).
#[test]
fn pass3_json_retry_still_json_falls_back_to_summary() {
    let s = mem();
    let c = card();
    let mut kit = memory_kit();
    let mut backend = SeqBackend::new(&[
        r#"{"echo": 1}"#, // 解读轮 JSON
        r#"{"echo": 2}"#, // 重试仍 JSON → 摘要模板兜底
    ]);
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "总结一下我18号说了啥",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(
        out.reply.starts_with("（memory_search 的结果："),
        "{}",
        out.reply
    );
    assert!(!out.reply.contains("\"echo\""));
}

/// 云端模式（v0.2 §4）：工具失败不再走模板——失败事实（脱敏后）以
/// tool 消息回传，模型自行向用户解释；审计仍记失败类别。
#[test]
fn tool_failure_is_fed_back_to_the_model_and_audited() {
    let s = mem();
    let c = card();
    // MockMcpProvider::with_tool has no reply registered → execute
    // returns Err(mcp_unreachable) — the exact shape of the regression.
    let mut kit = crate::mcp_admin::AgentKit {
        providers: vec![Box::new(crate::mcp::MockMcpProvider::with_tool(
            "weather",
            "查天气",
            r#"{"type":"object"}"#,
        ))],
        gate: Box::new(crate::agent_tools::AutoAllowGate),
        ask_gate: Box::new(crate::mcp_admin::AskFirstGate::new(
            std::sync::Arc::new(crate::mcp_admin::ApprovalBroker::default()),
            None,
            std::sync::Arc::new(crate::mcp_admin::SessionToolAllow::default()),
        )),
        task_id: std::sync::Mutex::new(None),
        prompt_trace: std::sync::Mutex::new(Vec::new()),
        ..crate::mcp_admin::AgentKit::empty()
    };
    let (client, seen) = tool_client(vec![
        tool_calls_reply(&[("weather", serde_json::json!({}))]),
        content_reply("天气服务这会儿没连上，我先不瞎说了。"),
    ]);
    let mut backend =
        crate::persona::eval::LocalBackend::with_client(client, crate::llm::ClientKind::Cloud);
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "天气",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(out.reply.contains("没连上"));
    assert_eq!(out.tool.as_deref(), Some("mcp:weather"));
    // 失败事实（错误类别文本）进第二轮请求的消息序列。
    let cap = seen.lock().unwrap();
    assert!(
        cap[1].2.contains("执行失败"),
        "failure fed back: {}",
        cap[1].2
    );
    let records = with_conn(&s, |conn| db::tool_call_records(conn, 5).unwrap());
    // T4：read 档 mcp_unreachable 重试 1 次 → 2 条审计，最终失败仍回传模型。
    assert_eq!(records.len(), 2, "T4 read 失败重试一次，两条审计");
    assert_eq!(records[0].outcome, "unavailable");
    assert_eq!(records[0].result_status.as_deref(), Some("mcp_unreachable"));
}

/// 云端常挂 retrieval（plan-context/v1）；本地仍仅词表命中。强制执行仍靠 might_*。
#[test]
fn kit_gates_memory_tool_by_recall_signal() {
    let s = mem();
    let state = crate::mcp_admin::AgentState {
        manager: crate::mcp::McpManager::default(),
        app_data: std::env::temp_dir(),
        skills_dir: std::env::temp_dir(),
        approvals: std::sync::Arc::new(crate::mcp_admin::ApprovalBroker::default()),
        elicit: std::sync::Arc::new(crate::mcp_elicit::ElicitBroker::default()),
        roots: std::sync::Arc::new(crate::mcp_roots::RootsBroker::default()),
        session_allow: std::sync::Arc::new(crate::mcp_admin::SessionToolAllow::default()),
        statuses: crate::mcp_admin::status::empty_store(),
        logs: crate::mcp_admin::logs::empty_buffer(),
        app: None,
    };
    let cloud_idle = with_conn(&s, |conn| {
        crate::mcp_admin::build_agent_kit(
            conn,
            &state,
            "我今天好累",
            crate::calendar::CalendarAccess::Denied,
            true,
            &[],
            "",
        )
    });
    assert!(
        cloud_idle
            .catalog()
            .iter()
            .any(|d| d.name == "memory_search"),
        "云端闲聊也挂 memory_search"
    );
    assert!(
        cloud_idle
            .catalog()
            .iter()
            .any(|d| d.name == "perception_search"),
        "云端闲聊也挂 perception_search"
    );
    let local_idle = with_conn(&s, |conn| {
        crate::mcp_admin::build_agent_kit(
            conn,
            &state,
            "我今天好累",
            crate::calendar::CalendarAccess::Denied,
            false,
            &[],
            "",
        )
    });
    assert!(!local_idle.has_capabilities(), "本地闲聊仍零 catalog");
    let kit = with_conn(&s, |conn| {
        crate::mcp_admin::build_agent_kit(
            conn,
            &state,
            "总结一下我18号说了啥",
            crate::calendar::CalendarAccess::Denied,
            false,
            &[],
            "",
        )
    });
    assert!(kit.catalog().iter().any(|d| d.name == "memory_search"));
    // 本地：感知门独立于 recall——裸日期不挂感知。
    let kit = with_conn(&s, |conn| {
        crate::mcp_admin::build_agent_kit(
            conn,
            &state,
            "18号说了啥",
            crate::calendar::CalendarAccess::Denied,
            false,
            &[],
            "",
        )
    });
    assert!(!kit
        .catalog_all()
        .iter()
        .any(|d| d.name == "perception_search"));
    let kit = with_conn(&s, |conn| {
        crate::mcp_admin::build_agent_kit(
            conn,
            &state,
            "我今天在用什么应用",
            crate::calendar::CalendarAccess::Denied,
            false,
            &[],
            "",
        )
    });
    assert!(kit.catalog().iter().any(|d| d.name == "perception_search"));
}

/// 云端强制感知腿（plan-cloud-forced-recall v2 + perception）：引擎代调后直答。
#[test]
fn builtin_perception_search_full_chain_is_audited_and_labeled() {
    let _g = crate::memory::clock::pinned("2026-11-23T07:00:00Z"); // 本地 11-23 15:00
    let s = mem();
    with_conn(&s, |conn| {
        insert_perception(conn, "2026-11-23T01:10:00+00:00", "app: Cursor");
        insert_perception(conn, "2026-11-23T02:30:00+00:00", "app: 微信");
    });
    let c = card();
    let mut backend = cloud_backend(vec![content_reply("今天你主要在 Cursor 和微信里待着。")]);
    let mut kit = perception_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "我今天在用什么应用",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(out.reply.contains("Cursor"));
    assert_eq!(out.tool.as_deref(), Some("builtin:perception_search"));
    assert!(
        kit.trace_ref().contains("cloud:forced-perception_search"),
        "trace={}",
        kit.trace_ref()
    );
    let records = with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap());
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].tool, "builtin");
    assert_eq!(records[0].action, "perception_search");
    assert_eq!(records[0].result_status.as_deref(), Some("auto_allowed"));
    assert!(
        records[0]
            .params_summary
            .as_deref()
            .unwrap_or("")
            .contains("今天在用什么应用"),
        "forced leg uses user utterance as query"
    );
}


/// 本地模式感知路由（plan-perception-tool §5.2）：perceive 信号命中时
/// 代码层强制执行 perception_search，摘要交给人格轮措辞（同一条 pass-3）。
#[test]
fn local_perception_route_executes_perception_search_with_persona() {
    let _g = crate::memory::clock::pinned("2026-11-23T07:00:00Z"); // 本地 11-23 15:00
    let s = mem();
    with_conn(&s, |conn| {
        insert_perception(conn, "2026-11-23T01:10:00+00:00", "app: Cursor");
    });
    let c = card();
    let mut kit = perception_kit();
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut backend = SpyBackend {
        reply: "今天你一直泡在 Cursor 里写代码呢。".into(),
        seen: seen.clone(),
    };
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "今天在用什么应用",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_eq!(out.reply, "今天你一直泡在 Cursor 里写代码呢。");
    assert_eq!(out.tool.as_deref(), Some("builtin:perception_search"));
    let trace = kit.trace_ref();
    assert!(trace.contains("mode:local"), "{trace}");
    assert!(trace.contains("local:forced-perception-search"), "{trace}");
    assert!(trace.contains("level3:answered"), "{trace}");
    let prompts = seen.lock().unwrap();
    assert!(
        prompts[0].contains("人格宪法"),
        "摘要措辞轮带人格: {}",
        prompts[0]
    );
    assert!(
        prompts[0].contains("工具 perception_search 的结果"),
        "感知摘要进 prompt"
    );
    let records = with_conn(&s, |conn| db::tool_call_records(conn, 3).unwrap());
    assert_eq!(records.len(), 1, "one audited call");
    assert_eq!(records[0].action, "perception_search");

    // 非 perceive 场景（kit 无 perception_search）→ 直答，零工具审计。
    let s2 = mem();
    let mut plain = SpyBackend {
        reply: "在呢。".into(),
        seen: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
    };
    let mut wk = weather_kit();
    let out2 = chat_turn_with_kit(
        &s2,
        &mut plain,
        &c,
        "s1",
        "我今天好累",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut wk,
    )
    .unwrap();
    assert_eq!(out2.reply, "在呢。");
    assert_eq!(out2.tool, None);
    assert!(with_conn(&s2, |conn| db::tool_call_records(conn, 10).unwrap()).is_empty());
}

/// 本地模式 recall 路由（v0.2 §5，2026-11-22 用户裁决）：本地模型不做
/// 工具调用，但 recall 信号命中时**代码层**强制执行 memory_search——
/// 摘要交给人格轮措辞（人格全程在，无协议轮）。非 recall kit 不受影响。
#[test]
fn local_recall_route_executes_memory_search_with_persona() {
    let _g = crate::memory::clock::pinned("2026-11-21T07:00:00Z"); // 本地 11-21 15:00
    let s = mem();
    let c = card();
    let mut kit = memory_kit();
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut backend = SpyBackend {
        reply: "查过了：昨天你聊过水培和换水。".into(),
        seen: seen.clone(),
    };
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "昨天说了什么",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_eq!(out.reply, "查过了：昨天你聊过水培和换水。");
    assert_eq!(out.tool.as_deref(), Some("builtin:memory_search"));
    // 本地路径 traced；解读轮带完整人格（D6：无协议轮可剥离）。
    let trace = kit.trace_ref();
    assert!(trace.contains("mode:local"), "{trace}");
    assert!(trace.contains("local:forced-memory-search"), "{trace}");
    assert!(trace.contains("level3:answered"), "{trace}");
    let prompts = seen.lock().unwrap();
    assert!(
        prompts[0].contains("人格宪法"),
        "摘要措辞轮带人格: {}",
        prompts[0]
    );
    assert!(
        prompts[0].contains("工具 memory_search 的结果"),
        "检索摘要进 prompt"
    );
    // 按日期筛选（2026-11-21 裁决沿用）：参数显式带解析出的日期窗。
    let records = with_conn(&s, |conn| db::tool_call_records(conn, 3).unwrap());
    assert_eq!(records.len(), 1, "one audited call");
    let params = records[0].params_summary.as_deref().unwrap_or("");
    assert!(
        params.contains("date_from"),
        "explicit date window in params: {params}"
    );
    assert!(
        params.contains("2026-11-20"),
        "「昨天」pinned to 11-20 by the test clock: {params}"
    );

    // 非 recall 场景（kit 无 memory_search）→ 直答，零工具审计。
    let s2 = mem();
    let mut plain = SpyBackend {
        reply: "多云。".into(),
        seen: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
    };
    let mut wk = weather_kit();
    let out2 = chat_turn_with_kit(
        &s2,
        &mut plain,
        &c,
        "s1",
        "天气如何",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut wk,
    )
    .unwrap();
    assert_eq!(out2.reply, "多云。");
    assert_eq!(out2.tool, None);
    assert!(with_conn(&s2, |conn| db::tool_call_records(conn, 10).unwrap()).is_empty());
}

/// 本地 recall 的执行失败回落直答（审计行已落，不静默）。
#[test]
fn local_recall_execution_failure_falls_back_to_direct_chat() {
    let s = mem();
    let c = card();
    // MemorySearchProvider 在空库上不会失败——直接换掉 provider 让
    // execute 报错：用 fail_for 的 Mock 承载同名工具。
    let mut p =
        crate::mcp::MockMcpProvider::with_tool("memory_search", "翻记录", r#"{"type":"object"}"#);
    p.fail_for.push("memory_search".into());
    let mut kit = crate::mcp_admin::AgentKit {
        providers: vec![Box::new(p)],
        gate: Box::new(crate::agent_tools::AutoAllowGate),
        ask_gate: Box::new(crate::mcp_admin::AskFirstGate::new(
            std::sync::Arc::new(crate::mcp_admin::ApprovalBroker::default()),
            None,
            std::sync::Arc::new(crate::mcp_admin::SessionToolAllow::default()),
        )),
        task_id: std::sync::Mutex::new(None),
        prompt_trace: std::sync::Mutex::new(Vec::new()),
        ..crate::mcp_admin::AgentKit::empty()
    };
    let mut backend = SeqBackend::new(&["（检索挂了，直答兜底。）"]);
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "昨天说了什么",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_eq!(out.reply, "（检索挂了，直答兜底。）");
    assert_eq!(out.tool, None, "失败回落直答，不打工具标注");
    let records = with_conn(&s, |conn| db::tool_call_records(conn, 3).unwrap());
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].outcome, "error");
}

/// Pass-2 echo regression (2026-11-21 turn 10): the model emitted the
/// right candidates in pass 1, then repeated the SAME candidates JSON in
/// pass 2 instead of a {"tool":…} decision → prose_retry answered 「周四
/// 的事我这儿没有」 from thin air. The echo must become the decision and
/// execute, with the date window resolved server-side.

/// Screenshot regression (2026-11-20): the model answered with a raw
/// `{"candidates": …}` JSON when every name it hallucinated was dropped
/// by the whitelist. The turn must land as prose, never as JSON.

/// Second screenshot regression (2026-11-20): the model passed level-0
/// fine (all names real) but regurgitated the candidates JSON in pass 2
/// instead of a tool decision. The Err fallback must not ship JSON as
/// "prose" — re-ask and land as natural language.

/// 云端循环的白名单就是 `execute_audited` 的 find_owner（全量 catalog，
/// 无 100 截断语义）：tools[] 里哪怕被截断，模型点名的工具照样可执行。
#[test]
fn whitelist_checks_full_catalog_not_the_prompt_cap() {
    let s = mem();
    let c = card();
    let providers: Vec<Box<dyn crate::agent_tools::ToolProvider>> = (0..120)
        .map(|i| {
            let name = format!("tool{i:03}");
            Box::new(crate::mcp::MockMcpProvider {
                tools: vec![crate::agent_tools::ToolDescriptor {
                    name: name.clone(),
                    summary: "测试工具".into(),
                    detail: "{}".into(),
                    kind: crate::agent_tools::ToolKind::Mcp,
                    remote: false,
                    access: crate::agent_tools::ToolAccess::Read,
                }],
                replies: [(name, "tail tool 结果".to_string())].into_iter().collect(),
                fail_for: vec![],
            }) as Box<dyn crate::agent_tools::ToolProvider>
        })
        .collect();
    let mut kit = crate::mcp_admin::AgentKit {
        providers,
        gate: Box::new(crate::agent_tools::AutoAllowGate),
        ask_gate: Box::new(crate::mcp_admin::AskFirstGate::new(
            std::sync::Arc::new(crate::mcp_admin::ApprovalBroker::default()),
            None,
            std::sync::Arc::new(crate::mcp_admin::SessionToolAllow::default()),
        )),
        task_id: std::sync::Mutex::new(None),
        prompt_trace: std::sync::Mutex::new(Vec::new()),
        ..crate::mcp_admin::AgentKit::empty()
    };
    assert_eq!(kit.catalog().len(), 100);
    assert_eq!(kit.catalog_all().len(), 120);
    let mut backend = cloud_backend(vec![
        tool_calls_reply(&[("tool119", serde_json::json!({}))]),
        content_reply("tail tool 回答。"),
    ]);
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "用最后一个工具",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_eq!(out.reply, "tail tool 回答。");
    assert_eq!(out.tool.as_deref(), Some("mcp:tool119"));
    let records = with_conn(&s, |conn| db::tool_call_records(conn, 5).unwrap());
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].tool, "mcp");
    assert_eq!(records[0].action, "tool119");
}

