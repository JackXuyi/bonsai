use super::*;

/// Two-provider kit: 多动作/多域信号要求 kit 有 ≥2 工具才命中（A1 正样本）。
fn dual_kit() -> crate::mcp_admin::AgentKit {
    let a = crate::mcp::MockMcpProvider::with_tool("weather", "查天气", r#"{"type":"object"}"#);
    let b = crate::mcp::MockMcpProvider::with_tool("notes", "记笔记", r#"{"type":"object"}"#);
    crate::mcp_admin::AgentKit {
        providers: vec![Box::new(a), Box::new(b)],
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

// ---- 规划入口 CI 样本（plan-planning §5.1：20 正 / 15 负） ----

#[test]
fn plan_intent_routes_twenty_positive_multistep_phrasings() {
    // 显式规划 cue / 成对序列词：单工具 kit 也命中（信号 1 与工具数无关）。
    let strong = [
        "帮我规划一下周末去哪",
        "列个步骤告诉我怎么装环境",
        "列出步骤整理下载目录",
        "分几步把这个文件弄完",
        "一步步教我配置这个东西",
        "一起做这几件事吧",
        "规划一下这周要做的事",
        "帮我分步骤处理这些文件",
    ];
    let sequenced = [
        "先查下周三日程，再整理下载目录",
        "先读第一个文件然后写摘要",
        "先查完邮件接着记到笔记里",
        "先找网页随后存成文件",
        "先打开文件，之后写个总结",
        "先写完报告再发给老板",
        "先搜资料接着整理成文",
    ];
    // plan-context/v1：两动作/两领域不再进规划（应走普通 FC）。
    let multi_signal = [
        "查一下邮件并记到备忘录",
        "把文件内容写到笔记",
        "搜索网页并保存成文档",
        "整理一下日程和会议记录",
        "打开网页然后下载文件",
    ];
    let kit = dual_kit();
    let weak = weather_kit();
    for text in strong {
        assert!(plan_intent(text, &weak), "strong cue 应命中: {text}");
    }
    for text in sequenced {
        assert!(plan_intent(text, &weak), "序列词应命中: {text}");
    }
    for text in multi_signal {
        assert!(
            !plan_intent(text, &kit),
            "多动作/多域不应再独占规划轮: {text}"
        );
    }
    assert_eq!(strong.len() + sequenced.len(), 15);
}

#[test]
fn plan_intent_never_hijacks_fifteen_single_step_phrasings() {
    let kit = dual_kit();
    let negatives = [
        "在吗",
        "今天杭州天气怎么样",
        "天气",
        "连查五次", // 单动作重复 ≠ 多动作
        "用最后一个工具",
        "我今天在用什么应用",
        "昨天说了什么",
        "问个问题",
        "洁净区压差多少",
        "讲个笑话",
        "随便聊聊",
        "你还记得我吗",   // 回忆类，非多步执行
        "帮我看一眼就好", // 单动作
        "现在几点",
        "讲讲你的想法",
    ];
    for text in negatives {
        assert!(!plan_intent(text, &kit), "单步不应触发规划: {text}");
    }
    assert_eq!(negatives.len(), 15);
}

/// submit_plan 解析：正常 2 步 / 空 steps / 超 6 步 / 空 intent 全部有界。
#[test]
fn parse_submitted_plan_validates_shape_and_cap() {
    let ok = serde_json::json!({
        "goal": "整理两个文件",
        "steps": [
            {"intent": "读第一个文件", "tool_hint": "fs_read"},
            {"intent": "写摘要"}
        ]
    });
    let plan = parse_submitted_plan(&ok).unwrap();
    assert_eq!(plan.goal, "整理两个文件");
    assert_eq!(plan.steps.len(), 2);
    assert_eq!(plan.steps[0].status, "pending");
    assert_eq!(plan.steps[1].tool_hint, "*", "缺省 tool_hint 填 *");
    assert_eq!(plan.replans, 0);

    let empty = serde_json::json!({"goal": "x", "steps": []});
    assert!(parse_submitted_plan(&empty).is_none());
    // 软顶 32：恰好 32 可解析，33 拒
    let mut at_cap = Vec::new();
    for i in 0..SOFT_PLAN_STEPS_CAP {
        at_cap.push(serde_json::json!({"intent": format!("步{i}")}));
    }
    assert_eq!(
        parse_submitted_plan(&serde_json::json!({"goal":"x","steps":at_cap.clone()}))
            .unwrap()
            .steps
            .len(),
        SOFT_PLAN_STEPS_CAP
    );
    let mut too_many = at_cap;
    too_many.push(serde_json::json!({"intent": "溢出"}));
    assert!(parse_submitted_plan(&serde_json::json!({"goal":"x","steps":too_many})).is_none());
    let blank = serde_json::json!({"goal": "x", "steps": [{"intent": "  "}]});
    assert!(parse_submitted_plan(&blank).is_none());
    assert!(
        parse_submitted_plan(&serde_json::json!({"goal":"" ,"steps":[{"intent":"a"}]})).is_none()
    );
    assert!(parse_submitted_plan(&serde_json::json!({"steps":[{"intent":"a"}]})).is_none());
}

#[test]
fn cloud_budget_hit_at_thirty_two() {
    assert!(!cloud_budget_hit(0, 0));
    assert!(!cloud_budget_hit(31, 30));
    assert!(cloud_budget_hit(32, 0), "工具 32 触顶");
    assert!(cloud_budget_hit(0, 31), "HTTP requests+1>=32 触顶");
}

/// M3：Plan 确认后升 Do，写工具进入 tool_specs。
#[test]
fn promote_plan_to_do_flips_preset_and_persists() {
    use crate::dialogue::cloud_plan::promote_plan_to_do;
    use crate::dialogue::cloud_util::tool_specs;
    use crate::mount::{PRESET_READ_ONLY, PRESET_STANDARD, RUN_DO, RUN_PLAN};

    let s = mem();
    {
        let conn = s.write_guard().unwrap();
        db::session_create(&conn, "s-plan", "p").unwrap();
        conn.execute(
            "UPDATE sessions SET run_mode = 'plan', tool_preset = 'read_only' WHERE id = 's-plan'",
            [],
        )
        .unwrap();
    }
    let mut kit = dual_kit();
    kit.session_id = "s-plan".into();
    kit.run_mode = RUN_PLAN.into();
    kit.tool_preset = PRESET_READ_ONLY.into();
    // 挂一个写工具 provider，确认 tool_specs 在 read_only 下隐藏、promote 后露出
    struct WriteProv;
    impl crate::agent_tools::ToolProvider for WriteProv {
        fn descriptors(&self) -> Vec<crate::agent_tools::ToolDescriptor> {
            vec![crate::agent_tools::ToolDescriptor {
                name: "fs_write".into(),
                summary: "写".into(),
                detail: "{}".into(),
                kind: crate::agent_tools::ToolKind::Builtin,
                access: crate::agent_tools::ToolAccess::Ask,
                remote: false,
            }]
        }
        fn execute(
            &self,
            _: &crate::agent_tools::ToolCall,
        ) -> Result<crate::agent_tools::ToolOutput, String> {
            Err("noop".into())
        }
    }
    kit.providers.push(Box::new(WriteProv));
    assert!(
        !tool_specs(&kit).iter().any(|t| t.name == "fs_write"),
        "确认前不应暴露写工具"
    );
    promote_plan_to_do(&s, &mut kit);
    assert_eq!(kit.run_mode, RUN_DO);
    assert_eq!(kit.tool_preset, PRESET_STANDARD);
    assert!(tool_specs(&kit).iter().any(|t| t.name == "fs_write"));
    let conn = s.write_guard().unwrap();
    let (mode, preset): (String, String) = conn
        .query_row(
            "SELECT run_mode, tool_preset FROM sessions WHERE id = 's-plan'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(mode, RUN_DO);
    assert_eq!(preset, PRESET_STANDARD);
}

/// D1 确认门：auto 恒放行；manual 走 ask_gate（AllowAll → 放行，无 UI → 拒绝）。
#[test]
fn plan_confirm_gate_auto_allows_manual_uses_ask_gate() {
    let plan = db::PlanJson {
        version: 1,
        goal: "g".into(),
        steps: vec![db::PlanStep {
            seq: 0,
            intent: "一步".into(),
            tool_hint: "*".into(),
            status: "pending".into(),
            attempts: 0,
            tool_call_id: None,
            idempotency_key: None,
            effect_class: None,
        }],
        replans: 0,
    };
    let mut allow_kit = dual_kit();
    allow_kit.ask_gate = Box::new(AllowAllAskGate);
    assert!(plan_confirm_gate("auto", &allow_kit, &plan));
    assert!(plan_confirm_gate("manual", &allow_kit, &plan));

    let deny_kit = dual_kit(); // AskFirstGate + 无 AppHandle → Deny
    assert!(plan_confirm_gate("auto", &deny_kit, &plan));
    assert!(!plan_confirm_gate("manual", &deny_kit, &plan));
}

/// A1/A11：多步目标命中计划轮 → tasks.plan_json 落库 + confirm_mode=auto
/// + 计划步骤数与脚本一致；第 2 轮模型开始执行真实工具，审计报告关联 task。
#[test]
fn plan_round_submits_plan_then_reuses_existing_loop() {
    let s = mem();
    let c = card();
    let submit = tool_calls_reply(&[(
        "submit_plan",
        serde_json::json!({
            "goal": "先查日程再整理目录",
            "steps": [
                {"intent": "查下周三日程", "tool_hint": "calendar"},
                {"intent": "整理下载目录", "tool_hint": "fs_list"}
            ]
        }),
    )]);
    let mut backend = cloud_backend(vec![
        submit,
        tool_calls_reply(&[("weather", serde_json::json!({"city": "杭州"}))]),
        content_reply("日程查好了，目录也整理了。"),
    ]);
    // 用有 reply 的 kit：工具成功 → 不触发重试 → 审计恰 1 条（本测试断言）。
    let mut kit = replied_dual_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-plan",
        "先查下周三日程，再整理下载目录",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();

    let tasks = with_conn(&s, |conn| db::task_list(conn, 5).unwrap());
    assert_eq!(tasks.len(), 1, "计划轮提前开卡，只有一行 task");
    let row = &tasks[0];
    assert_eq!(row.plan_mode, "planned");
    assert_eq!(row.confirm_mode, "auto", "D1 默认确认");
    let plan = row.plan.as_ref().expect("plan_json 落库");
    assert_eq!(plan.goal, "先查日程再整理目录");
    assert_eq!(plan.steps.len(), 2);
    assert!(row.cancel_reason.is_none());
    assert_eq!(out.reply, "日程查好了，目录也整理了。");
    // 真实工具审计行关联 task（复用 execute_audited，无第二执行引擎）。
    let linked = with_conn(&s, |conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM tool_calls WHERE task_id = ?1",
            [&row.id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
    });
    assert_eq!(linked, 1, "submit_plan 不落审计，只统计真实工具");
}

/// A12：manual + 无 UI ask_gate → 确认门拒绝，不落计划任务；降级普通循环仍可作答。
#[test]
fn plan_manual_mode_blocks_without_ui_approval() {
    let s = mem();
    let c = card();
    with_conn(&s, |conn| {
        db::set_setting(conn, "plan_confirm", "manual").unwrap()
    });
    let mut backend = cloud_backend(vec![
        tool_calls_reply(&[(
            "submit_plan",
            serde_json::json!({"goal": "g", "steps": [{"intent": "读文件"}]}),
        )]),
        content_reply("没有计划我也答。"),
    ]);
    let mut kit = dual_kit(); // headless AskFirst → Deny
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-plan-manual-deny",
        "先读文件然后写摘要",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_eq!(out.reply, "没有计划我也答。");
    let tasks = with_conn(&s, |conn| db::task_list(conn, 5).unwrap());
    assert!(
        tasks.iter().all(|t| t.plan_mode != "planned"),
        "拒绝确认不得落 planned 任务: {tasks:?}"
    );
}

/// A12b：manual + AllowAllAskGate → 放行并留痕 confirm_mode=manual。
#[test]
fn plan_manual_mode_runs_when_ask_gate_allows() {
    let s = mem();
    let c = card();
    with_conn(&s, |conn| {
        db::set_setting(conn, "plan_confirm", "manual").unwrap()
    });
    let mut backend = cloud_backend(vec![
        tool_calls_reply(&[(
            "submit_plan",
            serde_json::json!({"goal": "g", "steps": [{"intent": "读文件"}]}),
        )]),
        content_reply("做完了。"),
    ]);
    let mut kit = dual_kit();
    kit.ask_gate = Box::new(AllowAllAskGate);
    chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-plan-manual-allow",
        "先读文件然后写摘要",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    let tasks = with_conn(&s, |conn| db::task_list(conn, 5).unwrap());
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].confirm_mode, "manual", "留痕");
    assert_eq!(tasks[0].status, "done", "放行后正常收尾");
}

/// 续跑挂载：prepare_resume 就绪后，下一轮云端对话挂同一 task_id，跳过计划轮。
#[test]
fn resume_ready_task_mounts_on_next_cloud_turn() {
    let s = mem();
    let c = card();
    let sid = "s-resume-mount";
    let task_id = with_conn(&s, |conn| {
        let id = db::task_start_in(conn, "读再写", Some(sid)).unwrap();
        let plan = db::PlanJson {
            version: 1,
            goal: "读再写".into(),
            steps: vec![
                db::PlanStep {
                    seq: 0,
                    intent: "读文件".into(),
                    tool_hint: "fs_read".into(),
                    status: "done".into(),
                    attempts: 1,
                    tool_call_id: Some(1),
                    idempotency_key: None,
                    effect_class: Some("read".into()),
                },
                db::PlanStep {
                    seq: 1,
                    intent: "再读一次".into(),
                    tool_hint: "weather".into(),
                    status: "pending".into(),
                    attempts: 0,
                    tool_call_id: None,
                    idempotency_key: None,
                    effect_class: Some("read".into()),
                },
            ],
            replans: 0,
        };
        db::plan_put(conn, &id, &plan).unwrap();
        conn.execute(
            "UPDATE tasks SET status = 'interrupted', plan_mode = 'planned',
                    interrupt_kind = 'crash' WHERE id = ?1",
            [&id],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO tool_calls (id, ts, tool, action, outcome, task_id)
             VALUES (1, datetime('now'), 'builtin', 'fs_read', 'ok', ?1)",
            [&id],
        )
        .unwrap();
        let prep = crate::task_recovery::prepare_resume(conn, &id).unwrap();
        assert_eq!(prep.outcome, "ready");
        id
    });

    // 续跑轮：无 submit_plan；直接调工具再作答。
    let mut backend = cloud_backend(vec![
        tool_calls_reply(&[("weather", serde_json::json!({"city": "杭州"}))]),
        content_reply("续跑完成。"),
    ]);
    let mut kit = replied_dual_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        sid,
        "继续",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_eq!(out.reply, "续跑完成。");
    let tasks = with_conn(&s, |conn| db::task_list(conn, 5).unwrap());
    assert_eq!(tasks.len(), 1, "不得新开任务卡");
    assert_eq!(tasks[0].id, task_id);
    let linked = with_conn(&s, |conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM tool_calls WHERE task_id = ?1 AND id > 1",
            [&task_id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
    });
    assert!(linked >= 1, "续跑应产生新的工具审计");
}

/// A8：计划轮返回非 submit_plan（模型没提交）→ 降级为无计划循环，
/// 用户无感（最终回复照常），tasks 行仍惰性开卡（本例模型直答 → 无 task）。
#[test]
fn plan_round_degrades_when_model_does_not_submit() {
    let s = mem();
    let c = card();
    // 第 1 次请求（计划轮）模型直接给了正文而非 submit_plan；
    // 降级后主循环第 2 次请求再作答。
    let mut backend = cloud_backend(vec![
        content_reply("我直接说吧。"),
        content_reply("这是最终答复。"),
    ]);
    let mut kit = dual_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-degrade",
        "先读文件然后写摘要",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    assert_eq!(out.reply, "这是最终答复。");
    let tasks = with_conn(&s, |conn| db::task_list(conn, 5).unwrap());
    assert!(tasks.is_empty(), "降级路径不产生 plan 任务行");
}

/// A3/A10（T3 状态桥）：计划内步骤执行后写 done + attempts + 真实审计行 id；
/// 计划外工具追加一条 status=done 的步骤，行数与审计一致，无凭空步骤。
#[test]
fn plan_step_bridge_marks_done_and_appends_out_of_plan_step() {
    let s = mem();
    let c = card();
    let submit = tool_calls_reply(&[(
        "submit_plan",
        serde_json::json!({
            "goal": "查天气记笔记",
            "steps": [
                {"intent": "查杭州天气", "tool_hint": "weather"},
                {"intent": "记笔记", "tool_hint": "notes"}
            ]
        }),
    )]);
    // 计划轮 → 执行 weather（计划内，序号 0）→ notes（计划内，序号 1）
    // → 再来一次 notes（计划外，超出 2 步）→ 最终作答。
    let mut backend = cloud_backend(vec![
        submit,
        tool_calls_reply(&[("weather", serde_json::json!({}))]),
        tool_calls_reply(&[("notes", serde_json::json!({}))]),
        tool_calls_reply(&[("notes", serde_json::json!({}))]),
        content_reply("都办好了。"),
    ]);
    let mut kit = replied_dual_kit();
    let out = chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-bridge",
        "先查下周三日程，再整理下载目录",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();

    let tasks = with_conn(&s, |conn| db::task_list(conn, 5).unwrap());
    let row = &tasks[0];
    let plan = row.plan.as_ref().expect("plan_json 落库");
    // 计划内两步：done / attempts=1 / tool_call_id 关联真实审计行。
    assert_eq!(plan.steps.len(), 3, "计划外 notes 追加成第 3 步");
    assert_eq!(plan.steps[0].status, "done");
    assert_eq!(plan.steps[1].status, "done");
    assert_eq!(plan.steps[0].attempts, 1);
    let id0 = plan.steps[0].tool_call_id.expect("步 0 关联审计行");
    let id1 = plan.steps[1].tool_call_id.expect("步 1 关联审计行");
    assert!(id1 > id0, "审计行 id 按执行序递增");
    // 计划外步骤：tool_hint=*、status=done、seq 为列表位置。
    let extra = &plan.steps[2];
    assert_eq!(extra.tool_hint, "*");
    assert_eq!(extra.status, "done");
    assert_eq!(extra.seq, 2);
    assert!(extra.tool_call_id.is_some(), "计划外步骤也关联真实审计行");
    // 行数与审计一致：3 步 = 3 条真实工具审计（submit_plan 不落审计）。
    let audit_count = with_conn(&s, |conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM tool_calls WHERE task_id = ?1",
            [&row.id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
    });
    assert_eq!(audit_count, 3, "计划/审计一一对应，无凭空步骤");

    // A8/A10（T5 trace 可读化）：turn trace 含 plan_submit + 每条 step_state，
    // step_state.output 是结构化 JSON，tool_call_id 指向真实审计行。
    let turn = with_conn(&s, |conn| {
        db::turn_trace_get(conn, out.turn_id.expect("turn id")).unwrap()
    })
    .expect("trace exists");
    assert!(
        turn.steps.iter().any(|st| st.step_kind == "plan_submit"),
        "规划轮留 trace step（A8）"
    );
    let state_steps: Vec<_> = turn
        .steps
        .iter()
        .filter(|st| st.step_kind == "step_state")
        .collect();
    assert_eq!(state_steps.len(), 3, "每步执行各记一条 step_state");
    for st in &state_steps {
        let j: serde_json::Value =
            serde_json::from_str(st.output.as_deref().expect("step_state 有 output")).unwrap();
        let tid = j["tool_call_id"].as_i64().expect("tool_call_id 字段");
        assert!(tid > 0, "step_state 关联真实审计行 id");
    }
}

/// A3（T3 状态桥）：denied 步骤标 skipped，且没有审计行误关联。
#[test]
fn plan_step_bridge_marks_denied_as_skipped() {
    let s = mem();
    let c = card();
    let submit = tool_calls_reply(&[(
        "submit_plan",
        serde_json::json!({
            "goal": "查天气",
            "steps": [{"intent": "查天气", "tool_hint": "weather"}]
        }),
    )]);
    // Ask 档工具 + 无 UI 的 ask_gate → gate 直接 Deny → 审计行落
    // denied（有 id），状态桥标 skipped。
    let mut p = crate::mcp::MockMcpProvider::with_tool("weather", "查天气", r#"{"type":"object"}"#);
    p.replies
        .insert("weather".into(), "杭州今天多云 18 度".into());
    // with_tool 硬编码 Read 档；手动改写为 Ask 让它走 ask_gate。
    p.tools[0].access = crate::agent_tools::ToolAccess::Ask;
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
    let mut backend = cloud_backend(vec![
        submit,
        tool_calls_reply(&[("weather", serde_json::json!({}))]),
        content_reply("没查成。"),
    ]);
    chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-bridge-deny",
        "帮我规划一下查天气",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    let tasks = with_conn(&s, |conn| db::task_list(conn, 5).unwrap());
    let plan = tasks[0].plan.as_ref().unwrap();
    assert_eq!(plan.steps[0].status, "skipped", "denied → skipped");
    assert_eq!(plan.steps[0].attempts, 1);
}


/// A2 协议层：单步任务零计划轮——第一次请求 tools[] 不含 submit_plan，
/// 且请求数恰为 1（无额外 HTTP）。
#[test]
fn single_step_never_calls_plan_round() {
    let s = mem();
    let c = card();
    let (client, seen) = tool_client(vec![content_reply("直接答。")]);
    let mut backend =
        crate::persona::eval::LocalBackend::with_client(client, crate::llm::ClientKind::Cloud);
    let mut kit = weather_kit();
    chat_turn_with_kit(
        &s,
        &mut backend,
        &c,
        "s-single",
        "在吗",
        10,
        false,
        crate::calendar::CalendarAccess::Denied,
        &mut kit,
    )
    .unwrap();
    let calls = seen.lock().unwrap();
    assert_eq!(calls.len(), 1, "单步任务零额外请求");
    assert!(!calls[0].1.iter().any(|n| n == "submit_plan"));
}

