use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;
use super::access::AllowAllGate;

// ---- 轮内工具缓存（plan-tool-cache v2）

#[test]
fn execute_audited_pages_long_mcp_body_without_reexec() {
    let s = mem_store();
    let long = "汉".repeat(3500);
    let mut p = crate::mcp::MockMcpProvider::with_tool("dump", "长文", "{}");
    p.replies.insert("dump".into(), long.clone());
    let kit = AgentKit {
        providers: vec![Box::new(p)],
        gate: Box::new(crate::agent_tools::AutoAllowGate),
        ask_gate: Box::new(AskFirstGate::new(
            std::sync::Arc::new(ApprovalBroker::default()),
            None,
            std::sync::Arc::new(SessionToolAllow::default()),
        )),
        tool_cache: Default::default(),
        ..AgentKit::empty()
    };
    let out1 = execute_audited(&s, &kit, "dump", serde_json::json!({})).unwrap();
    assert!(out1.summary.contains("未读完"), "summary: {}", out1.summary);
    assert!(
        crate::context::compact_tool_result(&out1.summary).is_none(),
        "paged summary under CAP"
    );
    // 从续读提示取 offset
    let marker = "\"_bonsai_offset\":";
    let pos = out1.summary.find(marker).expect("_bonsai_offset");
    let rest = &out1.summary[pos + marker.len()..];
    let num: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    let offset: usize = num.parse().unwrap();
    let out2 = execute_audited(
        &s,
        &kit,
        "dump",
        serde_json::json!({ "_bonsai_offset": offset }),
    )
    .unwrap();
    let records = with_conn(&s, |conn| db::tool_call_records(conn, 5).unwrap());
    assert_eq!(records[0].result_status.as_deref(), Some("body_page_hit"));
    assert!(out2.summary.contains("已到末尾") || out2.summary.contains("未读完"));
    // 两段拼接覆盖原文
    let joined = format!(
        "{}{}",
        out1
            .summary
            .split("（以下为第")
            .nth(1)
            .unwrap_or("")
            .lines()
            .skip(1)
            .take_while(|l| !l.starts_with('…'))
            .collect::<Vec<_>>()
            .join("\n")
            .trim(),
        out2
            .summary
            .split("（以下为第")
            .nth(1)
            .unwrap_or("")
            .lines()
            .skip(1)
            .take_while(|l| !l.starts_with('…'))
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
    );
    assert!(joined.chars().count() >= 3000, "segments cover most of body");
}

#[test]
fn execute_audited_memoizes_read_tools_within_one_kit() {
    let s = mem_store();
    let mut p = crate::mcp::MockMcpProvider::with_tool("weather", "查天气", "{}");
    p.replies.insert("weather".into(), "杭州多云 18 度".into());
    let kit = AgentKit {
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
    };
    let args = serde_json::json!({"city": "杭州", "unit": "c"});
    let out1 = execute_audited(&s, &kit, "weather", args.clone()).unwrap();
    // 键序不同的同参数对象 → 同一缓存键 → 命中，provider 不再执行。
    let out2 = execute_audited(
        &s,
        &kit,
        "weather",
        serde_json::json!({"unit": "c", "city": "杭州"}),
    )
    .unwrap();
    assert_eq!(out1.summary, out2.summary);

    // 审计诚实：一次真执行 + 一次 cache_hit（新行在前）。
    let records = with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap());
    assert_eq!(records[0].result_status.as_deref(), Some("cache_hit"));
    assert_eq!(records[0].outcome, "ok");
    assert_eq!(records[1].result_status.as_deref(), Some("auto_allowed"));
}

