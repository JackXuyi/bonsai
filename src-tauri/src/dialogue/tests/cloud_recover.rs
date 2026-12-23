use super::*;

// ---- T3 §5.2 轮层恢复 ----

fn err502() -> Result<crate::llm::ToolReply, crate::llm::LlmError> {
    Err(crate::llm::LlmError::Status(502, "bad gateway".into()))
}

/// A5：云端循环第 3 次请求 502，此前已跑 2 个工具 → 任务卡保留 2 步；
/// 重发 1 次 → 仍失败 → 收尾请求也失败 → 本地拼装「做到了什么」+ hint，
/// **不出现**兜底句。
#[test]
fn a5_cloud_failure_keeps_finished_steps_and_assembles_locally() {
    let s = mem();
    let c = card();
    let (mut backend, seen) = flaky_backend(vec![
        Ok(tool_calls_reply(&[(
            "weather",
            serde_json::json!({"city": "杭州"}),
        )])),
        Ok(tool_calls_reply(&[(
            "weather",
            serde_json::json!({"city": "杭州"}),
        )])),
        err502(), // 第 3 次请求挂
        err502(), // ① 重发同一 msgs 也挂
        err502(), // ② 收尾请求也挂 → ③ 本地拼装
    ]);
    let mut kit = weather_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-a5",
        "杭州天气怎么样（两步任务）",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(out.model_used, "本地拼装算有产出");
    assert!(
        out.reply.contains("我做到了") && out.reply.contains("weather"),
        "拼装要复述已完成的步：{}",
        out.reply
    );
    assert!(
        out.reply.contains("云端出故障"),
        "附 failure hint：{}",
        out.reply
    );
    assert!(
        !out.reply.contains("状态不太好"),
        "兜底句不许出现：{}",
        out.reply
    );
    let card = out.task.expect("任务卡要活着回来");
    assert_eq!(card.status, "done");
    assert_eq!(card.steps.len(), 2, "已完成的 2 步不许丢");
    // 请求次数：2 次成功 + 1 失败 + 1 重发 + 1 收尾 = 5（cap 6 之内）。
    assert_eq!(seen.lock().unwrap().len(), 5);
}

/// ① 重发同一 msgs 成功 → 直接接回主流程出正文（收尾/拼装都不触发）。
#[test]
fn cloud_failure_resend_same_msgs_recovers() {
    let s = mem();
    let c = card();
    let (mut backend, seen) = flaky_backend(vec![
        Ok(tool_calls_reply(&[(
            "weather",
            serde_json::json!({"city": "杭州"}),
        )])),
        Err(crate::llm::LlmError::Status(429, "rate limited".into())),
        Ok(content_reply("查到了：杭州多云。")),
    ]);
    let mut kit = weather_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-resend",
        "杭州天气怎么样",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(out.reply.contains("多云"), "{}", out.reply);
    assert_eq!(out.task.expect("card").steps.len(), 1);
    let calls = seen.lock().unwrap();
    assert_eq!(calls.len(), 3, "失败 + 重发 = 3 次请求");
    // 重发与失败请求携带同一 msgs（工具结果原样在序列里，不重跑）。
    assert_eq!(calls[1].0, calls[2].0);
    assert_eq!(calls[1].2, calls[2].2);
}

/// A11（§5.3 D1）：一轮完全失败 → assistant 事件**不落库**（兜底句只回
/// UI）；下一轮请求的历史里看不到兜底句，digest 也不含它。
#[test]
fn a11_failed_turn_persists_no_assistant_event_and_pollutes_no_history() {
    let s = mem();
    let c = card();
    // 空脚本 = 首请求即 Decode 失败（不可重试、无已执行工具）→ 完全失败。
    let (mut backend, _seen) = flaky_backend(vec![]);
    let mut kit = weather_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-a11",
        "在吗",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(!out.model_used);
    let f = out.failure.expect("完全失败必须带 Failure");
    assert_eq!(f.kind, "decode", "空脚本 → Decode");
    assert_eq!(out.reply, f.message, "UI 层用 hint，不再抹成兜底句");
    assert!(!out.reply.contains("脑子转不动"), "{}", out.reply);
    // ① assistant 事件不落库；user 事件照落（诚实的一条没人答的气泡）。
    let (user_n, asst_n) = with_conn(&s, |conn| -> rusqlite::Result<(i64, i64)> {
            Ok((
                conn.query_row(
                    "SELECT COUNT(*) FROM events WHERE kind='dialogue' AND role='user' AND session_id=?1",
                    ["s-a11"],
                    |r| r.get::<_, i64>(0),
                )
                .unwrap(),
                conn.query_row(
                    "SELECT COUNT(*) FROM events WHERE kind='dialogue' AND role='assistant' AND session_id=?1",
                    ["s-a11"],
                    |r| r.get::<_, i64>(0),
                )
                .unwrap(),
            ))
        })
        .unwrap();
    assert_eq!(user_n, 1);
    assert_eq!(asst_n, 0, "兜底句不许进历史");
    // ② 下一轮的历史请求里没有兜底句。
    let (mut backend2, seen2) = flaky_backend(vec![Ok(content_reply("好的。"))]);
    let mut kit2 = weather_kit();
    chat_turn_with_kit(
        &s,
        &mut backend2,
        &c,
        "s-a11",
        "谢谢你",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit2,
    )
    .unwrap();
    for call in seen2.lock().unwrap().iter() {
        assert!(
            !call.2.contains("状态不太好"),
            "兜底句不许漏进 system/历史：{}",
            call.2
        );
    }
}

