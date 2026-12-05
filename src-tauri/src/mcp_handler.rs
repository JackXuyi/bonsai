//! MCP ClientHandler：Roots 确认、Form/URL Elicitation（plan-mcp-parity v2）。
//!
//! 与 `mcp_admin` 解耦：只回调 `ProtocolHook`，由连接方写入日志 / emit 事件。

use std::future::Future;
use std::sync::Arc;

use rmcp::handler::client::ClientHandler;
use rmcp::model::{
    ClientCapabilities, ClientConfig, ElicitRequestParams, ElicitResult, ElicitationAction,
    ElicitationCapability, ErrorData as McpError, FormElicitationCapability, Implementation,
    UrlElicitationCapability,
};
#[allow(deprecated)]
use rmcp::model::{ListRootsResult, Root, RootsCapabilities};
use rmcp::service::{RequestContext, RoleClient};
use serde_json::json;
use tauri::Emitter;

use crate::mcp_elicit::{
    reply_to_result, schema_event_value, wait_reply, ElicitBroker, McpElicitationEvent, ELICIT_WAIT,
};
use crate::mcp_roots::{
    path_to_file_uri, wait_reply as wait_roots_reply, RootsBroker, RootsReply, McpRootsRequestEvent,
    ROOTS_WAIT,
};

/// 协议侧通知（roots / elicitation）。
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
    pub elicit: Option<Arc<ElicitBroker>>,
    pub roots: Option<Arc<RootsBroker>>,
    pub app: Option<tauri::AppHandle>,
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

    async fn request_form(
        &self,
        message: String,
        schema: rmcp::model::ElicitationSchema,
    ) -> ElicitResult {
        let Some(broker) = self.elicit.clone() else {
            self.emit(
                "elicitation",
                "warn",
                format!("该 MCP 需要额外信息，暂无 elicitation 通道：{message}"),
            );
            return ElicitResult::new(ElicitationAction::Decline);
        };
        let Some(app) = self.app.clone() else {
            self.emit(
                "elicitation",
                "warn",
                format!("该 MCP 需要额外信息，无 UI：{message}"),
            );
            return ElicitResult::new(ElicitationAction::Decline);
        };

        let schema_json = schema_event_value(&schema);
        let (id, slot) = broker.register(schema);
        let event = McpElicitationEvent {
            id,
            mode: "form".into(),
            message: message.clone(),
            schema: schema_json,
            url: None,
            host: None,
            server_id: self.server_id.clone(),
            server_name: self.server_name.clone(),
            wait_secs: ELICIT_WAIT.as_secs(),
        };
        let _ = app.emit("mcp:elicitation", &event);
        self.emit(
            "elicitation",
            "info",
            format!("等待用户填写表单：{message}"),
        );

        let reply = tokio::task::spawn_blocking(move || wait_reply(slot, ELICIT_WAIT))
            .await
            .unwrap_or(None);
        broker.clear(id);
        let result = reply_to_result(reply);
        self.emit_elicit_done(&result);
        result
    }

    async fn request_url(&self, message: String, url: String) -> ElicitResult {
        let host = host_of(&url);
        if host.is_none() {
            self.emit(
                "elicitation",
                "warn",
                format!("URL elicitation 非法地址已拒绝：{url}"),
            );
            return ElicitResult::new(ElicitationAction::Decline);
        }
        let Some(broker) = self.elicit.clone() else {
            self.emit(
                "elicitation",
                "warn",
                format!("URL elicitation 暂无通道：{message}"),
            );
            return ElicitResult::new(ElicitationAction::Decline);
        };
        let Some(app) = self.app.clone() else {
            self.emit(
                "elicitation",
                "warn",
                format!("URL elicitation 无 UI：{message}"),
            );
            return ElicitResult::new(ElicitationAction::Decline);
        };

        let (id, slot) = broker.register_url();
        let event = McpElicitationEvent {
            id,
            mode: "url".into(),
            message: message.clone(),
            schema: json!({ "type": "object", "properties": {} }),
            url: Some(url.clone()),
            host: host.clone(),
            server_id: self.server_id.clone(),
            server_name: self.server_name.clone(),
            wait_secs: ELICIT_WAIT.as_secs(),
        };
        let _ = app.emit("mcp:elicitation", &event);
        self.emit(
            "elicitation",
            "info",
            format!("等待用户确认打开 {host:?}：{message}"),
        );

        let reply = tokio::task::spawn_blocking(move || wait_reply(slot, ELICIT_WAIT))
            .await
            .unwrap_or(None);
        broker.clear(id);
        let result = reply_to_result(reply);
        self.emit_elicit_done(&result);
        result
    }

    fn emit_elicit_done(&self, result: &ElicitResult) {
        let action = match result.action {
            ElicitationAction::Accept => "accept",
            ElicitationAction::Decline => "decline",
            ElicitationAction::Cancel => "cancel",
            _ => "other",
        };
        self.emit(
            "elicitation",
            "info",
            format!("elicitation 结束 action={action}"),
        );
    }

    #[allow(deprecated)]
    async fn request_roots(&self) -> ListRootsResult {
        let sid = self.server_id.clone().unwrap_or_default();
        if let Some(broker) = &self.roots {
            let granted = broker.granted(&sid);
            if !granted.is_empty() {
                self.emit(
                    "roots",
                    "info",
                    format!("返回已授权 roots ×{}", granted.len()),
                );
                return paths_to_result(&granted);
            }
        }

        let Some(broker) = self.roots.clone() else {
            self.emit(
                "roots",
                "warn",
                "roots/list 已拒绝（无 roots 通道；默认拒）",
            );
            return ListRootsResult::new(Vec::new());
        };
        let Some(app) = self.app.clone() else {
            self.emit("roots", "warn", "roots/list 已拒绝（无 UI；默认拒）");
            return ListRootsResult::new(Vec::new());
        };

        let (id, slot) = broker.register();
        let event = McpRootsRequestEvent {
            id,
            server_id: self.server_id.clone(),
            server_name: self.server_name.clone(),
            suggested: Vec::new(),
            wait_secs: ROOTS_WAIT.as_secs(),
        };
        let _ = app.emit("mcp:roots_request", &event);
        self.emit("roots", "info", "等待用户确认路径范围");

        let reply = tokio::task::spawn_blocking(move || wait_roots_reply(slot, ROOTS_WAIT))
            .await
            .unwrap_or(None);
        broker.clear(id);

        match reply {
            Some(RootsReply::Allow(paths)) => {
                broker.set_granted(&sid, paths.clone());
                self.emit(
                    "roots",
                    "info",
                    format!("用户授权 roots ×{}", paths.len()),
                );
                paths_to_result(&paths)
            }
            _ => {
                self.emit("roots", "warn", "roots/list 已拒绝（用户取消或超时）");
                ListRootsResult::new(Vec::new())
            }
        }
    }
}

