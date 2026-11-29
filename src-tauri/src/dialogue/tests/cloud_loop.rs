use super::*;

/// A4（T4 有界重试）：read 工具第 1 次 mcp_timeout、第 2 次成功 →
/// 步骤 attempts=2、status=done，两条审计行关联同一 task。
#[test]
fn read_step_retries_once_then_succeeds() {
    let s = mem();
    let c = card();
    let submit = tool_calls_reply(&[(
        "submit_plan",
        serde_json::json!({
            "goal": "查天气",
            "steps": [{"intent": "查天气", "tool_hint": "weather"}]
        }),
    )]);
    let mut backend = cloud_backend(vec![
        submit,
        tool_calls_reply(&[("weather", serde_json::json!({}))]),
        content_reply("查好了。"),
    ]);
    // 单步计划也命中：强 cue 输入。
    let mut kit = flaky_kit(1, "mcp_timeout");
    chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-retry",
        "帮我规划一下查天气",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    let tasks = with_conn(&s, |conn| db::task_list(conn, 5).unwrap());
    let plan = tasks[0].plan.as_ref().unwrap();
    assert_eq!(plan.steps[0].status, "done");
    assert_eq!(
        plan.steps[0].attempts, 2,
        "read 失败重试 1 次，总 attempts=2"
    );
    let audit = with_conn(&s, |conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM tool_calls WHERE task_id = ?1",
            [&tasks[0].id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
    });
    assert_eq!(audit, 2, "两次尝试各落一条审计");
}

/// T4 §5.4（放宽）：web 工具从「永不重试」改为「传输层失败重试 1 次」
/// ——mcp_timeout 归 Timeout，重试 1 次成功 → done / attempts=2。
/// （原 P2 裁决「DDG 9s 重试翻倍」被 plan-retry 推翻：传输抖动值得 1 次。）
#[test]
fn web_transport_failure_retries_once() {
    let s = mem();
    let c = card();
    let submit = tool_calls_reply(&[(
        "submit_plan",
        serde_json::json!({
            "goal": "查黄山天气",
            "steps": [{"intent": "搜一下黄山天气", "tool_hint": "web_search"}]
        }),
    )]);
    let mut backend = cloud_backend(vec![
        submit,
        tool_calls_reply(&[("web_search", serde_json::json!({"query": "黄山 天气"}))]),
        content_reply("没搜到。"),
    ]);
    let mut kit = flaky_kit_named("web_search", 1, "mcp_timeout");
    chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-web",
        "帮我规划一下查黄山天气",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    let tasks = with_conn(&s, |conn| db::task_list(conn, 5).unwrap());
    let plan = tasks[0].plan.as_ref().unwrap();
    assert_eq!(plan.steps[0].status, "done", "传输层失败重试 1 次后成功");
    assert_eq!(plan.steps[0].attempts, 2);
    let audit = with_conn(&s, |conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM tool_calls WHERE task_id = ?1",
            [&tasks[0].id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
    });
    assert_eq!(audit, 2, "两次尝试各落一条审计");
}

/// T4 §5.4（不变）：web 工具的**非传输层**失败仍不重试——bad_args 是
/// 模型臆造参数，重试一百次也一样。
#[test]
fn web_non_transport_failure_never_retries() {
    let s = mem();
    let c = card();
    let submit = tool_calls_reply(&[(
        "submit_plan",
        serde_json::json!({
            "goal": "查黄山天气",
            "steps": [{"intent": "搜一下黄山天气", "tool_hint": "web_search"}]
        }),
    )]);
    let mut backend = cloud_backend(vec![
        submit,
        tool_calls_reply(&[("web_search", serde_json::json!({"query": "黄山 天气"}))]),
        content_reply("没搜到。"),
    ]);
    let mut kit = flaky_kit_named("web_search", 1, "bad_args_query");
    chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-web2",
        "帮我规划一下查黄山天气",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    let tasks = with_conn(&s, |conn| db::task_list(conn, 5).unwrap());
    let plan = tasks[0].plan.as_ref().unwrap();
    assert_eq!(plan.steps[0].status, "failed");
    assert_eq!(plan.steps[0].attempts, 1, "语义/参数失败不重试");
}

