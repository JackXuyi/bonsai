//! MCP form elicitation pending 表（plan-mcp-parity v2 M1）。
//!
//! Handler 挂起 → emit `mcp:elicitation` → UI 经 `mcp_elicitation_reply` 回填。
//! 与 Ask 审批（`tool:approval_required`）分离。

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use rmcp::model::{ElicitResult, ElicitationAction, ElicitationSchema};
use serde::Serialize;
use serde_json::{Map, Value};

/// 与前端倒计时对齐（秒）。
pub const ELICIT_WAIT: Duration = Duration::from_secs(120);

const SENSITIVE_SUBSTR: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "access_key",
    "private_key",
    "credit_card",
    "cvv",
    "ssn",
];

#[derive(Debug, Clone)]
pub enum ElicitReply {
    Accept(Value),
    Decline,
    Cancel,
}

#[derive(Default)]
pub struct ElicitBroker {
    inner: Mutex<BrokerInner>,
}

#[derive(Default)]
struct BrokerInner {
    seq: u64,
    pending: HashMap<u64, Pending>,
}

enum PendingKind {
    Form(ElicitationSchema),
    Url,
}

struct Pending {
    kind: PendingKind,
    slot: Slot,
}

type Slot = Arc<(Mutex<Option<ElicitReply>>, Condvar)>;

impl ElicitBroker {
    fn lock(&self) -> std::sync::MutexGuard<'_, BrokerInner> {
        self.inner.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub fn register(&self, schema: ElicitationSchema) -> (u64, Slot) {
        self.register_kind(PendingKind::Form(schema))
    }

    pub fn register_url(&self) -> (u64, Slot) {
        self.register_kind(PendingKind::Url)
    }

    fn register_kind(&self, kind: PendingKind) -> (u64, Slot) {
        let mut inner = self.lock();
        inner.seq += 1;
        let id = inner.seq;
        let slot: Slot = Arc::new((Mutex::new(None), Condvar::new()));
        inner.pending.insert(
            id,
            Pending {
                kind,
                slot: slot.clone(),
            },
        );
        (id, slot)
    }

    pub fn reply(
        &self,
        id: u64,
        action: &str,
        content: Option<Value>,
    ) -> Result<bool, String> {
        let mut inner = self.lock();
        let Some(pending) = inner.pending.get(&id) else {
            return Ok(false);
        };
        let reply = match action {
            "accept" => match &pending.kind {
                PendingKind::Form(schema) => {
                    let raw = content.unwrap_or(Value::Object(Map::new()));
                    let cleaned = validate_accept(schema, &raw)?;
                    ElicitReply::Accept(cleaned)
                }
                PendingKind::Url => {
                    // URL 模式不回传 content（协议：敏感交互在浏览器完成）。
                    ElicitReply::Accept(Value::Object(Map::new()))
                }
            },
            "decline" => ElicitReply::Decline,
            "cancel" => ElicitReply::Cancel,
            other => return Err(format!("elicitation_bad_action:{other}")),
        };
        let slot = pending.slot.clone();
        inner.pending.remove(&id);
        let (lock, cv) = &*slot;
        *lock.lock().unwrap_or_else(|p| p.into_inner()) = Some(reply);
        cv.notify_all();
        Ok(true)
    }

    pub fn clear(&self, id: u64) {
        let mut inner = self.lock();
        inner.pending.remove(&id);
    }

    #[cfg(test)]
    pub fn has_pending(&self) -> bool {
        !self.lock().pending.is_empty()
    }
}

/// 阻塞等待 UI 回执；超时 → None（调用方当作 Cancel）。
pub fn wait_reply(slot: Slot, wait: Duration) -> Option<ElicitReply> {
    let (lock, cv) = &*slot;
    let mut decided = lock.lock().unwrap_or_else(|p| p.into_inner());
    let deadline = Instant::now() + wait;
    while decided.is_none() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        let (guard, timed) = cv
            .wait_timeout(decided, left)
            .unwrap_or_else(|p| p.into_inner());
        decided = guard;
        if timed.timed_out() {
            break;
        }
    }
    decided.take()
}

pub fn reply_to_result(reply: Option<ElicitReply>) -> ElicitResult {
    match reply {
        Some(ElicitReply::Accept(content)) => {
            ElicitResult::new(ElicitationAction::Accept).with_content(content)
        }
        Some(ElicitReply::Decline) => ElicitResult::new(ElicitationAction::Decline),
        Some(ElicitReply::Cancel) | None => ElicitResult::new(ElicitationAction::Cancel),
    }
}

pub fn is_sensitive_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase().replace('-', "_");
    SENSITIVE_SUBSTR.iter().any(|k| n.contains(k))
}

/// 前端事件用 schema JSON；标注敏感字段（仍下发，UI 禁用）。
pub fn schema_event_value(schema: &ElicitationSchema) -> Value {
    let mut v = serde_json::to_value(schema).unwrap_or_else(|_| {
        serde_json::json!({ "type": "object", "properties": {} })
    });
    if let Some(props) = v.get_mut("properties").and_then(|p| p.as_object_mut()) {
        for (key, prop) in props.iter_mut() {
            let title_sensitive = prop
                .get("title")
                .and_then(|t| t.as_str())
                .map(is_sensitive_name)
                .unwrap_or(false);
            if is_sensitive_name(key) || title_sensitive {
                if let Some(obj) = prop.as_object_mut() {
                    obj.insert("sensitive".into(), Value::Bool(true));
                }
            }
        }
    }
    v
}

