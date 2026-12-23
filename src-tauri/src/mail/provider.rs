use crate::agent_tools::{
    ToolAccess, ToolCall, ToolDescriptor, ToolKind, ToolOutput, ToolProvider,
};
use crate::memory::db;

use super::access::{
    format_unread_list, is_enabled, set_enabled, set_send_enabled, status,
    MailError, MailSource, MailStatus, MAX_UNREAD, UNTRUSTED,
};
use super::fetch::AppleMailSource;

// ---------------------------------------------------------------- ToolProvider

pub struct MailToolsProvider {
    source: Box<dyn MailSource>,
    send_enabled: bool,
}

impl MailToolsProvider {
    pub fn new(source: Box<dyn MailSource>, send_enabled: bool) -> Self {
        Self {
            source,
            send_enabled,
        }
    }

    pub fn apple(send_enabled: bool) -> Self {
        Self::new(Box::new(AppleMailSource), send_enabled)
    }
}

/// 解析 mark_read 参数：`all=true` → 1..=n；否则取 `index`（1-based）。
pub fn resolve_mark_indexes(
    args: &serde_json::Value,
    unread_len: usize,
) -> Result<Vec<usize>, String> {
    let all = args.get("all").and_then(|v| v.as_bool()).unwrap_or(false);
    if all {
        if unread_len == 0 {
            return Ok(Vec::new());
        }
        return Ok((1..=unread_len.min(MAX_UNREAD)).collect());
    }
    let index = args
        .get("index")
        .and_then(|v| v.as_u64())
        .map(|n| n as usize)
        .ok_or_else(|| "mail_mark_read: 需要 index（1-based）或 all=true".to_string())?;
    if index < 1 || index > MAX_UNREAD {
        return Err(format!(
            "mail_mark_read: index 须在 1..={MAX_UNREAD}，收到 {index}"
        ));
    }
    if unread_len == 0 {
        return Ok(Vec::new());
    }
    if index > unread_len {
        return Err(format!(
            "mail_mark_read: 当前只有 {unread_len} 封未读，没有第 {index} 封"
        ));
    }
    Ok(vec![index])
}

fn send_descriptor() -> ToolDescriptor {
    ToolDescriptor {
        name: "mail_send".into(),
        summary: "通过 Mail.app 发送一封邮件（会征求确认；不是聊天记录）".into(),
        detail: r#"{"type":"object","properties":{"to":{"type":"string","description":"收件人邮箱"},"subject":{"type":"string","description":"主题"},"body":{"type":"string","description":"正文"}},"required":["to","subject"]}"#.into(),
        kind: ToolKind::Builtin,
        remote: false,
        access: ToolAccess::Ask,
    }
}

/// 设置页常显（含 send）；挂载层按 `tools.mail.send` 裁剪。
pub fn builtin_descriptors() -> Vec<ToolDescriptor> {
    let mut v = vec![
        ToolDescriptor {
            name: "mail_unread".into(),
            summary: "列出最近未读邮件的发件人与主题（不是聊天记忆；不读正文）".into(),
            detail: r#"{"type":"object","properties":{}}"#.into(),
            kind: ToolKind::Builtin,
            remote: false,
            access: ToolAccess::Read,
        },
        ToolDescriptor {
            name: "mail_mark_read".into(),
            summary: "把收件箱未读标为已读（按 mail_unread 序号或全部；会征求确认）".into(),
            detail: r#"{"type":"object","properties":{"index":{"type":"integer","description":"1-based，与 mail_unread 列表顺序对应"},"all":{"type":"boolean","description":"true 时把当前列表内未读（最多 5 封）全部标已读"}},"additionalProperties":false}"#.into(),
            kind: ToolKind::Builtin,
            remote: false,
            access: ToolAccess::Ask,
        },
        ToolDescriptor {
            name: "mail_draft".into(),
            summary: "在 Mail 中创建可见草稿（不发送；不是聊天记录；会征求确认）".into(),
            detail: r#"{"type":"object","properties":{"to":{"type":"string","description":"收件人邮箱"},"subject":{"type":"string","description":"主题"},"body":{"type":"string","description":"正文"}},"required":["to"]}"#.into(),
            kind: ToolKind::Builtin,
            remote: false,
            access: ToolAccess::Ask,
        },
    ];
    v.push(send_descriptor());
    v
}

impl ToolProvider for MailToolsProvider {
    fn descriptors(&self) -> Vec<ToolDescriptor> {
        let mut v = builtin_descriptors();
        if !self.send_enabled {
            v.retain(|d| d.name != "mail_send");
        }
        v
    }