/// A6：Write（Ask）档工具失败 → 不重试；回传给模型的文案固定含
/// 「可能已部分生效，不要重复调用」。
#[test]
fn a6_write_tool_failure_says_do_not_repeat() {
    let s = mem();
    let c = card();
    let (client, seen) = tool_client(vec![
        tool_calls_reply(&[("send_note", serde_json::json!({}))]),
        content_reply("写失败了。"),
    ]);
    let mut backend =
        crate::persona::eval::LocalBackend::with_client(client, crate::llm::ClientKind::Cloud);
    // Ask 档 + 全放行门：工具真的会执行并失败（模拟写到一半断了）。
    let mut kit = flaky_kit_named_access(
        "send_note",
        crate::agent_tools::ToolAccess::Ask,
        2,
        "mcp_unreachable",
    );
    kit.ask_gate = Box::new(AllowAllAskGate);
    chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-a6",
        "记一条笔记",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    // 单步任务（无计划轮）：审计只 1 条 = 没重试。
    let audit = with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap());
    assert_eq!(audit.len(), 1, "Write 档失败不重试：{audit:?}");
    // 第二轮请求（失败事实回传）里带副作用警告。
    let cap = seen.lock().unwrap();
    assert_eq!(cap.len(), 2);
    assert!(
        cap[1].2.contains("可能已部分生效") && cap[1].2.contains("不要重复调用"),
        "Write 档回传文案要警告副作用：{}",
        cap[1].2
    );
    // Read 档对照（同错误）：不带副作用警告。
    assert!(
        !cap[1].2.contains("denied"),
        "门禁拒绝之外的失败原文照回传：{}",
        cap[1].2
    );
}

/// A7：Read 档传输失败 → 重试 1 次；trace 有 `retry` 步，成功则 `ok`。
/// （read_step_retries_once_then_succeeds 已钉 DB 侧；这里钉 trace 步。）
#[test]
fn a7_read_transport_retry_leaves_a_trace_step() {
    let s = mem();
    let c = card();
    let mut backend = cloud_backend(vec![
        tool_calls_reply(&[("weather", serde_json::json!({}))]),
        content_reply("查好了。"),
    ]);
    let mut kit = flaky_kit(1, "mcp_timeout");
    chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-a7",
        "天气",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    let retries: Vec<(String, i64)> = with_conn(&s, |conn| -> rusqlite::Result<Vec<(String, i64)>> {
            let mut st = conn
                .prepare("SELECT outcome, COUNT(*) FROM trace_steps WHERE step_kind='retry' GROUP BY outcome")?;
            let rows = st
                .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(rows)
        })
        .unwrap();
    assert_eq!(
        retries,
        vec![("ok".to_string(), 1), ("pending".to_string(), 1)],
        "「工具重试」pending + 「工具重试成功」ok：{retries:?}"
    );
}

/// A4（不重试）：bad_args 是模型臆造参数，重试无意义 → attempts=1、
/// status=failed，只落一条审计。
#[test]
fn bad_args_never_retries() {
    let s = mem();
    let c = card();
    let submit = tool_calls_reply(&[(
        "submit_plan",
        serde_json::json!({
            "goal": "查天气",
            "steps": [{"intent": "查天气", "tool_hint": "weather"}]
        }),
    )]);
    let mut backend = cloud_backend(vec![
        submit,
        tool_calls_reply(&[("weather", serde_json::json!({}))]),
        content_reply("没查成。"),
    ]);
    let mut kit = flaky_kit(99, "bad_args:missing:city");
    chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-badargs",
        "帮我规划一下查天气",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    let tasks = with_conn(&s, |conn| db::task_list(conn, 5).unwrap());
    let plan = tasks[0].plan.as_ref().unwrap();
    assert_eq!(plan.steps[0].status, "failed");
    assert_eq!(plan.steps[0].attempts, 1, "bad_args 不重试");
}

