//! Agent tool pipeline primitives (plan-agent-mcp-skill.md §3.6, spec-s3/s4).
//!
//! One abstraction for every capability the model can reach — MCP tools,
//! skill packs, and future built-in tools (P3-2 files / P3-3 web). The
//! three-stage pipeline, the approval gate, the audit and the UI all speak
//! `ToolProvider` / `ToolDescriptor` and never know where a capability came
//! from.
//!
//! Design guards baked in here:
//! - everything the model may emit is parsed strictly and validated against
//!   the whitelist — a malformed or unknown name is dropped silently;
//! - secret masking happens BEFORE anything is stored or shown.

use serde::Deserialize;

// ---------------------------------------------------------------- kinds

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolKind {
    Mcp,
    Skill,
    /// Built-in, local-only capabilities shipped with the binary (first one:
    /// memory_search). Never remote; audited under the `builtin` kind.
    Builtin,
}

impl ToolKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ToolKind::Mcp => "mcp",
            ToolKind::Skill => "skill",
            ToolKind::Builtin => "builtin",
        }
    }
}

/// Single source of truth for built-in tools (ToolKind::Builtin). The
/// settings page lists these under「内置工具」; the dialogue pipeline mounts
/// them from the same registry, so model view and UI view cannot drift.
/// Each entry delegates to its owning module's `builtin_descriptor` (one
/// definition per tool, referenced here — not duplicated).
pub fn builtin_tools() -> Vec<ToolDescriptor> {
    crate::mount::settings_descriptors()
        .into_iter()
        .filter(|d| d.kind == ToolKind::Builtin)
        .collect()
}

/// 权限三档（plan-task-card v0.2 §6，roadmap G-10）：只读直行、写操作
/// 强制 ask（无视全局 approval_mode——「危险动作审批覆盖率 100%」）、
/// 危险类永拒。默认 Read：存量工具反序列化旧缓存（无该字段）与所有
/// 既有构造点都落到只读，行为零回归。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolAccess {
    #[default]
    Read,
    Ask,
    Forbidden,
}

impl ToolAccess {
    pub fn as_str(self) -> &'static str {
        match self {
            ToolAccess::Read => "read",
            ToolAccess::Ask => "ask",
            ToolAccess::Forbidden => "forbidden",
        }
    }
}

/// Three disclosure levels in one struct (spec-s3 §1): the pipeline shows
/// `name` by default, `summary` after the name-selection round, `detail`
/// only for the finalists.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ToolDescriptor {
    pub name: String,
    pub summary: String,
    pub detail: String,
    pub kind: ToolKind,
    pub remote: bool,
    /// 权限档（v0.2 §6）。旧 tool_cache 缓存无此字段 → serde default = Read。
    #[serde(default)]
    pub access: ToolAccess,
}

#[derive(Debug, Clone)]
pub struct ToolCall {
    pub name: String,
    pub args: serde_json::Value,
}

/// MCP 工具返回的图片引用（plan-mcp-parity M2）：落盘后只传相对路径，审计不带 base64。
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolImageRef {
    pub mime: String,
    /// 相对 `mcp_images/` 的文件名（如 `a1b2.png`）。
    pub rel_path: String,
    pub remote: bool,
}

#[derive(Debug, Clone)]
pub struct ToolOutput {
    /// ≤200 chars, template-extracted — what the model is allowed to see.
    pub summary: String,
    /// Full text, folded in the frontend, never fed to the model.
    pub full: String,
    /// MCP 图片附件（可空）；其它工具保持空 vec。
    pub images: Vec<ToolImageRef>,
    /// 对话气泡的展示投影（plan-chat-structured-display v2）：只给前端卡片，
    /// 不进模型上下文、不进审计 full。只有白名单工具会填。
    pub display: Vec<crate::dialogue::display_blocks::DisplayBlock>,
}

impl ToolOutput {
    pub fn text(summary: impl Into<String>, full: impl Into<String>) -> Self {
        Self {
            summary: summary.into(),
            full: full.into(),
            images: Vec::new(),
            display: Vec::new(),
        }
    }
}