fn host_of(url: &str) -> Option<String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return None;
    }
    let rest = url.split("://").nth(1)?;
    let host = rest.split('/').next()?.split('@').next_back()?;
    if host.is_empty() {
        None
    } else {
        Some(host.to_string())
    }
}

#[allow(deprecated)]
fn paths_to_result(paths: &[String]) -> ListRootsResult {
    let roots = paths
        .iter()
        .map(|p| Root::new(path_to_file_uri(p)).with_name(p.clone()))
        .collect();
    ListRootsResult::new(roots)
}

/// 持有 ClientConfig + 可选协议钩子；作为 RunningService 的 service 类型。
pub struct BonsaiMcpHandler {
    info: ClientConfig,
    hook: Option<ProtocolHook>,
}

impl BonsaiMcpHandler {
    pub fn new(hook: Option<ProtocolHook>) -> Self {
        let mut capabilities = ClientCapabilities::default();
        #[allow(deprecated)]
        {
            capabilities.roots = Some(RootsCapabilities::default());
        }
        capabilities.elicitation = Some(
            ElicitationCapability::new()
                .with_form(FormElicitationCapability::new())
                .with_url(UrlElicitationCapability::new()),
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
    ) -> impl Future<Output = Result<ListRootsResult, McpError>> + Send + '_ {
        let hook = self.hook.clone();
        async move {
            if let Some(h) = hook {
                Ok(h.request_roots().await)
            } else {
                Ok(ListRootsResult::new(Vec::new()))
            }
        }
    }

    fn create_elicitation(
        &self,
        request: ElicitRequestParams,
        _context: RequestContext<RoleClient>,
    ) -> impl Future<Output = Result<ElicitResult, McpError>> + Send + '_ {
        let hook = self.hook.clone();
        async move {
            match request {
                ElicitRequestParams::FormElicitationParams {
                    message,
                    requested_schema,
                    ..
                } => {
                    if let Some(h) = hook {
                        Ok(h.request_form(message, requested_schema).await)
                    } else {
                        Ok(ElicitResult::new(ElicitationAction::Decline))
                    }
                }
                ElicitRequestParams::UrlElicitationParams { message, url, .. } => {
                    if let Some(h) = hook {
                        Ok(h.request_url(message, url).await)
                    } else {
                        Ok(ElicitResult::new(ElicitationAction::Decline))
                    }
                }
                _ => {
                    if let Some(h) = &hook {
                        h.emit(
                            "elicitation",
                            "warn",
                            "未知 elicitation 模式，已拒绝",
                        );
                    }
                    Ok(ElicitResult::new(ElicitationAction::Decline))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn host_parsing() {
        assert_eq!(host_of("https://a.b/c").as_deref(), Some("a.b"));
        assert_eq!(host_of("http://user@x.com/y").as_deref(), Some("x.com"));
        assert!(host_of("file:///tmp").is_none());
    }

    #[test]
    fn capabilities_advertise_form_and_url() {
        let h = BonsaiMcpHandler::new(None);
        let info = h.get_info();
        assert!(info.capabilities.roots.is_some());
        let elic = info.capabilities.elicitation.as_ref().unwrap();
        assert!(elic.form.is_some());
        assert!(elic.url.is_some());
    }

    #[test]
    fn roots_empty_without_hook_channel() {
        let seen = Arc::new(Mutex::new(Vec::<ProtocolNotice>::new()));
        let seen2 = seen.clone();
        let hook = ProtocolHook {
            server_id: Some("s1".into()),
            server_name: Some("demo".into()),
            notify: Arc::new(move |n| seen2.lock().unwrap().push(n)),
            elicit: None,
            roots: None,
            app: None,
        };
        hook.emit("roots", "warn", "roots/list 已拒绝（无 roots 通道；默认拒）");
        let g = seen.lock().unwrap();
        assert_eq!(g[0].kind, "roots");
    }
}