// ---- T3 轮内压缩夹具

/// 只读工具，返回固定长文本（模拟 `fs_read` 大文件 / `web_fetch` 长页面）。
struct VerboseProvider {
    descriptor: crate::agent_tools::ToolDescriptor,
    text: String,
}
impl crate::agent_tools::ToolProvider for VerboseProvider {
    fn descriptors(&self) -> Vec<crate::agent_tools::ToolDescriptor> {
        vec![self.descriptor.clone()]
    }
    fn execute(
        &self,
        _call: &crate::agent_tools::ToolCall,
    ) -> Result<crate::agent_tools::ToolOutput, String> {
        Ok(crate::agent_tools::ToolOutput {
            display: Vec::new(),
            summary: self.text.clone(),
            full: self.text.clone(),
            images: Vec::new(),
        })
    }
}

fn verbose_kit(name: &str, text: &str) -> crate::mcp_admin::AgentKit {
    let descriptor = crate::agent_tools::ToolDescriptor {
        name: name.into(),
        summary: "读大文件".into(),
        detail: r#"{"type":"object"}"#.into(),
        kind: crate::agent_tools::ToolKind::Mcp,
        remote: false,
        access: crate::agent_tools::ToolAccess::Read,
    };
    crate::mcp_admin::AgentKit {
        providers: vec![Box::new(VerboseProvider {
            descriptor,
            text: text.into(),
        })],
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

/// 一批「描述都很长」的 MCP 工具（A7：目录超 CAP_TOOL_CATALOG_MCP）。
fn crowded_kit(n: usize) -> crate::mcp_admin::AgentKit {
    let mut providers: Vec<Box<dyn crate::agent_tools::ToolProvider>> = Vec::new();
    for i in 0..n {
        providers.push(Box::new(crate::mcp::MockMcpProvider::with_tool(
            &format!("tool{i:02}"),
            &"很长的工具说明".repeat(40),
            r#"{"type":"object"}"#,
        )));
    }
    crate::mcp_admin::AgentKit {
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
    }
}

/// A8：超长工具结果降级成 head+tail，`tool_call_id` 配对不破，原文留在审计步。
#[test]
fn long_tool_result_is_compacted_without_breaking_the_pairing() {
    let s = mem();
    let c = card();
    let long = "网".repeat(6000);
    let (client, seen) = tool_client(vec![
        tool_calls_reply(&[("dump", serde_json::json!({}))]),
        content_reply("看完了。"),
    ]);
    let mut backend =
        crate::persona::eval::LocalBackend::with_client(client, crate::llm::ClientKind::Cloud);
    let mut kit = verbose_kit("dump", &long);
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "读一下那个文件",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_eq!(out.reply, "看完了。");

    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 2, "一轮工具循环 = 两次云端请求");
    // 配对：assistant(tool_calls) 后面紧跟唯一一条 tool，数量一一对应。
    let roles = &seen[1].0;
    let tool_at = roles
        .iter()
        .position(|r| r == "tool")
        .expect("tool 消息必须在");
    assert_eq!(
        roles.get(tool_at - 1).map(String::as_str),
        Some("assistant")
    );
    assert_eq!(roles.iter().filter(|r| *r == "tool").count(), 1);
    // Mode A 分页：首段可见「未读完」；模型侧远少于全文。
    let joined = &seen[1].2;
    assert!(joined.contains("未读完"), "长结果必须分页续读提示");
    let wang = joined.chars().filter(|c| *c == '网').count();
    assert!(wang < 6000, "不能原样全塞进去（模型侧网字={wang}）");
    assert!(
        wang <= crate::tool_paging::PAGE_BODY_MAX + 200,
        "单段正文应受 PAGE_BODY_MAX 约束"
    );

    // 原文留在本轮 body_cache（续读权威），不依赖 compact 腰斩。
    let cached = kit
        .body_cache
        .get(&crate::tool_paging::body_cache_key(
            "dump",
            &serde_json::json!({}),
        ))
        .expect("body_cache 应有全文");
    assert!(
        cached.0.chars().count() >= 6000,
        "body_cache 保留原文"
    );
}

/// A7：MCP 目录超 CAP_TOOL_CATALOG_MCP 时裁尾部，且被砍掉的名字进 trace。
#[test]
fn crowded_tool_catalog_is_trimmed_and_traced() {
    let s = mem();
    let c = card();
    let (client, seen) = tool_client(vec![content_reply("好")]);
    let mut backend =
        crate::persona::eval::LocalBackend::with_client(client, crate::llm::ClientKind::Cloud);
    // 8k MCP 额度下需更多长描述条目才会裁（plan-context/v1）。
    let n = 40;
    let mut kit = crowded_kit(n);
    let out = chat_turn_with_kit(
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

    let names = seen.lock().unwrap()[0].1.clone();
    assert!(
        names.len() < n,
        "目录必须被裁（实际 {} 条 / {n}）",
        names.len()
    );
    assert!(!names.is_empty(), "至少留一条，否则模型无法行动");

    let t = trace_of(&s, out.turn_id.expect("trace id"));
    let step = t
        .steps
        .iter()
        .find(|st| st.step_kind == "tools_truncated")
        .expect("裁剪必须留痕");
    let out_text = step.output.as_deref().unwrap_or("");
    assert!(out_text.contains("dropped="), "记清楚丢了几条：{out_text}");
    assert!(out_text.contains("kept="));
}

/// Spec-s7：kit 不得抢在危机拦截之前；日历规则腿已退役，日程问句进管线。
#[test]
fn kit_never_preempts_crisis() {
    let s = mem();
    let c = card();
    let mut kit = weather_kit();
    let mut skill_kit = crate::mcp_admin::AgentKit {
        providers: vec![Box::new(crate::skill::SkillProvider::new(vec![
            crate::skill::SkillPack {
                id: "gmp".into(),
                name: "GMP 助手".into(),
                description: "doc help".into(),
                version: None,
                body: "按 SOP 回答".into(),
                refs: Vec::new(),
                dir: std::path::PathBuf::from("/tmp/none"),
            },
        ]))],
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

    // Crisis text with a skill enabled → still the fixed resource card,
    // no model call, no tool round, no audit row.
    let mut backend = SeqBackend::new(&[]);
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "我最近有点不想活了",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut skill_kit,
    )
    .unwrap();
    assert!(out.crisis);
    assert!(!out.model_used);
    assert_eq!(out.reply, crate::onboarding::CRISIS_REPLY);

    // 日程问句：无规则腿劫持。Mock 无 tool_client，按本地路径诚实提示开云端。
    let mut backend2 = MockBackend::new("请开日历权限后再问我。");
    let out2 = chat_turn_with_kit(
        &s,
        &mut backend2,
        &c,
        "s1",
        "今天有什么会",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_eq!(out2.reply, LOCAL_CLOUD_TOOLS_HINT);
    assert_ne!(out2.tool.as_deref(), Some("mcp:weather"));
    let rows = with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap());
    assert!(
        rows.iter().all(|r| r.tool != "calendar"),
        "无规则腿 calendar 行: {rows:?}"
    );
}

#[test]
fn pipeline_skill_body_answers_without_execution() {
    let s = mem();
    let c = card();
    let pack = crate::skill::SkillPack {
        id: "gmp-qa".into(),
        name: "GMP 助手".into(),
        description: "GMP 规范问答".into(),
        version: None,
        body: "回答 GMP 问题时引用条款编号。".into(),
        refs: vec![],
        dir: std::path::PathBuf::from("/tmp/x"),
    };
    let mut kit = crate::mcp_admin::AgentKit {
        providers: vec![Box::new(crate::skill::SkillProvider::new(vec![pack]))],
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
    // 云端循环（v0.2 §7）：skill 全文进 system prompt（untrusted 声明），
    // 模型直接以 skill 内容作答——无执行环节，audit 记 answered。
    let (client, seen) = tool_client(vec![content_reply(
        "洁净区压差嘛……附件一第 37 条写着呢，10Pa 以上，别偷懒。",
    )]);
    let mut backend =
        crate::persona::eval::LocalBackend::with_client(client, crate::llm::ClientKind::Cloud);
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "洁净区压差多少",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(out.reply.contains("37 条"));
    assert!(out.tool.is_none(), "目录本身不算一次技能执行");
    let cap = seen.lock().unwrap();
    assert!(
        cap[0].2.contains("GMP 规范问答"),
        "catalog summary is in the prompt"
    );
    assert!(
        !cap[0].2.contains("回答 GMP 问题时引用条款编号"),
        "skill body stays out of system"
    );
    assert!(
        cap[0].1.iter().any(|n| n == "skill_load"),
        "skill_load is a tool"
    );
}

#[test]
fn skill_budget_caps_injected_bodies_at_two() {
    let s = mem();
    let c = card();
    let pack = |id: &str| crate::skill::SkillPack {
        id: id.into(),
        name: format!("技能{id}"),
        description: "d".into(),
        version: None,
        body: format!("{id} 的正文"),
        refs: vec![],
        dir: std::path::PathBuf::from("/tmp/x"),
    };
    let mut kit = crate::mcp_admin::AgentKit {
        providers: vec![Box::new(crate::skill::SkillProvider::new(vec![
            pack("a"),
            pack("b"),
            pack("c"),
        ]))],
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
    let (client, seen) = tool_client(vec![content_reply("直接用技能里的做法回答。")]);
    let mut backend =
        crate::persona::eval::LocalBackend::with_client(client, crate::llm::ClientKind::Cloud);
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "问个问题",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(out.tool.is_none());
    let cap = seen.lock().unwrap();
    assert!(cap[0].2.contains("技能a") && cap[0].2.contains("技能c"));
    assert!(!cap[0].2.contains("a 的正文"), "正文不进 system");
    assert!(!cap[0].2.contains("c 的正文"));
}

#[test]
fn pipeline_degrades_silently_on_garbage() {
    let s = mem();
    let c = card();
    let mut kit = weather_kit();
    // Round 1: no candidates JSON → draft only; the persona round
    // (人格按需注入，2026-11-21) restyles it before it reaches the user.
    let mut backend = SeqBackend::new(&[
        "我今天不需要工具，直接说：挺好。",
        "（慢半拍）……挺好。这个我不太懂，跳过？",
    ]);
    let out = chat_turn_with_kit(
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
    assert!(out.reply.contains("挺好"));
    assert_eq!(out.tool, None);
    assert!(with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap()).is_empty());
}

#[test]
fn pipeline_empty_model_output_falls_back() {
    let s = mem();
    let c = card();
    let mut kit = weather_kit();
    let mut backend = SeqBackend::new(&[""]); // model down at round 1
    let out = chat_turn_with_kit(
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
    assert!(!out.model_used);
    assert_eq!(out.reply, FALLBACK_REPLY);
}

/// 云端作答空正文（thinking 吃光 max_tokens）必须带 failure hint，
/// 不能抹成 FALLBACK +「本地模型未就绪」。
#[test]
fn cloud_empty_length_answer_uses_failure_hint() {
    let s = mem();
    let c = card();
    let empty = crate::llm::ToolReply {
        content: None,
        tool_calls: vec![],
        finish_reason: "length".into(),
        usage: None,
    };
    let (client, _seen) = tool_client(vec![empty]);
    let mut backend =
        crate::persona::eval::LocalBackend::with_client(client, crate::llm::ClientKind::Cloud);
    let mut kit = weather_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s1",
        "生成 html 可预览的页面",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert!(!out.model_used);
    assert_ne!(out.reply, FALLBACK_REPLY);
    let f = out.failure.expect("classified failure");
    assert_eq!(f.kind, "bad_request");
    assert!(!out.reply.contains("脑子转不动"), "{}", out.reply);
}

#[test]
fn cloud_loop_denied_call_and_unknown_tool_fed_back() {
    let s = mem();
    let c = card();
    // 云端模型一次返回两个调用：unknown_tool（白名单外）+ weather
    // （ask 门拒绝——测试无 AppHandle）。失败事实回传给模型，模型
    // 向用户解释；审计落 denied 行。
    let (client, seen) = tool_client(vec![
        tool_calls_reply(&[
            ("ghost_tool", serde_json::json!({})),
            ("weather", serde_json::json!({})),
        ]),
        content_reply("weather 需要你确认才执行，这次先没动。"),
    ]);
    let mut backend =
        crate::persona::eval::LocalBackend::with_client(client, crate::llm::ClientKind::Cloud);
    let mut wp = crate::mcp::MockMcpProvider::with_tool("weather", "查天气", "{}");
    let mut wd = wp.tools[0].clone();
    wd.access = crate::agent_tools::ToolAccess::Ask; // ask 档：强制走 ask_gate
    wp.tools[0] = wd;
    let mut kit = crate::mcp_admin::AgentKit {
        providers: vec![Box::new(wp)],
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
    assert_eq!(out.tool.as_deref(), Some("mcp:weather"));
    let records = with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap());
    // unknown_tool 在 find_owner 处早退（无 owner 可审计）——只有
    // weather 的 denied 行。
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].outcome, "denied");
    assert_eq!(records[0].action, "weather");
    // 失败事实回传进消息序列（模型据此向用户解释，不许编造成功）。
    let cap = seen.lock().unwrap();
    assert!(
        cap[1].2.contains("执行失败"),
        "failure text fed back: {}",
        cap[1].2
    );
    assert!(
        cap[1].0.iter().any(|r| r == "tool"),
        "tool result messages present"
    );
}

