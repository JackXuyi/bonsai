//! Shared fixtures/helpers for dialogue tests.
use super::*;

// ---- agent pipeline (spec-s3)

/// Call-order backend: pops one scripted reply per call.
pub(super) struct SeqBackend {
    script: std::collections::VecDeque<String>,
}
impl SeqBackend {
    pub(super) fn new(replies: &[&str]) -> Self {
        SeqBackend {
            script: replies.iter().map(|s| s.to_string()).collect(),
        }
    }
}
impl DialogueBackend for SeqBackend {
    fn reply(
        &mut self,
        _system: &str,
        _history: &[crate::persona::eval::Turn],
        _user: &str,
        _t: f64,
    ) -> String {
        self.script.pop_front().unwrap_or_default()
    }
}

pub(super) fn weather_kit() -> crate::mcp_admin::AgentKit {
    let mut p = crate::mcp::MockMcpProvider::with_tool("weather", "查天气", r#"{"type":"object"}"#);
    p.replies
        .insert("weather".into(), "杭州今天多云 18 度".into());
    crate::mcp_admin::AgentKit {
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
    }
}


/// T4 测试用 provider：前 `fail_times` 次返回超时，之后成功。
/// 用于验证 read 档有界重试（A4）。
pub(super) struct FlakyProvider {
    descriptor: crate::agent_tools::ToolDescriptor,
    calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    fail_times: usize,
    fail_kind: &'static str,
}
impl crate::agent_tools::ToolProvider for FlakyProvider {
    fn descriptors(&self) -> Vec<crate::agent_tools::ToolDescriptor> {
        vec![self.descriptor.clone()]
    }
    fn execute(
        &self,
        _call: &crate::agent_tools::ToolCall,
    ) -> Result<crate::agent_tools::ToolOutput, String> {
        let n = self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if n < self.fail_times {
            return Err(self.fail_kind.into());
        }
        Ok(crate::agent_tools::ToolOutput {
            display: Vec::new(),
            summary: "杭州今天多云 18 度".into(),
            full: "杭州今天多云 18 度".into(),
            images: Vec::new(),
        })
    }
}

/// Ask 门全放行（T4 A6：验证 Write 档真的执行并失败时的措辞）。
pub(super) struct AllowAllAskGate;
impl crate::agent_tools::ApprovalGate for AllowAllAskGate {
    fn check(
        &self,
        _c: &crate::agent_tools::ToolCall,
        _s: &str,
        _r: bool,
    ) -> crate::agent_tools::ApprovalDecision {
        crate::agent_tools::ApprovalDecision::Allow
    }
}

pub(super) fn flaky_kit(fail_times: usize, fail_kind: &'static str) -> crate::mcp_admin::AgentKit {
    flaky_kit_named("weather", fail_times, fail_kind)
}

/// 同 flaky_kit，但可指定工具名（验证「web 传输层重试」等按名分流）。
pub(super) fn flaky_kit_named(
    name: &str,
    fail_times: usize,
    fail_kind: &'static str,
) -> crate::mcp_admin::AgentKit {
    flaky_kit_named_access(
        name,
        crate::agent_tools::ToolAccess::Read,
        fail_times,
        fail_kind,
    )
}

/// 再加 access 档位（T4 §5.4：Write/Ask 档措辞与不重试验证）。
pub(super) fn flaky_kit_named_access(
    name: &str,
    access: crate::agent_tools::ToolAccess,
    fail_times: usize,
    fail_kind: &'static str,
) -> crate::mcp_admin::AgentKit {
    let descriptor = crate::agent_tools::ToolDescriptor {
        name: name.into(),
        summary: "查天气".into(),
        detail: r#"{"type":"object"}"#.into(),
        kind: crate::agent_tools::ToolKind::Mcp,
        remote: false,
        access,
    };
    let p = FlakyProvider {
        descriptor,
        calls: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        fail_times,
        fail_kind,
    };
    crate::mcp_admin::AgentKit {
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
    }
}

/// Captures the system prompt handed to the model (injection regressions).
/// T3 状态桥用 kit：双工具都有 reply，保证 execute_audited 真的落审计行。
pub(super) fn replied_dual_kit() -> crate::mcp_admin::AgentKit {
    let mut a = crate::mcp::MockMcpProvider::with_tool("weather", "查天气", r#"{"type":"object"}"#);
    a.replies
        .insert("weather".into(), "杭州今天多云 18 度".into());
    let mut b = crate::mcp::MockMcpProvider::with_tool("notes", "记笔记", r#"{"type":"object"}"#);
    b.replies.insert("notes".into(), "已记到笔记".into());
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

pub(super) struct SpyBackend {
    pub(super) reply: String,
    pub(super) seen: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}
impl DialogueBackend for SpyBackend {
    fn reply(
        &mut self,
        system: &str,
        _h: &[crate::persona::eval::Turn],
        _u: &str,
        _t: f64,
    ) -> String {
        self.seen.lock().unwrap().push(system.to_string());
        self.reply.clone()
    }
}

// ---- 云端工具循环桩（plan-task-card v0.2 §2/§4）

/// 捕获每次云端请求：(roles, tool names, joined contents)。
pub(super) type CloudCapture = std::sync::Arc<std::sync::Mutex<Vec<(Vec<String>, Vec<String>, String)>>>;

/// 按调用次序弹出预置 ToolReply 的 ChatClient 桩（&self + Mutex：
/// ChatClient 走共享 Arc）。
pub(super) struct MockToolClient {
    script: std::sync::Mutex<std::collections::VecDeque<crate::llm::ToolReply>>,
    seen: CloudCapture,
}
impl crate::llm::ChatClient for MockToolClient {
    fn chat(
        &self,
        _m: &[crate::llm::Msg],
        _t: f64,
        _to: u64,
    ) -> Result<String, crate::llm::LlmError> {
        Ok(String::new())
    }
    fn chat_stream(
        &self,
        _m: &[crate::llm::Msg],
        _t: f64,
        _to: u64,
        _d: &mut dyn FnMut(&str),
    ) -> Result<crate::llm::StreamOutcome, crate::llm::LlmError> {
        Ok(crate::llm::StreamOutcome::default())
    }
    fn is_up(&self) -> bool {
        true
    }
    fn chat_with_tools(
        &self,
        msgs: &[crate::llm::ToolMsg],
        tools: &[crate::llm::ToolSpec],
        _t: f64,
        _to: u64,
    ) -> Result<crate::llm::ToolReply, crate::llm::LlmError> {
        self.seen.lock().unwrap().push((
            msgs.iter().map(|m| m.role.clone()).collect(),
            tools.iter().map(|t| t.name.clone()).collect(),
            msgs.iter()
                .filter_map(|m| m.content.clone())
                .collect::<Vec<_>>()
                .join("\n"),
        ));
        self.script
            .lock()
            .unwrap()
            .pop_front()
            .ok_or_else(|| crate::llm::LlmError::Decode("script exhausted".into()))
    }
}

/// (client, capture) 二元组：client 给 LocalBackend，capture 供断言。
pub(super) fn tool_client(
    script: Vec<crate::llm::ToolReply>,
) -> (std::sync::Arc<MockToolClient>, CloudCapture) {
    let seen: CloudCapture = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let client = std::sync::Arc::new(MockToolClient {
        script: std::sync::Mutex::new(script.into()),
        seen: seen.clone(),
    });
    (client, seen)
}

pub(super) fn cloud_backend(script: Vec<crate::llm::ToolReply>) -> crate::persona::eval::LocalBackend {
    crate::persona::eval::LocalBackend::with_client(
        tool_client(script).0,
        crate::llm::ClientKind::Cloud,
    )
}

/// 可按脚本依次吐 Ok / Err 的客户端（T3 §5.2 轮层恢复测试用）。
pub(super) struct MockFlakyToolClient {
    script: std::sync::Mutex<
        std::collections::VecDeque<Result<crate::llm::ToolReply, crate::llm::LlmError>>,
    >,
    seen: CloudCapture,
}
impl crate::llm::ChatClient for MockFlakyToolClient {
    fn chat(
        &self,
        _m: &[crate::llm::Msg],
        _t: f64,
        _to: u64,
    ) -> Result<String, crate::llm::LlmError> {
        Ok(String::new())
    }
    fn chat_stream(
        &self,
        _m: &[crate::llm::Msg],
        _t: f64,
        _to: u64,
        _d: &mut dyn FnMut(&str),
    ) -> Result<crate::llm::StreamOutcome, crate::llm::LlmError> {
        Ok(crate::llm::StreamOutcome::default())
    }
    fn is_up(&self) -> bool {
        true
    }
    fn chat_with_tools(
        &self,
        msgs: &[crate::llm::ToolMsg],
        tools: &[crate::llm::ToolSpec],
        _t: f64,
        _to: u64,
    ) -> Result<crate::llm::ToolReply, crate::llm::LlmError> {
        self.seen.lock().unwrap().push((
            msgs.iter().map(|m| m.role.clone()).collect(),
            tools.iter().map(|t| t.name.clone()).collect(),
            msgs.iter()
                .filter_map(|m| m.content.clone())
                .collect::<Vec<_>>()
                .join("\n"),
        ));
        self.script
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| Err(crate::llm::LlmError::Decode("script exhausted".into())))
    }
}

pub(super) fn flaky_backend(
    script: Vec<Result<crate::llm::ToolReply, crate::llm::LlmError>>,
) -> (crate::persona::eval::LocalBackend, CloudCapture) {
    let seen: CloudCapture = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let client = std::sync::Arc::new(MockFlakyToolClient {
        script: std::sync::Mutex::new(script.into()),
        seen: seen.clone(),
    });
    (
        crate::persona::eval::LocalBackend::with_client(client, crate::llm::ClientKind::Cloud),
        seen,
    )
}

/// finish_reason=tool_calls 的响应（自动编 id）。
pub(super) fn tool_calls_reply(calls: &[(&str, serde_json::Value)]) -> crate::llm::ToolReply {
    crate::llm::ToolReply {
        content: None,
        finish_reason: "tool_calls".into(),
        tool_calls: calls
            .iter()
            .enumerate()
            .map(|(i, (name, args))| crate::llm::ToolCallReq {
                id: format!("call_{i}"),
                name: (*name).to_string(),
                arguments: args.clone(),
            })
            .collect(),
        usage: None,
    }
}

/// finish_reason=stop 的最终作答。
pub(super) fn content_reply(text: &str) -> crate::llm::ToolReply {
    crate::llm::ToolReply {
        content: Some(text.into()),
        finish_reason: "stop".into(),
        tool_calls: vec![],
        usage: None,
    }
}

pub(super) fn steps_of(s: &MemoryStore, turn_id: i64) -> Vec<(String, String)> {
    with_conn(s, |conn| {
        db::turn_trace_get(conn, turn_id)
            .unwrap()
            .expect("turn exists")
            .steps
            .into_iter()
            .map(|st| (st.step_kind, st.outcome.unwrap_or_default()))
            .collect()
    })
}

pub(super) fn trace_of(s: &MemoryStore, turn_id: i64) -> db::TurnTraceRow {
    with_conn(s, |conn| {
        db::turn_trace_get(conn, turn_id)
            .unwrap()
            .expect("turn exists")
    })
}
