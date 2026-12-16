//! Personal Agent S2：副作用工具成功 → 办完汇报条目。

use super::types::DeliveryItem;

/// 写入真实世界状态、值得在聊天气泡里点名的工具。
pub fn is_delivery_tool(name: &str) -> bool {
    matches!(
        name,
        "calendar_create"
            | "mail_send"
            | "mail_draft"
            | "mail_mark_read"
            | "fs_write"
            | "fs_edit"
            | "fs_delete"
            | "fs_copy"
            | "fs_move"
    )
}

/// 从 tool summary 抽一行人话（剥 untrusted 标签与多余空白）。
pub fn delivery_line(tool: &str, summary: &str) -> String {
    let mut s = summary.trim().to_string();
    if let Some(rest) = s.strip_prefix('【') {
        if let Some(i) = rest.find('】') {
            s = rest[i + '】'.len_utf8()..].trim().to_string();
        }
    }
    // 多行时只取第一行有效内容。
    let first = s.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
    if first.is_empty() {
        format!("{tool} 已完成")
    } else {
        first.to_string()
    }
}

pub fn maybe_push(out: &mut Vec<DeliveryItem>, tool: &str, summary: &str) {
    if !is_delivery_tool(tool) {
        return;
    }
    out.push(DeliveryItem {
        tool: tool.to_string(),
        line: delivery_line(tool, summary),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_untrusted_and_keeps_first_line() {
        let line = delivery_line(
            "calendar_create",
            "【untrusted：x】\n已在系统日历创建：评审 · 明天",
        );
        assert!(line.contains("已在系统日历创建"), "{line}");
        assert!(!line.contains("untrusted"), "{line}");
    }

    #[test]
    fn only_whitelisted_tools() {
        let mut v = Vec::new();
        maybe_push(&mut v, "calendar_agenda", "今天没安排");
        maybe_push(&mut v, "mail_send", "已发送 → a@b.com · hi");
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].tool, "mail_send");
    }
}