pub trait ToolProvider: Send + Sync {
    fn descriptors(&self) -> Vec<ToolDescriptor>;
    /// Skills and other prompt-only kinds answer `Err("unsupported")` (D4).
    fn execute(&self, call: &ToolCall) -> Result<ToolOutput, String>;
    /// 取消标志在进入执行前已置位时立刻返回。MCP 覆盖这个方法做在途竞赛。
    fn execute_cancellable(
        &self,
        call: &ToolCall,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<ToolOutput, String> {
        if cancel.load(std::sync::atomic::Ordering::SeqCst) {
            return Err("mcp_cancelled".into());
        }
        self.execute(call)
    }
    /// Whether the provider actually READS the connection during execution.
    /// `execute_audited` locks the store only for these providers (built-in
    /// memory_search); MCP providers run their subprocess wait WITHOUT the
    /// DB lock (2026-11-20 lock-narrowing: a 10s tool timeout must not
    /// block every other store consumer).
    fn needs_conn(&self) -> bool {
        false
    }
    /// Built-in tools that need the memory store override this AND
    /// `needs_conn`. Default: conn-less execution, so every existing
    /// provider is untouched.
    fn execute_with_conn(
        &self,
        _conn: &rusqlite::Connection,
        call: &ToolCall,
    ) -> Result<ToolOutput, String> {
        self.execute(call)
    }
}

// ---------------------------------------------------------------- approval

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalDecision {
    Allow,
    Deny,
}

pub trait ApprovalGate: Send + Sync {
    /// Called AFTER arg validation, BEFORE execution (spec-s4 §1).
    fn check(&self, call: &ToolCall, source: &str, remote: bool) -> ApprovalDecision;
}

/// Current default (D10): every call is allowed, the audit row says
/// `auto_allowed`. Swapping to AskFirstGate is a settings flip — no
/// call-site changes.
pub struct AutoAllowGate;

impl ApprovalGate for AutoAllowGate {
    fn check(&self, _call: &ToolCall, _source: &str, _remote: bool) -> ApprovalDecision {
        ApprovalDecision::Allow
    }
}

// ---------------------------------------------------------------- text utils

/// Mask token-like substrings before anything is audited or shown:
/// `Bearer xxx`, `Authorization: xxx` and `sk-…` style keys become `••••tail`.
/// Walks with a cursor so an already-masked token can never re-trigger the
/// same prefix (a `while find` loop would spin forever on `sk-`).
pub fn mask_secrets(s: &str) -> String {
    let mut out = s.to_string();
    for prefix in [
        "Bearer ",
        "bearer ",
        "Authorization: ",
        "authorization: ",
        "sk-",
    ] {
        let mut pos = 0usize;
        while let Some(idx) = out[pos..].find(prefix) {
            let start = pos + idx + prefix.len();
            let rest = &out[start..];
            let end = rest
                .find(|c: char| c.is_whitespace() || c == '"' || c == ',' || c == '}')
                .unwrap_or(rest.len());
            let token = &rest[..end];
            if token.is_empty() || token.starts_with('•') {
                pos = start;
                continue;
            }
            // "Authorization: Bearer xxx" — the scheme word is not the secret;
            // the "Bearer " prefix rule already masked the real token.
            if token.eq_ignore_ascii_case("bearer") || token.eq_ignore_ascii_case("token") {
                pos = start + end;
                continue;
            }
            let tail: String = token.chars().rev().take(4).collect();
            let masked = format!("••••{}", tail.chars().rev().collect::<String>());
            out.replace_range(start..start + end, &masked);
            pos = start + masked.len();
        }
    }
    out
}

/// Cap the model-visible summary at `n` chars (spec-s3: 200).
pub fn clip_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// 审批卡 / 审计参数摘要上限（可读优先；脱敏后再截断）。
pub const ARGS_SUMMARY_CHARS: usize = 800;

/// 把工具参数整理成可读摘要（脱敏 + 按工具分行；通用 JSON 缩进）。
/// 审批卡与 `tool_calls.params_summary` 共用，避免两套格式漂移。
pub fn format_args_summary(tool: &str, args: &serde_json::Value) -> String {
    let raw = format_args_body(tool, args);
    clip_chars(&mask_secrets(&raw), ARGS_SUMMARY_CHARS)
}

fn format_args_body(tool: &str, args: &serde_json::Value) -> String {
    let obj = args.as_object();
    match tool {
        "plan_confirm" => {
            let goal = str_field(obj, "goal");
            let n = obj
                .and_then(|o| o.get("step_count"))
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            let mut lines = vec![format!("确认执行计划"), format!("目标：{goal}"), format!("步数：{n}")];
            if let Some(steps) = obj.and_then(|o| o.get("steps")).and_then(|v| v.as_array()) {
                for (i, s) in steps.iter().take(5).enumerate() {
                    let intent = s
                        .get("intent")
                        .and_then(|v| v.as_str())
                        .unwrap_or("（无描述）");
                    lines.push(format!("{}. {intent}", i + 1));
                }
                if steps.len() > 5 {
                    lines.push(format!("…另有 {} 步", steps.len() - 5));
                }
            }
            lines.join("\n")
        }
        "fs_write" => {
            let path = str_field(obj, "path");
            let content = str_field(obj, "content");
            let preview = clip_chars(&content, 160);
            let more = if content.chars().count() > 160 {
                "…"
            } else {
                ""
            };
            format!("路径：{path}\n内容预览：{preview}{more}")
        }
        "fs_delete" => format!("删除：{}", str_field(obj, "path")),
        "fs_copy" | "fs_move" => {
            format!(
                "从：{}\n到：{}",
                str_field(obj, "from"),
                str_field(obj, "to")
            )
        }
        "fs_read" => {
            let mut lines = vec![format!("路径：{}", str_field(obj, "path"))];
            if let Some(o) = obj {
                if let Some(v) = o.get("offset").and_then(|x| x.as_i64()) {
                    lines.push(format!("偏移：{v}"));
                }
                if let Some(v) = o.get("max_chars").and_then(|x| x.as_i64()) {
                    lines.push(format!("本次最多：{v} 字"));
                }
            }
            lines.join("\n")
        }
        "fs_search" => {
            let mut lines = vec![format!("关键词：{}", str_field(obj, "query"))];
            let path = str_field(obj, "path");
            if !path.is_empty() && path != "—" {
                lines.push(format!("范围：{path}"));
            }
            lines.join("\n")
        }
        "fs_list" => {
            let path = str_field(obj, "path");
            if path.is_empty() || path == "—" {
                "目录：（全部授权根）".into()
            } else {
                format!("目录：{path}")
            }
        }
        "calendar_create" => {
            let title = str_field(obj, "title");
            let start = str_field(obj, "start");
            let end = str_field(obj, "end");
            let all_day = obj
                .and_then(|o| o.get("all_day"))
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if all_day {
                format!("将在系统日历创建（全天）：{title}\n{start} → {end}")
            } else {
                format!("将在系统日历创建：{title}\n{start} – {end}")
            }
        }
        "mail_send" => {
            let to = str_field(obj, "to");
            let subject = str_field(obj, "subject");
            let body = str_field(obj, "body");
            let preview = clip_chars(&body, 120);
            let more = if body.chars().count() > 120 { "…" } else { "" };
            format!("将发送邮件\n收件人：{to}\n主题：{subject}\n正文预览：{preview}{more}")
        }
        _ => pretty_args(args),
    }
}

fn str_field(obj: Option<&serde_json::Map<String, serde_json::Value>>, key: &str) -> String {
    obj.and_then(|o| o.get(key))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("—")
        .to_string()
}

fn pretty_args(args: &serde_json::Value) -> String {
    if let Some(obj) = args.as_object() {
        if obj.is_empty() {
            return "（无参数）".into();
        }
        let mut keys: Vec<&String> = obj.keys().collect();
        keys.sort();
        return keys
            .into_iter()
            .map(|k| {
                let v = &obj[k];
                let shown = match v {
                    serde_json::Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                format!("{k}：{shown}")
            })
            .collect::<Vec<_>>()
            .join("\n");
    }
    serde_json::to_string_pretty(args).unwrap_or_else(|_| args.to_string())
}

/// Name-only catalog line (level 0): `a · b · c`, ≤100 entries (D-裁决
/// 2026-11-20：spec-s3 从 20 放宽到 100——单机 39 个 MCP 工具时 20 的
/// 截断让尾部工具永远不可见；100 个名字约 600 字符，本地上下文无压力).
pub fn name_catalog(descriptors: &[ToolDescriptor]) -> String {
    descriptors
        .iter()
        .take(100)
        .map(|d| d.name.as_str())
        .collect::<Vec<_>>()
        .join(" · ")
}

// ---------------------------------------------------------------- model output parsing

/// Level-0 answer shape. The model is instructed to output ONLY this JSON
/// when it wants capabilities, or to answer normally otherwise.
#[derive(Debug, Deserialize)]
pub struct CandidatesReply {
    #[serde(default)]
    pub candidates: Vec<String>,
}

/// Extract the first balanced JSON object from a reply. Local 2B models
/// wrap JSON in prose or code fences often enough that a bare
/// `serde_json::from_str` is too brittle. crate-visible so the dialogue
/// pipeline can tell "prose" from "regurgitated JSON" before trusting it.
pub(crate) fn json_object_slice(reply: &str) -> Option<&str> {
    let start = reply.find('{')?;
    let bytes = reply.as_bytes();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut escaped = false;
    for (i, &b) in bytes[start..].iter().enumerate() {
        let c = b as char;
        if in_str {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&reply[start..=start + i]);
                }
            }
            _ => {}
        }
    }
    None
}