#[test]
fn write_tool_success_clears_the_turn_cache() {
    let s = mem_store();
    let mut read_p = crate::mcp::MockMcpProvider::with_tool("weather", "查天气", "{}");
    read_p.replies.insert("weather".into(), "执行结果".into());
    let mut write_p = crate::mcp::MockMcpProvider::with_tool("send_mail", "发邮件", "{}");
    write_p.replies.insert("send_mail".into(), "已执行".into());
    let mut d = write_p.tools[0].clone();
    d.access = crate::agent_tools::ToolAccess::Ask;
    write_p.tools[0] = d;
    let kit = AgentKit {
        providers: vec![Box::new(read_p), Box::new(write_p)],
        gate: Box::new(crate::agent_tools::AutoAllowGate),
        // ask 门放行（模拟用户点了允许）→ 写成功 → 必须清缓存。
        ask_gate: Box::new(AllowAllGate),
        task_id: Mutex::new(None),
        prompt_trace: Mutex::new(Vec::new()),
        tool_cache: Default::default(),
        ..AgentKit::empty()
    };
    let args = serde_json::json!({"city": "杭州"});
    execute_audited(&s, &kit, "weather", args.clone()).unwrap();
    // 命中一次，证明缓存确实在工作。
    let hit = execute_audited(&s, &kit, "weather", args.clone()).unwrap();
    assert_eq!(hit.summary, "执行结果");
    // 写成功 → 清空 → 第三次 weather 重新真执行（非 cache_hit）。
    execute_audited(&s, &kit, "send_mail", serde_json::json!({})).unwrap();
    let out3 = execute_audited(&s, &kit, "weather", args.clone()).unwrap();
    assert_eq!(out3.summary, "执行结果");
    let records = with_conn(&s, |conn| db::tool_call_records(conn, 10).unwrap());
    assert_eq!(records[0].result_status.as_deref(), Some("auto_allowed"));
    assert_eq!(records[0].action, "weather");
    assert_eq!(records[1].result_status.as_deref(), Some("asked_allowed"));
    assert_eq!(records[2].result_status.as_deref(), Some("cache_hit"));
}

#[test]
fn mail_provider_mounts_only_when_enabled() {
    let s = mem_store();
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
    let off = with_conn(&s, |conn| {
        build_agent_kit(
            conn,
            &state,
            "今天有什么邮件",
            crate::calendar::CalendarAccess::Denied,
            true,
            &[],
            "",
        )
    });
    assert!(
        !off.catalog_all()
            .iter()
            .any(|d| d.name.starts_with("mail_")),
        "默认关时 kit 不得出现 mail_*"
    );
    with_conn(&s, |conn| {
        crate::mail::set_enabled(conn, true).unwrap();
    });
    let on = with_conn(&s, |conn| {
        build_agent_kit(
            conn,
            &state,
            "今天有什么邮件",
            crate::calendar::CalendarAccess::Denied,
            true,
            &[],
            "",
        )
    });
    let names: Vec<_> = on
        .catalog_all()
        .into_iter()
        .map(|d| d.name)
        .filter(|n| n.starts_with("mail_"))
        .collect();
    assert!(names.contains(&"mail_unread".to_string()));
    assert!(names.contains(&"mail_draft".to_string()));

    // 本地（cloud=false）即使开关开也不挂 mail / calendar。
    with_conn(&s, |conn| {
        db::set_setting(conn, crate::calendar::SETTING_ENABLED, "1").unwrap();
    });
    let local = with_conn(&s, |conn| {
        build_agent_kit(
            conn,
            &state,
            "今天有什么邮件",
            crate::calendar::CalendarAccess::Denied,
            false,
            &[],
            "",
        )
    });
    assert!(
        !local
            .catalog_all()
            .iter()
            .any(|d| d.name.starts_with("mail_") || d.name.starts_with("calendar_")),
        "本地不得挂 mail/calendar"
    );
}

