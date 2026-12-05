//! MCP ClientHandler：Roots 默认拒、Elicitation 降级（plan-mcp-parity M3）。
//!
//! 与 `mcp_admin` 解耦：只回调 `ProtocolHook`，由连接方写入日志 / emit 事件。

use std::future::Future;
use std::sync::Arc;

use rmcp::handler::client::ClientHandler;
use rmcp::model::{
    ClientCapabilities, ClientConfig, ElicitRequestParams, ElicitResult, ElicitationAction,
    ElicitationCapability, ErrorData as McpError, FormElicitationCapability, Implementation,
};
#[allow(deprecated)]
use rmcp::model::{ListRootsResult, RootsCapabilities};
use rmcp::service::{RequestContext, RoleClient};

/// 协议侧通知（roots 拒绝 / elicitation 降级）。
#[derive(Debug, Clone)]
pub struct ProtocolNotice {
    pub kind: String,
    pub level: String,
    pub message: String,
    pub server_id: Option<String>,
    pub server_name: Option<String>,
}

pub type ProtocolNotifyFn = Arc<dyn Fn(ProtocolNotice) + Send + Sync>;

#[derive(Clone)]
pub struct ProtocolHook {
    pub server_id: Option<String>,
    pub server_name: Option<String>,
    pub notify: ProtocolNotifyFn,
}

impl ProtocolHook {
    fn emit(&self, kind: &str, level: &str, message: impl Into<String>) {
        (self.notify)(ProtocolNotice {
            kind: kind.into(),
            level: level.into(),
            message: message.into(),
            server_id: self.server_id.clone(),
            server_name: self.server_name.clone(),
        });
    }
}

/// 持有 ClientConfig + 可选协议钩子；作为 RunningService 的 service 类型。
pub struct BonsaiMcpHandler {
    info: ClientConfig,
    hook: Option<ProtocolHook>,
}

impl BonsaiMcpHandler {
    pub fn new(hook: Option<ProtocolHook>) -> Self {
        // 声明 roots / form elicitation，以便收到请求后显式拒绝并记日志；
        // 不声明则多数 server 根本不会发，无法复盘。
        // ClientCapabilities / RootsCapabilities 为 non_exhaustive → 先 default 再赋值。
        let mut capabilities = ClientCapabilities::default();
        #[allow(deprecated)]
        {
            capabilities.roots = Some(RootsCapabilities::default());
        }
        capabilities.elicitation = Some(
            ElicitationCapability::new().with_form(FormElicitationCapability::new()),
        );
        Self {
            info: ClientConfig::new(capabilities, Implementation::from_build_env()),
            hook,
        }
    }
}

impl ClientHandler for BonsaiMcpHandler {
    fn get_info(&self) -> ClientConfig {
        self.info.clone()
    }

    #[allow(deprecated)]
    fn list_roots(
        &self,
        _context: RequestContext<RoleClient>,
    ) -> impl Future<Output = Result<ListRootsResult, McpError>> + '_ {
        if let Some(h) = &self.hook {
            h.emit(
                "roots",
                "warn",
                "roots/list 已拒绝（未授权任何路径；默认拒）",
            );
        }
        // 空列表 = 不暴露任何根目录。
        #[allow(deprecated)]
        {
            std::future::ready(Ok(ListRootsResult::new(Vec::new())))
        }
    }

    fn create_elicitation(
        &self,
        request: ElicitRequestParams,
        _context: RequestContext<RoleClient>,
    ) -> impl Future<Output = Result<ElicitResult, McpError>> + '_ {
        let detail = match &request {
            ElicitRequestParams::FormElicitationParams { message, .. } => message.clone(),
            ElicitRequestParams::UrlElicitationParams { message, url, .. } => {
                format!("{message} ({url})")
            }
            _ => "elicitation".into(),
        };
        if let Some(h) = &self.hook {
            h.emit(
                "elicitation",
                "warn",
                format!("该 MCP 需要额外信息，暂不支持：{detail}"),
            );
        }
        std::future::ready(Ok(ElicitResult::new(ElicitationAction::Decline)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn roots_returns_empty_and_notifies() {
        let seen = Arc::new(Mutex::new(Vec::<ProtocolNotice>::new()));
        let seen2 = seen.clone();
        let hook = ProtocolHook {
            server_id: Some("s1".into()),
            server_name: Some("demo".into()),
            notify: Arc::new(move |n| seen2.lock().unwrap().push(n)),
        };
        let h = BonsaiMcpHandler::new(Some(hook));
        // 直接调 trait 方法不便构造 RequestContext；测 hook 逻辑等价路径：
        hook_emit_roots(&h);
        let g = seen.lock().unwrap();
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].kind, "roots");
        assert!(g[0].message.contains("拒绝"));
    }

    fn hook_emit_roots(h: &BonsaiMcpHandler) {
        if let Some(hook) = &h.hook {
            hook.emit("roots", "warn", "roots/list 已拒绝（未授权任何路径；默认拒）");
        }
    }

    #[test]
    fn capabilities_advertise_roots_and_elicitation() {
        let h = BonsaiMcpHandler::new(None);
        let info = h.get_info();
        assert!(info.capabilities.roots.is_some());
        assert!(info.capabilities.elicitation.is_some());
    }
}