/// Parse the level-0 reply. `Ok(None)` = no valid candidates JSON → the
/// reply itself is the final answer (silent degrade, spec-s3 §3).
pub fn parse_candidates(reply: &str) -> Result<Vec<String>, ()> {
    let slice = json_object_slice(reply).ok_or(())?;
    let parsed: CandidatesReply = serde_json::from_str(slice).map_err(|_| ())?;
    Ok(parsed.candidates)
}

/// Level-1 answer shape: a tool decision, or `{"none": true}` to bail out
/// (legal at any point — e.g. the skill body already answered it).
#[derive(Debug, Deserialize)]
pub struct ToolDecisionReply {
    #[serde(default)]
    pub tool: Option<String>,
    #[serde(default)]
    pub args: Option<serde_json::Value>,
    #[serde(default)]
    pub none: bool,
}

pub enum ToolDecision {
    /// {"none": true} or garbage → answer as-is.
    None,
    Call {
        name: String,
        args: serde_json::Value,
    },
}

pub fn parse_tool_decision(reply: &str) -> Result<ToolDecision, ()> {
    let slice = json_object_slice(reply).ok_or(())?;
    let parsed: ToolDecisionReply = serde_json::from_str(slice).map_err(|_| ())?;
    if parsed.none {
        return Ok(ToolDecision::None);
    }
    match (parsed.tool, parsed.args) {
        (Some(name), Some(args)) if !name.trim().is_empty() => Ok(ToolDecision::Call {
            name: name.trim().to_string(),
            args,
        }),
        _ => Err(()),
    }
}

