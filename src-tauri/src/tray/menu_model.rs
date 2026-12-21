//! 托盘菜单的纯数据：最近会话怎么切、标题怎么显示。不碰 Tauri。

use crate::memory::db::SessionRow;

/// 顶层最多露出的最近对话条数。
pub const RECENT_LIMIT: usize = 3;
/// 菜单标题上限（手动改名最长 40，菜单里再收一截）。
pub const TITLE_MAX_CHARS: usize = 32;
/// 空标题的显示名，与前端 `NEW_SESSION_TITLE` 一致。
pub const EMPTY_TITLE: &str = "新对话";
/// 会话菜单项 id 前缀，避免和 settings / quit 撞车。
pub const SESSION_PREFIX: &str = "tray-session:";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraySession {
    pub id: String,
    pub label: String,
}

/// 未归档且已有消息的会话，保持 `session_list` 的倒序。
pub fn listed_sessions(rows: &[SessionRow]) -> Vec<TraySession> {
    rows.iter()
        .filter(|r| !r.archived && r.message_count > 0)
        .map(|r| TraySession {
            id: r.id.clone(),
            label: display_title(&r.title),
        })
        .collect()
}

/// 顶层最近 N 条，其余进「更多」。
pub fn split_recent(listed: &[TraySession]) -> (Vec<TraySession>, Vec<TraySession>) {
    let recent = listed.iter().take(RECENT_LIMIT).cloned().collect();
    let more = listed.iter().skip(RECENT_LIMIT).cloned().collect();
    (recent, more)
}

pub fn display_title(title: &str) -> String {
    let trimmed = title.trim();
    let raw = if trimmed.is_empty() {
        EMPTY_TITLE
    } else {
        trimmed
    };
    let count = raw.chars().count();
    if count <= TITLE_MAX_CHARS {
        return raw.to_string();
    }
    let clipped: String = raw.chars().take(TITLE_MAX_CHARS.saturating_sub(1)).collect();
    format!("{clipped}…")
}

pub fn session_item_id(session_id: &str) -> String {
    format!("{SESSION_PREFIX}{session_id}")
}

pub fn parse_session_item_id(menu_id: &str) -> Option<&str> {
    menu_id
        .strip_prefix(SESSION_PREFIX)
        .filter(|id| valid_session_id(id))
}

pub fn valid_session_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, title: &str, archived: bool, message_count: i64) -> SessionRow {
        SessionRow {
            id: id.into(),
            title: title.into(),
            created_at: String::new(),
            updated_at: String::new(),
            archived,
            message_count,
            digest: None,
            digest_upto_event_id: None,
            digest_secondary_upto: None,
            workspace: None,
            tool_preset: "standard".into(),
            run_mode: "do".into(),
            artifact_count: 0,
            has_active_plan: false,
        }
    }

    #[test]
    fn lists_only_live_sessions_with_messages() {
        let rows = vec![
            row("a", "早上", false, 2),
            row("b", "", false, 0),
            row("c", "归档", true, 4),
            row("d", "下午", false, 1),
        ];
        let listed = listed_sessions(&rows);
        assert_eq!(
            listed,
            vec![
                TraySession {
                    id: "a".into(),
                    label: "早上".into()
                },
                TraySession {
                    id: "d".into(),
                    label: "下午".into()
                },
            ]
        );
    }

    #[test]
    fn split_keeps_three_on_top_and_hides_more_when_short() {
        let three: Vec<_> = (0..3)
            .map(|i| TraySession {
                id: format!("s{i}"),
                label: format!("t{i}"),
            })
            .collect();
        let (recent, more) = split_recent(&three);
        assert_eq!(recent.len(), 3);
        assert!(more.is_empty());

        let five: Vec<_> = (0..5)
            .map(|i| TraySession {
                id: format!("s{i}"),
                label: format!("t{i}"),
            })
            .collect();
        let (recent, more) = split_recent(&five);
        assert_eq!(
            recent.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
            ["s0", "s1", "s2"]
        );
        assert_eq!(
            more.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
            ["s3", "s4"]
        );
    }

    #[test]
    fn empty_title_becomes_new_chat_and_long_title_clips() {
        assert_eq!(display_title("  "), "新对话");
        let long: String = "字".repeat(40);
        let shown = display_title(&long);
        assert_eq!(shown.chars().count(), TITLE_MAX_CHARS);
        assert!(shown.ends_with('…'));
    }

    #[test]
    fn session_item_id_roundtrip_rejects_junk() {
        assert_eq!(parse_session_item_id("tray-session:default"), Some("default"));
        assert_eq!(parse_session_item_id("settings"), None);
        assert_eq!(parse_session_item_id("tray-session:../x"), None);
        assert!(!valid_session_id(""));
    }
}