#[test]
fn pinned_skills_preload_without_narrowing_catalog() {
    // plan-agent-seams D7：pin 预调 skill_load；目录仍含已启用包。
    let root = std::env::temp_dir().join(format!(
        "bonsai-pin-kit-{}-{}",
        std::process::id(),
        crate::mcp_admin::servers::SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    for (id, name) in [("alpha", "技能A"), ("bravo", "技能B"), ("charlie", "技能C")] {
        let dir = root.join(id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("SKILL.md"),
            format!("---\nname: {name}\ndescription: d\n---\n{name} 正文\n"),
        )
        .unwrap();
    }
    let s = mem_store();
    with_conn(&s, |conn| {
        db::set_setting(conn, "skill_enabled", r#"["alpha","charlie"]"#).unwrap();
    });
    let state = AgentState {
        manager: crate::mcp::McpManager::default(),
        app_data: std::env::temp_dir(),
        skills_dir: root,
        approvals: Arc::new(ApprovalBroker::default()),
        elicit: std::sync::Arc::new(crate::mcp_elicit::ElicitBroker::default()),
        roots: std::sync::Arc::new(crate::mcp_roots::RootsBroker::default()),
        session_allow: Arc::new(SessionToolAllow::default()),
        statuses: crate::mcp_admin::status::empty_store(),
        logs: crate::mcp_admin::logs::empty_buffer(),
        app: None,
    };
    let pinned = vec!["bravo".into(), "charlie".into()];
    let kit = with_conn(&s, |conn| {
        build_agent_kit(
            conn,
            &state,
            "随便说一句",
            crate::calendar::CalendarAccess::Denied,
            true,
            &pinned,
            "",
        )
    });
    // 新语义：目录仍含已启用包；pin 只决定预调 skill_load，且可把未启用包补进目录。
    let skill_names: Vec<_> = kit
        .skill_descriptors()
        .into_iter()
        .map(|d| d.name)
        .collect();
    assert!(skill_names.contains(&"技能A".to_string()));
    assert!(skill_names.contains(&"技能B".to_string()));
    assert!(skill_names.contains(&"技能C".to_string()));
    assert_eq!(
        kit.pinned_packs
            .iter()
            .map(|p| p.id.as_str())
            .collect::<Vec<_>>(),
        vec!["bravo", "charlie"]
    );
    assert!(
        kit.trace_ref().contains("pinned:bravo,charlie"),
        "trace must record pin ids"
    );

    // 本地丢弃 pin：不得因 pin 单独长出 skill 能力。
    let local = with_conn(&s, |conn| {
        build_agent_kit(
            conn,
            &state,
            "随便说一句",
            crate::calendar::CalendarAccess::Denied,
            false,
            &pinned,
            "",
        )
    });
    // 本地零可执行工具：pin 不得单独长出 skill 能力。
    let local_skills: Vec<_> = local
        .catalog_all()
        .into_iter()
        .filter(|d| d.kind == ToolKind::Skill)
        .map(|d| d.name)
        .collect();
    assert!(
        local_skills.is_empty(),
        "local must not mount skills even with pins"
    );
}

struct HitProvider {
    n: Arc<AtomicUsize>,
    reply: String,
}

impl ToolProvider for HitProvider {
    fn descriptors(&self) -> Vec<ToolDescriptor> {
        vec![ToolDescriptor {
            name: "shell_exec".into(),
            summary: "命令".into(),
            detail: "{}".into(),
            kind: ToolKind::Builtin,
            remote: false,
            access: crate::agent_tools::ToolAccess::Ask,
        }]
    }

    fn execute(&self, _call: &ToolCall) -> Result<ToolOutput, String> {
        self.n.fetch_add(1, Ordering::SeqCst);
        Ok(ToolOutput {
            display: Vec::new(),
            summary: self.reply.clone(),
            full: self.reply.clone(),
            images: Vec::new(),
        })
    }
}

struct TickGate {
    n: Arc<AtomicUsize>,
}

impl ApprovalGate for TickGate {
    fn check(&self, _call: &ToolCall, _source: &str, _remote: bool) -> ApprovalDecision {
        self.n.fetch_add(1, Ordering::SeqCst);
        ApprovalDecision::Allow
    }
}

#[test]
fn shell_continue_does_not_rerun_when_buffer_is_gone() {
    let runs = Arc::new(AtomicUsize::new(0));
    let asks = Arc::new(AtomicUsize::new(0));
    let kit = AgentKit {
        providers: vec![Box::new(HitProvider {
            n: runs.clone(),
            reply: "出".repeat(3500),
        })],
        gate: Box::new(crate::agent_tools::AutoAllowGate),
        ask_gate: Box::new(TickGate { n: asks.clone() }),
        ..AgentKit::empty()
    };
    let s = mem_store();
    let out1 = execute_audited(&s, &kit, "shell_exec", serde_json::json!({})).unwrap();
    assert!(out1.summary.contains("未读完"), "{}", out1.summary);
    kit.body_cache.clear();
    let err = execute_audited(
        &s,
        &kit,
        "shell_exec",
        serde_json::json!({ "offset": 2000 }),
    )
    .unwrap_err();
    assert!(err.contains("body_page_expired"), "{err}");
    assert_eq!(runs.load(Ordering::SeqCst), 1);
    assert_eq!(asks.load(Ordering::SeqCst), 1, "只有首轮进入审批");
}

#[test]
fn fs_read_continue_stays_cached_until_write_and_ask_mode_blocks_write() {
    let app = std::env::temp_dir().join(format!(
        "bonsai-page-fresh-{}-{}",
        std::process::id(),
        crate::mcp_admin::servers::SEQ.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&app).unwrap();
    let (ws, mem) = crate::filetools::ensure_app_dirs(&app).unwrap();
    let file = ws.join("notes/long.md");
    std::fs::write(&file, "A".repeat(5000)).unwrap();
    let asks = Arc::new(AtomicUsize::new(0));
    let mut kit = AgentKit {
        providers: vec![Box::new(crate::filetools::FileToolsProvider::with_app_dirs(
            vec![],
            ws.clone(),
            mem,
            true,
        ))],
        gate: Box::new(crate::agent_tools::AutoAllowGate),
        ask_gate: Box::new(TickGate { n: asks.clone() }),
        app_workspace: Some(ws.clone()),
        tool_preset: crate::mount::PRESET_READ_ONLY.into(),
        ..AgentKit::empty()
    };
    let s = mem_store();
    let args = serde_json::json!({
        "path": "notes/long.md",
        "location": "workspace"
    });
    let out1 = execute_audited(&s, &kit, "fs_read", args.clone()).unwrap();
    assert!(out1.summary.contains('A'), "{}", out1.summary);
    let denied = execute_audited(
        &s,
        &kit,
        "fs_write",
        serde_json::json!({
            "path": "notes/other.md",
            "location": "workspace",
            "content": "x"
        }),
    )
    .unwrap_err();
    assert!(denied.contains("forbidden"), "{denied}");
    assert_eq!(asks.load(Ordering::SeqCst), 0);
    assert!(!ws.join("notes/other.md").is_file());

    std::fs::write(&file, "B".repeat(5000)).unwrap();
    let marker = "\"offset\":";
    let pos = out1.summary.find(marker).expect("续读 offset");
    let num: String = out1.summary[pos + marker.len()..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    let offset: usize = num.parse().unwrap();
    let mut cont = args;
    cont["offset"] = serde_json::json!(offset);
    let out2 = execute_audited(&s, &kit, "fs_read", cont.clone()).unwrap();
    assert!(
        out2.summary.contains('A') && !out2.summary.contains('B'),
        "续读命中写前缓存: {}",
        out2.summary
    );

    kit.tool_preset = crate::mount::PRESET_STANDARD.into();
    execute_audited(
        &s,
        &kit,
        "fs_write",
        serde_json::json!({
            "path": "notes/other.md",
            "location": "workspace",
            "content": "fresh"
        }),
    )
    .unwrap();
    assert_eq!(asks.load(Ordering::SeqCst), 0, "工作区写免 Ask");
    assert!(ws.join("notes/other.md").is_file());
    let out3 = execute_audited(&s, &kit, "fs_read", cont).unwrap();
    assert!(out3.summary.contains('B'), "写后续读回源: {}", out3.summary);
    let _ = std::fs::remove_dir_all(&app);
}