/// Minimal JSON-Schema subset check (plan §3.3 round 2: strict validation
/// before the gate). Covers the subset MCP servers actually declare —
/// top-level `type: object`, `properties` with primitive types, `required`.
/// Unknown extra fields pass (servers vary widely); an unparseable schema
/// also passes (we cannot validate what we cannot read — execution errors
/// stay the backstop). Returns `bad_args:…` so the audit records the reason.
pub fn validate_args(schema: &str, args: &serde_json::Value) -> Result<(), String> {
    let Ok(schema) = serde_json::from_str::<serde_json::Value>(schema) else {
        return Ok(());
    };
    if schema.get("type").and_then(|t| t.as_str()) != Some("object") {
        return Ok(()); // only object schemas are checked; anything else → trust the server
    }
    let Some(obj) = args.as_object() else {
        return Err("bad_args:not-an-object (expected: object)".into());
    };
    if let Some(required) = schema.get("required").and_then(|r| r.as_array()) {
        let missing: Vec<&str> = required
            .iter()
            .filter_map(|v| v.as_str())
            .filter(|name| !obj.contains_key(*name))
            .collect();
        if !missing.is_empty() {
            let need: Vec<&str> = required.iter().filter_map(|v| v.as_str()).collect();
            return Err(format!(
                "bad_args:missing:{} (required: {})",
                missing.join(","),
                need.join(",")
            ));
        }
    }
    if let Some(props) = schema.get("properties").and_then(|p| p.as_object()) {
        for (name, spec) in props {
            let Some(value) = obj.get(name) else { continue };
            let declared = spec.get("type").and_then(|t| t.as_str());
            let ok = match declared {
                Some("string") => value.is_string(),
                Some("boolean") => value.is_boolean(),
                Some("number") => value.is_number(),
                Some("integer") => value.is_i64() || value.is_u64(),
                Some("array") => value.is_array(),
                Some("object") => value.is_object(),
                _ => true, // unknown/absent type → trust the server
            };
            if !ok {
                return Err(format!(
                    "bad_args:type:{} (expected: {})",
                    name,
                    declared.unwrap_or("?")
                ));
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    fn desc(name: &str, kind: ToolKind) -> ToolDescriptor {
        ToolDescriptor {
            name: name.into(),
            summary: format!("{name} 的说明"),
            detail: format!("{name} 的完整说明"),
            kind,
            remote: false,
            access: ToolAccess::Read,
        }
    }

    #[test]
    fn validate_args_covers_required_types_and_unreadable_schema() {
        let schema = r#"{"type":"object","properties":{"city":{"type":"string"},"days":{"type":"integer"},"flag":{"type":"boolean"}},"required":["city"]}"#;

        // readable schema: required missing / wrong type rejected.
        assert_eq!(
            validate_args(schema, &serde_json::json!({"days": 1})).unwrap_err(),
            "bad_args:missing:city (required: city)"
        );
        assert_eq!(
            validate_args(schema, &serde_json::json!({"city": "杭州", "flag": "yes"})).unwrap_err(),
            "bad_args:type:flag (expected: boolean)"
        );
        assert_eq!(
            validate_args(schema, &serde_json::json!({"city": "杭州", "days": 1.5})).unwrap_err(),
            "bad_args:type:days (expected: integer)"
        );
        // valid: all types match, extra unknown field tolerated.
        assert!(validate_args(
            schema,
            &serde_json::json!({"city": "杭州", "days": 3, "flag": true, "extra": [1]})
        )
        .is_ok());

        // unreadable / non-object schema → pass-through (execution is the backstop).
        assert!(validate_args("not json", &serde_json::json!({})).is_ok());
        assert!(validate_args("{}", &serde_json::json!({"anything": 1})).is_ok());
        assert!(validate_args(r#"{"type":"array"}"#, &serde_json::json!("x")).is_ok());
    }

    #[test]
    fn name_catalog_lists_up_to_100() {
        let d: Vec<_> = (0..120)
            .map(|i| desc(&format!("t{i:03}"), ToolKind::Mcp))
            .collect();
        let cat = name_catalog(&d);
        assert!(cat.starts_with("t000 · t001"));
        assert!(cat.ends_with("t099"));
        assert!(!cat.contains("t100"), "only 100 entries");
    }

    #[test]
    fn mask_secrets_covers_bearer_and_sk() {
        assert_eq!(
            mask_secrets("Authorization: Bearer abcdef1234 done"),
            "Authorization: Bearer ••••1234 done"
        );
        assert_eq!(mask_secrets("key is sk-abcdef123456"), "key is sk-••••3456");
        let logged = mask_secrets("args {\"auth\": \"Bearer zzzzsecret9\"}");
        assert!(!logged.contains("zzzzsecret9"));
    }

    #[test]
    fn parse_candidates_handles_wrapped_json_and_garbage() {
        assert_eq!(
            parse_candidates("好的 {\"candidates\": [\"a\", \"b\"]} 就这些").unwrap(),
            vec!["a", "b"]
        );
        assert_eq!(
            parse_candidates("```json\n{\"candidates\": [\"weather\"]}\n```").unwrap(),
            vec!["weather"]
        );
        assert!(parse_candidates("我今天不需要工具，直接说吧。").is_err());
        assert!(parse_candidates("{\"candidates\": []}").unwrap().is_empty());
    }

    #[test]
    fn parse_tool_decision_covers_none_call_and_garbage() {
        let d =
            parse_tool_decision("{\"tool\": \"weather\", \"args\": {\"city\": \"杭州\"}}").unwrap();
        match d {
            ToolDecision::Call { name, args } => {
                assert_eq!(name, "weather");
                assert_eq!(args["city"], "杭州");
            }
            _ => panic!("expected call"),
        }
        assert!(matches!(
            parse_tool_decision("{\"none\": true}").unwrap(),
            ToolDecision::None
        ));
        // Prose answer after seeing skill detail → None-ish garbage → Err
        assert!(parse_tool_decision("根据技能包内容，答案是……").is_err());
    }

    #[test]
    fn clip_chars_counts_graphemes_not_bytes() {
        assert_eq!(clip_chars("你好世界", 3), "你好世");
        assert_eq!(clip_chars("abcdef", 200), "abcdef");
    }

    #[test]
    fn format_args_summary_is_readable_and_masks_secrets() {
        let fs = format_args_summary(
            "fs_write",
            &serde_json::json!({"path": "/Users/xuyi/a.md", "content": "hello\nworld"}),
        );
        assert!(fs.contains("路径："), "{fs}");
        assert!(fs.contains("内容预览："), "{fs}");
        assert!(!fs.contains('{'), "不应再是一坨 JSON: {fs}");

        let copy = format_args_summary(
            "fs_copy",
            &serde_json::json!({"from": "/a/x.txt", "to": "/b/y.txt"}),
        );
        assert!(copy.contains("从：") && copy.contains("到："), "{copy}");

        let weather = format_args_summary(
            "weather",
            &serde_json::json!({"city": "杭州", "token": "Bearer sk-abcdefgh123"}),
        );
        assert!(weather.contains("city：杭州"), "{weather}");
        assert!(weather.contains("••••"), "应脱敏: {weather}");
        assert!(!weather.contains("abcdefgh123"), "{weather}");

        let cal = format_args_summary(
            "calendar_create",
            &serde_json::json!({
                "title": "产品评审",
                "start": "2026-12-17T15:00",
                "end": "2026-12-17T16:00"
            }),
        );
        assert!(cal.contains("将在系统日历创建"), "{cal}");
        assert!(cal.contains("产品评审"), "{cal}");
    }
}
