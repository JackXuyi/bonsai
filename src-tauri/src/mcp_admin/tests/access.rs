use super::*;

// ---- 权限三档（plan-task-card v0.2 §6，roadmap G-10）

/// Always-allow gate, for the ask-branch allow-side assertion.
pub(super) struct AllowAllGate;
impl ApprovalGate for AllowAllGate {
    fn check(&self, _c: &ToolCall, _s: &str, _r: bool) -> ApprovalDecision {
        ApprovalDecision::Allow
    }
}

fn kit_with_access(name: &str, access: crate::agent_tools::ToolAccess) -> AgentKit {
    let mut p = crate::mcp::MockMcpProvider::with_tool(name, "测试工具", "{}");
    p.replies.insert(name.to_string(), "执行结果".into());
    let mut d = p.tools[0].clone();
    d.access = access;
    p.tools[0] = d;
    AgentKit {
        providers: vec![Box::new(p)],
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
    }
}

#[test]
fn forbidden_tool_never_executes_and_audits_rejection() {
    let s = crate::memory::MemoryStore::open(&std::env::temp_dir().join("mcp-admin-t3a.sqlite3"))
        .unwrap();
    let kit = kit_with_access("rm_rf", crate::agent_tools::ToolAccess::Forbidden);
    let err = execute_audited(&s, &kit, "rm_rf", serde_json::json!({})).unwrap_err();
    assert_eq!(err, "forbidden");
    // 沉默不得变成执行：审计记录拒绝，状态 forbidden_tool。
    let rec = &with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap())[0];
    assert_eq!(rec.outcome, "denied");
    assert_eq!(rec.result_status.as_deref(), Some("forbidden_tool"));
}

#[test]
fn ask_access_forces_the_ask_gate_even_in_auto_mode() {
    let s = crate::memory::MemoryStore::open(&std::env::temp_dir().join("mcp-admin-t3b.sqlite3"))
        .unwrap();
    // kit.gate 是 AutoAllowGate（approval_mode=auto 的形状），但 ask 档
    // 工具必须走 ask_gate——headless 无 AppHandle ⇒ 立即拒绝。
    let kit = kit_with_access("send_mail", crate::agent_tools::ToolAccess::Ask);
    let err = execute_audited(&s, &kit, "send_mail", serde_json::json!({})).unwrap_err();
    assert_eq!(err, "denied");
    let rec = &with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap())[0];
    assert_eq!(rec.result_status.as_deref(), Some("denied_by_gate"));

    // ask 门放行（用户点了允许）→ 执行 + asked_allowed 审计。
    let mut p = crate::mcp::MockMcpProvider::with_tool("send_mail", "测试工具", "{}");
    p.replies.insert("send_mail".into(), "已执行".into());
    let mut d = p.tools[0].clone();
    d.access = crate::agent_tools::ToolAccess::Ask;
    p.tools[0] = d;
    let kit = AgentKit {
        providers: vec![Box::new(p)],
        gate: Box::new(crate::agent_tools::AutoAllowGate),
        ask_gate: Box::new(AllowAllGate),
        task_id: Mutex::new(None),
        prompt_trace: Mutex::new(Vec::new()),
        tool_cache: Default::default(),
        ..AgentKit::empty()
    };
    let out = execute_audited(&s, &kit, "send_mail", serde_json::json!({})).unwrap();
    assert_eq!(out.summary, "已执行");
    let rec = &with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap())
        .into_iter()
        .find(|r| r.result_status.as_deref() == Some("asked_allowed"))
        .expect("asked_allowed audit row");
    assert_eq!(rec.outcome, "ok");
}

#[test]
fn access_defaults_to_read_for_legacy_caches() {
    // 旧 tool_cache 反序列化（无 access 字段）→ Read，行为零回归。
    let old: crate::agent_tools::ToolDescriptor = serde_json::from_str(
        r#"{"name":"weather","summary":"查天气","detail":"{}","kind":"mcp","remote":false}"#,
    )
    .unwrap();
    assert_eq!(old.access, crate::agent_tools::ToolAccess::Read);
    assert_eq!(old.access.as_str(), "read");
}