/// A5（自然语言取消识别）：纯规则零成本，明确停止指令命中，
/// 含「别做」的正常表达不误伤。单轮架构下计划不跨轮（D7），
/// 端到端 canceled 收尾由 A7 覆盖。
#[test]
fn cancel_intent_recognizes_stops_without_false_positives() {
    for text in ["别做了", "停", "停一下", "取消", "不做了", "别做"] {
        assert!(cancel_intent(text), "应识别取消: {text}");
    }
    for text in [
        "帮我规划一下周末去哪",
        "别做了那件事吧先放着",
        "天气怎么样",
        "取消订阅功能怎么开",
    ] {
        assert!(!cancel_intent(text), "不应误伤: {text}");
    }
}

/// A5（外部取消命令）：dialogue_cancel 置位注册表 flag，幂等且可跨线程读。
#[test]
fn dialogue_cancel_sets_registered_flag() {
    let flag = crate::mcp_admin::register_cancel("s-cancel-cmd");
    assert!(!crate::mcp_admin::cancel_requested(&flag));
    crate::mcp_admin::dialogue_cancel("s-cancel-cmd".into()).unwrap();
    assert!(
        crate::mcp_admin::cancel_requested(&flag),
        "命令置位共享 flag"
    );
    // 不存在 id 幂等，不 panic。
    crate::mcp_admin::dialogue_cancel("no-such-task".into()).unwrap();
    crate::mcp_admin::unregister_cancel("s-cancel-cmd");
}

/// A7（预算护栏）：CLOUD_REQUEST_CAP=32 触顶 → cancel_reason='budget'、强制收尾有正文。
/// 无计划轮：31 次工具请求后 requests=31，下一轮 requests+1>=32 强制收尾。
#[test]
fn budget_guard_skips_remaining_with_reason() {
    let s = mem();
    let c = card();
    let mut script = Vec::new();
    for _ in 0..(CLOUD_REQUEST_CAP - 1) {
        script.push(tool_calls_reply(&[("weather", serde_json::json!({}))]));
    }
    script.push(content_reply("先到这儿。"));
    let mut backend = cloud_backend(script);
    let mut kit = replied_dual_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-budget",
        "查一下杭州天气",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(!out.reply.is_empty(), "护栏强制收尾有正文");
    let tasks = with_conn(&s, |conn| db::task_list(conn, 5).unwrap());
    assert!(!tasks.is_empty(), "至少开过任务卡");
    assert_eq!(tasks[0].cancel_reason.as_deref(), Some("budget"));
    assert_eq!(tasks[0].status, "canceled", "护栏触发 = 取消终态");
}


#[test]
fn capability_section_appears_only_when_tools_exist() {
    let s = mem();
    let c = card();
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));

    // No capabilities → env segment yes (D6), capability catalog no.
    let mut plain = SpyBackend {
        reply: "好".into(),
        seen: seen.clone(),
    };
    chat_turn(
        &s,
        &mut plain,
        &c,
        "s1",
        "在吗",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
    )
    .unwrap();
    let sys0 = seen.lock().unwrap()[0].clone();
    assert!(
        sys0.contains("# 环境（系统注入，不可变）"),
        "env always injected"
    );
    assert!(!sys0.contains("【可用能力"), "no catalog without tools");

    // 云端模式（v0.2 分流）：工具进 tools[] 参数，system prompt 不再有
    // 三级管线的 candidates 协议段。
    let client = tool_client(vec![content_reply("我不需要工具。")]);
    let mut backend = crate::persona::eval::LocalBackend::with_client(
        client.0.clone(),
        crate::llm::ClientKind::Cloud,
    );
    let mut kit = weather_kit();
    chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s2",
        "在吗",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    let calls = client.1.lock().unwrap();
    assert_eq!(calls.len(), 1, "one cloud request");
    assert!(
        calls[0].1.iter().any(|n| n == "weather"),
        "weather offered in tools[]: {:?}",
        calls[0].1
    );
    // 请求消息序列：system → user（Chat Completion 工具轮尾部结构）
    assert_eq!(calls[0].0, vec!["system".to_string(), "user".to_string()]);
    assert!(
        calls[0].2.contains("人格宪法"),
        "D6：云端循环 system 带完整人格"
    );
}