fn validate_accept(schema: &ElicitationSchema, raw: &Value) -> Result<Value, String> {
    let obj = raw
        .as_object()
        .ok_or_else(|| "elicitation_content_not_object".to_string())?;
    for key in obj.keys() {
        if is_sensitive_name(key) {
            return Err("elicitation_sensitive_field".into());
        }
        if let Some(prop) = schema.properties.get(key) {
            if prop_title(prop)
                .as_deref()
                .map(is_sensitive_name)
                .unwrap_or(false)
            {
                return Err("elicitation_sensitive_field".into());
            }
        }
    }
    if let Some(required) = &schema.required {
        for req in required {
            if is_sensitive_name(req) {
                return Err("elicitation_sensitive_field".into());
            }
            let missing = match obj.get(req) {
                None => true,
                Some(Value::Null) => true,
                Some(Value::String(s)) if s.is_empty() => true,
                _ => false,
            };
            if missing {
                return Err(format!("elicitation_missing_required:{req}"));
            }
        }
    }
    // 只保留 schema 声明的键，避免塞入额外字段。
    let mut out = Map::new();
    for key in schema.properties.keys() {
        if let Some(v) = obj.get(key) {
            out.insert(key.clone(), v.clone());
        }
    }
    Ok(Value::Object(out))
}

fn prop_title(prop: &rmcp::model::PrimitiveSchemaDefinition) -> Option<String> {
    let v = serde_json::to_value(prop).ok()?;
    v.get("title")
        .and_then(|t| t.as_str())
        .map(|s| s.to_string())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpElicitationEvent {
    pub id: u64,
    pub mode: String,
    pub message: String,
    pub schema: Value,
    pub url: Option<String>,
    pub host: Option<String>,
    pub server_id: Option<String>,
    pub server_name: Option<String>,
    pub wait_secs: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use rmcp::model::ElicitationSchema;

    fn email_schema() -> ElicitationSchema {
        ElicitationSchema::builder()
            .required_email("email")
            .optional_bool("newsletter", false)
            .build()
            .expect("schema")
    }

    #[test]
    fn handshake_accept() {
        let broker = ElicitBroker::default();
        let schema = email_schema();
        let (id, slot) = broker.register(schema);
        assert!(broker.has_pending());
        let content = serde_json::json!({ "email": "a@b.c", "newsletter": true });
        assert!(broker.reply(id, "accept", Some(content)).unwrap());
        let got = wait_reply(slot, Duration::from_millis(50));
        match got {
            Some(ElicitReply::Accept(v)) => {
                assert_eq!(v["email"], "a@b.c");
                assert_eq!(v["newsletter"], true);
            }
            other => panic!("expected accept, got {other:?}"),
        }
        assert!(!broker.has_pending());
    }

    #[test]
    fn decline_and_cancel() {
        let broker = ElicitBroker::default();
        let (id, slot) = broker.register(email_schema());
        assert!(broker.reply(id, "decline", None).unwrap());
        assert!(matches!(
            wait_reply(slot, Duration::from_millis(20)),
            Some(ElicitReply::Decline)
        ));

        let (id2, slot2) = broker.register(email_schema());
        assert!(broker.reply(id2, "cancel", None).unwrap());
        assert!(matches!(
            wait_reply(slot2, Duration::from_millis(20)),
            Some(ElicitReply::Cancel)
        ));
    }

    #[test]
    fn sensitive_field_rejected() {
        let broker = ElicitBroker::default();
        let schema = ElicitationSchema::builder()
            .required_string("api_token")
            .build()
            .expect("schema");
        let (id, _slot) = broker.register(schema);
        let err = broker
            .reply(
                id,
                "accept",
                Some(serde_json::json!({ "api_token": "secret" })),
            )
            .unwrap_err();
        assert!(err.contains("sensitive"));
        assert!(broker.has_pending());
    }

    #[test]
    fn missing_required_rejected() {
        let broker = ElicitBroker::default();
        let (id, _) = broker.register(email_schema());
        let err = broker
            .reply(id, "accept", Some(serde_json::json!({})))
            .unwrap_err();
        assert!(err.contains("missing_required"));
    }

    #[test]
    fn sensitive_name_detect() {
        assert!(is_sensitive_name("password"));
        assert!(is_sensitive_name("API_KEY"));
        assert!(is_sensitive_name("my-access-token"));
        assert!(!is_sensitive_name("email"));
    }

    #[test]
    fn schema_event_marks_sensitive() {
        let schema = ElicitationSchema::builder()
            .required_string("password")
            .required_email("email")
            .build()
            .expect("schema");
        let v = schema_event_value(&schema);
        assert_eq!(v["properties"]["password"]["sensitive"], true);
        assert!(v["properties"]["email"].get("sensitive").is_none());
    }

    #[test]
    fn wait_timeout_none() {
        let broker = ElicitBroker::default();
        let (_id, slot) = broker.register(email_schema());
        assert!(wait_reply(slot, Duration::from_millis(30)).is_none());
    }
}
