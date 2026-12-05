//! Agent managed state (MCP pool + skills dir + session allow).

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::mcp::McpManager;
use crate::mcp_elicit::ElicitBroker;
use crate::mcp_roots::RootsBroker;

use super::approval::ApprovalBroker;
use super::logs::McpLogBuffer;
use super::status::ConnStatusStore;

pub struct AgentState {
    pub manager: McpManager,
    /// Tauri `app_data_dir`（workspace / memory / skills 的父目录）。
    pub app_data: PathBuf,
    pub skills_dir: PathBuf,
    /// `approval_mode=ask` handshake slots (spec-s4). Separate from the DB
    /// on purpose: the chat turn holds the store mutex while it waits.
    pub approvals: Arc<ApprovalBroker>,
    /// Form/URL elicitation pending（plan-mcp-parity v2）；与 Ask 分离。
    pub elicit: Arc<ElicitBroker>,
    /// Roots 确认 pending（plan-mcp-parity v2 M2）。
    pub roots: Arc<RootsBroker>,
    /// 本会话「同工具批量授权」白名单（plan-chat-agent-inline v2）。
    pub session_allow: Arc<SessionToolAllow>,
    /// MCP 连接 live 状态（plan-mcp-parity M1）。
    pub statuses: Arc<ConnStatusStore>,
    /// MCP 运行日志环形缓冲（plan-mcp-parity M1）。
    pub logs: Arc<McpLogBuffer>,
    /// `None` in unit tests → ask mode denies instead of waiting forever.
    pub app: Option<tauri::AppHandle>,
}

/// 按会话记住用户点过「本会话允许此工具」的工具名；换会话清空。
#[derive(Default)]
pub struct SessionToolAllow {
    inner: Mutex<SessionAllowInner>,
}

#[derive(Default)]
struct SessionAllowInner {
    session_id: String,
    tools: HashSet<String>,
}

impl SessionToolAllow {
    fn lock(&self) -> std::sync::MutexGuard<'_, SessionAllowInner> {
        self.inner.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// 对话命令进入时绑定会话；换会话则清空白名单。
    pub fn bind_session(&self, session_id: &str) {
        let mut g = self.lock();
        if g.session_id != session_id {
            g.session_id = session_id.to_string();
            g.tools.clear();
        }
    }

    pub fn allows(&self, tool: &str) -> bool {
        self.lock().tools.contains(tool)
    }

    pub fn grant(&self, tool: &str) {
        if tool.is_empty() || tool == "shell_exec" || tool == "market_install" {
            return;
        }
        self.lock().tools.insert(tool.to_string());
    }
}