#[test]
fn cloud_tool_loop_full_chain_is_audited() {
    let s = mem();
    let c = card();
    // 云端循环：第 1 请求 → tool_calls(weather)；第 2 请求 → 最终作答。
    let mut backend = cloud_backend(vec![
        tool_calls_reply(&[("weather", serde_json::json!({"city": "杭州"}))]),
        content_reply("杭州今天多云，18 度，出门带件外套。"),
    ]);
    let mut kit = weather_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "今天杭州天气怎么样",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(out.model_used);
    assert_eq!(out.tool.as_deref(), Some("mcp:weather"));
    assert!(out.reply.contains("多云"));
    // Audit row: ok / auto_allowed with a trace reference.
    let records = with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap());
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].tool, "mcp");
    assert_eq!(records[0].result_status.as_deref(), Some("auto_allowed"));
    assert!(records[0]
        .params_summary
        .as_deref()
        .unwrap_or("")
        .contains("杭州"));
}


/// 无召回/感知信号 → kit 不挂对应工具 → 强制腿零副作用。
#[test]
fn cloud_forced_recall_skipped_without_provider() {
    let s = mem();
    let c = card();
    let mut backend = cloud_backend(vec![
        tool_calls_reply(&[("weather", serde_json::json!({"city": "杭州"}))]),
        content_reply("杭州多云。"),
    ]);
    let mut kit = weather_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "今天杭州天气怎么样",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(out.reply.contains("多云"));
    assert!(!kit.trace_ref().contains("cloud:forced-memory_search"));
    assert!(!kit.trace_ref().contains("cloud:forced-perception_search"));
    assert_eq!(out.tool.as_deref(), Some("mcp:weather"));
}

/// 强制腿执行失败 → 有 error 审计，循环仍可直答（Q3）。
#[test]
fn cloud_forced_recall_failure_continues_to_answer() {
    let s = mem();
    let c = card();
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
    let mut backend = cloud_backend(vec![content_reply("检索挂了，我先凭印象说。")]);
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "我昨天说过什么",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(out.reply.contains("检索挂了"));
    assert!(
        kit.trace_ref().contains("cloud:forced-memory_search:error"),
        "trace={}",
        kit.trace_ref()
    );
    let records = with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap());
    assert!(
        records
            .iter()
            .any(|r| r.action == "memory_search"
                && r.result_status.as_deref() != Some("auto_allowed")),
        "failed forced leg still audited: {records:?}"
    );
}