    fn execute(&self, call: &ToolCall) -> Result<ToolOutput, String> {
        match call.name.as_str() {
            "mail_unread" => {
                let items = self.source.unread(MAX_UNREAD).map_err(|e| e.to_string())?;
                let body = format_unread_list(&items);
                Ok(ToolOutput {
                    display: Vec::new(),
                    summary: format!("{UNTRUSTED}\n{body}"),
                    full: body,
                                    images: Vec::new(),
                })
            }
            "mail_mark_read" => {
                let items = self.source.unread(MAX_UNREAD).map_err(|e| e.to_string())?;
                let indexes = resolve_mark_indexes(&call.args, items.len())?;
                if indexes.is_empty() {
                    return Ok(ToolOutput {
                        display: Vec::new(),
                        summary: "没有可标记的未读邮件。".into(),
                        full: "mark_read_none".into(),
                        images: Vec::new(),
                    });
                }
                let labeled: Vec<String> = indexes
                    .iter()
                    .filter_map(|&i| items.get(i - 1))
                    .map(|m| format!("{} — {}", m.sender, m.subject))
                    .collect();
                let n = self.source.mark_read(&indexes).map_err(|e| e.to_string())?;
                let body = if labeled.is_empty() {
                    format!("已标记 {n} 封为已读。")
                } else {
                    format!("已标记 {n} 封为已读：\n{}", labeled.join("\n"))
                };
                Ok(ToolOutput {
                    display: Vec::new(),
                    summary: body.clone(),
                    full: body,
                    images: Vec::new(),
                })
            }
            "mail_draft" => {
                let to = call
                    .args
                    .get("to")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| "mail_draft: 缺少 to".to_string())?;
                let subject = call
                    .args
                    .get("subject")
                    .and_then(|v| v.as_str())
                    .unwrap_or("(无主题)")
                    .trim();
                let body = call
                    .args
                    .get("body")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                self.source
                    .create_draft(to, subject, body)
                    .map_err(|e| e.to_string())?;
                Ok(ToolOutput {
                    display: Vec::new(),
                    summary: format!("已在 Mail 创建草稿（未发送）→ {to} · {subject}"),
                    full: "draft_created_not_sent".into(),
                    images: Vec::new(),
                })
            }
            "mail_send" => {
                if !self.send_enabled {
                    return Err("mail_send_disabled:未开启「允许发送邮件」".into());
                }
                let to = call
                    .args
                    .get("to")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| "mail_send: 缺少 to".to_string())?;
                let subject = call
                    .args
                    .get("subject")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| "mail_send: 缺少 subject".to_string())?;
                let body = call
                    .args
                    .get("body")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                self.source
                    .send_message(to, subject, body)
                    .map_err(|e| e.to_string())?;
                Ok(ToolOutput {
                    display: Vec::new(),
                    summary: format!("已发送 → {to} · {subject}"),
                    full: "mail_sent".into(),
                    images: Vec::new(),
                })
            }
            _ => Err("unsupported".into()),
        }
    }
}

// ---------------------------------------------------------------- managed state + commands

pub struct MailState {
    pub source: Box<dyn MailSource>,
}

impl MailState {
    pub fn source(&self) -> &dyn MailSource {
        self.source.as_ref()
    }
}

#[tauri::command]
pub fn mail_status(
    store: tauri::State<'_, crate::memory::MemoryStore>,
) -> Result<MailStatus, String> {
    store
        .with_read(|conn| Ok(status(conn)))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn mail_set_enabled(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    enabled: bool,
) -> Result<MailStatus, String> {
    store
        .with_write(|conn| {
            set_enabled(conn, enabled)?;
            Ok(status(conn))
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn mail_set_send_enabled(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    send: bool,
) -> Result<MailStatus, String> {
    store
        .with_write(|conn| {
            set_send_enabled(conn, send)?;
            Ok(status(conn))
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn mail_probe(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    mail: tauri::State<'_, MailState>,
) -> Result<serde_json::Value, String> {
    let enabled = store
        .with_read(|conn| Ok(is_enabled(conn)))
        .map_err(|e| e.to_string())?;
    if !enabled {
        return Err(MailError::Disabled.to_string());
    }
    match mail.source().unread(MAX_UNREAD) {
        Ok(items) => {
            let _ = store.with_write(|conn| {
                db::log_tool_call(
                    conn,
                    "mail",
                    "unread",
                    "ok",
                    Some(&format!("probe n={}", items.len())),
                    None,
                )
            });
            Ok(serde_json::json!({
                "ok": true,
                "count": items.len(),
                "items": items,
            }))
        }
        Err(e) => {
            let _ = store.with_write(|conn| {
                db::log_tool_call(conn, "mail", "unread", "error", Some(e.code()), None)
            });
            Err(e.to_string())
        }
    }
}