/// 强制召回后模型仍可再调其它工具（未短路整轮）。
#[test]
fn cloud_forced_recall_then_other_tool_still_runs() {
    let _g = crate::memory::clock::pinned("2026-11-20T07:00:00Z");
    let s = mem();
    with_conn(&s, |conn| {
        conn.execute(
            "INSERT INTO events (ts, kind, content, role, session_id)
                 VALUES ('2026-11-19T01:00:00+00:00', 'dialogue', '想去杭州', 'user', 's1')",
            [],
        )
        .unwrap();
    });
    let c = card();
    let mut weather =
        crate::mcp::MockMcpProvider::with_tool("weather", "查天气", r#"{"type":"object"}"#);
    weather
        .replies
        .insert("weather".into(), "杭州今天多云 18 度".into());
    let mut kit = crate::mcp_admin::AgentKit {
        providers: vec![
            Box::new(crate::memory_search::MemorySearchProvider),
            Box::new(weather),
        ],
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
    let mut backend = cloud_backend(vec![
        tool_calls_reply(&[("weather", serde_json::json!({"city": "杭州"}))]),
        content_reply("你提过想去杭州；今天那边多云 18 度。"),
    ]);
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "我说过想去哪，顺便查下杭州天气",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(
        kit.trace_ref().contains("cloud:forced-memory_search"),
        "trace={}",
        kit.trace_ref()
    );
    assert!(out.reply.contains("多云") || out.reply.contains("杭州"));
    let records = with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap());
    assert!(
        records.iter().any(|r| r.action == "memory_search"),
        "forced memory audited"
    );
    assert!(
        records.iter().any(|r| r.action == "weather"),
        "subsequent weather still ran: {records:?}"
    );
}

/// 强制召回成功时 label 优先 builtin，不被 skill 回退掩盖。
#[test]
fn cloud_forced_recall_label_beats_skill_fallback() {
    let _g = crate::memory::clock::pinned("2026-11-20T07:00:00Z");
    let s = mem();
    with_conn(&s, |conn| {
        conn.execute(
            "INSERT INTO events (ts, kind, content, role, session_id)
                 VALUES ('2026-11-18T01:00:00+00:00', 'dialogue', '说过哈哈哈', 'user', 's1')",
            [],
        )
        .unwrap();
    });
    let c = card();
    let pack = crate::skill::SkillPack {
        id: "resume".into(),
        name: "简历助手".into(),
        description: "求职".into(),
        version: None,
        body: "帮写简历。".into(),
        refs: vec![],
        dir: std::path::PathBuf::from("/tmp/x"),
    };
    let mut kit = crate::mcp_admin::AgentKit {
        providers: vec![
            Box::new(crate::memory_search::MemorySearchProvider),
            Box::new(crate::skill::SkillProvider { packs: vec![pack] }),
        ],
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
    let mut backend = cloud_backend(vec![content_reply("你说过哈哈哈。")]);
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "我是否说过奇怪的话",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_eq!(out.tool.as_deref(), Some("builtin:memory_search"));
    assert!(!out.tool.as_deref().unwrap_or("").starts_with("skill:"));
}


// 旧「5 轮即收尾」用例已失效（CLOUD_REQUEST_CAP=32）；触顶见
// `budget_guard_skips_remaining_with_reason`。

/// 任务卡外壳（v12 §8）：云端循环落 tasks 行（done + 步骤数），审计行
/// 带 task_id 关联；模型直答（未执行任何工具）不产生任务卡噪音。
#[test]
fn cloud_loop_opens_and_finishes_a_task_card() {
    let s = mem();
    let c = card();
    // 直答（tools 有但模型不调）→ 无任务行。
    let mut backend = cloud_backend(vec![content_reply("我不需要工具。")]);
    let mut kit = weather_kit();
    chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "在吗",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_eq!(
        with_conn(&s, |conn| db::task_list(conn, 5).unwrap().len()),
        0
    );

    // 一次工具调用 → tasks 行 done，tool_calls.task_id 关联。
    let mut backend = cloud_backend(vec![
        tool_calls_reply(&[("weather", serde_json::json!({"city": "杭州"}))]),
        content_reply("杭州多云。"),
    ]);
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "今天杭州天气怎么样",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    let card = out.task.expect("task card present");
    assert_eq!(card.status, "done");
    assert_eq!(card.steps.len(), 1);
    assert_eq!(card.steps[0].tool, "weather");
    let tasks = with_conn(&s, |conn| db::task_list(conn, 5).unwrap());
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].status, "done");
    assert_eq!(tasks[0].tool_calls, 1);
    assert!(tasks[0].goal.contains("杭州"));
    let audit = with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap());
    let linked = with_conn(&s, |conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM tool_calls WHERE task_id IS NOT NULL",
            [],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
    });
    assert_eq!(linked, 1, "audit row carries the task_id");
    assert_eq!(audit.len(), 1);
}

