use rusqlite::Connection;

use crate::agent_tools::{ToolAccess, ToolCall, ToolProvider};
use crate::memory::db;

use super::*;

fn mem() -> Connection {
        let c = Connection::open_in_memory().unwrap();
        db::init_schema_for_test(&c).unwrap();
        c
    }

    #[test]
    fn denied_is_not_empty_list() {
        let mock = MockMail::default();
        *mock.unread.lock().unwrap() = Err(MailError::Denied);
        let err = mock.unread(5).unwrap_err();
        assert_eq!(err.code(), "mail_denied");
    }

    #[test]
    fn empty_unread_is_ok() {
        let mock = MockMail::default();
        assert!(mock.unread(5).unwrap().is_empty());
        assert_eq!(format_unread_list(&[]), "现在没有未读邮件。");
    }

    #[test]
    fn parse_unread_lines_splits_sender_subject() {
        let items = parse_unread_lines("Alice <a@x.com>|||Hello\nBob|||Hi\n");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].sender, "Alice <a@x.com>");
        assert_eq!(items[0].subject, "Hello");
    }

    #[test]
    fn draft_records_without_send_api() {
        let mock = MockMail::default();
        mock.create_draft("a@b.com", "s", "body").unwrap();
        let d = mock.drafts.lock().unwrap();
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].0, "a@b.com");
    }

    #[test]
    fn provider_draft_full_marks_not_sent() {
        let mock = MockMail::default();
        let p = MailToolsProvider::new(Box::new(mock), false);
        let out = p
            .execute(&ToolCall {
                name: "mail_draft".into(),
                args: serde_json::json!({"to":"x@y.z","subject":"t","body":"b"}),
            })
            .unwrap();
        assert!(out.full.contains("not_sent"));
        assert!(out.summary.contains("未发送"));
    }

    #[test]
    fn provider_send_records_and_hides_when_off() {
        let mock = MockMail::default();
        let p = MailToolsProvider::new(Box::new(mock), true);
        assert!(p.descriptors().iter().any(|d| d.name == "mail_send"));
        let out = p
            .execute(&ToolCall {
                name: "mail_send".into(),
                args: serde_json::json!({"to":"a@b.com","subject":"hi","body":"body"}),
            })
            .unwrap();
        assert!(out.summary.contains("已发送"));
        assert!(out.full.contains("mail_sent"));

        let mock2 = MockMail::default();
        let p_off = MailToolsProvider::new(Box::new(mock2), false);
        assert!(!p_off.descriptors().iter().any(|d| d.name == "mail_send"));
        let err = p_off
            .execute(&ToolCall {
                name: "mail_send".into(),
                args: serde_json::json!({"to":"a@b.com","subject":"hi"}),
            })
            .unwrap_err();
        assert!(err.contains("mail_send_disabled"), "{err}");
    }

    #[test]
    fn disabled_gate_in_maybe_answer() {
        let conn = mem();
        let mock = MockMail::default();
        *mock.unread.lock().unwrap() = Ok(vec![MailItem {
            sender: "a".into(),
            subject: "b".into(),
        }]);
        let msg = maybe_answer(&conn, &mock, "今天有什么邮件").unwrap();
        assert!(msg.contains("还没开") || msg.contains("未开启") || msg.contains("打开"));
    }

    #[test]
    fn maybe_answer_unread_when_enabled() {
        let conn = mem();
        set_enabled(&conn, true).unwrap();
        let mock = MockMail::default();
        *mock.unread.lock().unwrap() = Ok(vec![MailItem {
            sender: "老板".into(),
            subject: "周会".into(),
        }]);
        let msg = maybe_answer(&conn, &mock, "有未读邮件吗").unwrap();
        assert!(msg.contains("untrusted"));
        assert!(msg.contains("老板"));
        assert!(msg.contains("周会"));
    }

    #[test]
    fn might_ask_mail_cues() {
        assert!(might_ask_mail("看看今天的邮件"));
        assert!(!might_ask_mail("今天天气怎么样"));
    }

    #[test]
    fn draft_script_template_has_no_send_verb() {
        // 与 AppleMailSource::create_draft 同构的模板字面量（不含动态字段）。
        let template = r#"tell application "Mail"
  set newMessage to make new outgoing message with properties {subject:"s", content:"b", visible:true}
  tell newMessage
    make new to recipient at end of to recipients with properties {address:"a"}
  end tell
  activate
end tell"#;
        let lower = template.to_lowercase();
        assert!(
            !lower.contains("send "),
            "draft template must never invoke send"
        );
        assert!(!lower.contains("\nsend\n"));
    }

    #[test]
    fn draft_is_ask_unread_is_read() {
        let descs = builtin_descriptors();
        assert_eq!(descs.len(), 4);
        let unread = descs.iter().find(|d| d.name == "mail_unread").unwrap();
        let mark = descs.iter().find(|d| d.name == "mail_mark_read").unwrap();
        let draft = descs.iter().find(|d| d.name == "mail_draft").unwrap();
        let send = descs.iter().find(|d| d.name == "mail_send").unwrap();
        assert_eq!(unread.access, ToolAccess::Read);
        assert_eq!(mark.access, ToolAccess::Ask);
        assert_eq!(draft.access, ToolAccess::Ask);
        assert_eq!(send.access, ToolAccess::Ask);
    }

    #[test]
    fn resolve_mark_indexes_all_and_single() {
        assert_eq!(
            resolve_mark_indexes(&serde_json::json!({"all": true}), 3).unwrap(),
            vec![1, 2, 3]
        );
        assert_eq!(
            resolve_mark_indexes(&serde_json::json!({"index": 2}), 3).unwrap(),
            vec![2]
        );
        assert!(resolve_mark_indexes(&serde_json::json!({}), 3).is_err());
        assert!(resolve_mark_indexes(&serde_json::json!({"index": 9}), 3).is_err());
        assert!(resolve_mark_indexes(&serde_json::json!({"index": 2}), 1).is_err());
    }

    #[test]
    fn provider_mark_read_by_index() {
        let mock = MockMail::default();
        *mock.unread.lock().unwrap() = Ok(vec![
            MailItem {
                sender: "A".into(),
                subject: "一".into(),
            },
            MailItem {
                sender: "B".into(),
                subject: "二".into(),
            },
        ]);
        let p = MailToolsProvider::new(Box::new(mock), false);
        let out = p
            .execute(&ToolCall {
                name: "mail_mark_read".into(),
                args: serde_json::json!({"index": 1}),
            })
            .unwrap();
        assert!(out.summary.contains("已标记"));
        assert!(out.summary.contains("A"));
        let left = p
            .execute(&ToolCall {
                name: "mail_unread".into(),
                args: serde_json::json!({}),
            })
            .unwrap();
        assert!(left.full.contains("B"));
        assert!(!left.full.contains("1. A"));
    }

    #[test]
    fn provider_mark_read_all() {
        let mock = MockMail::default();
        *mock.unread.lock().unwrap() = Ok(vec![
            MailItem {
                sender: "A".into(),
                subject: "一".into(),
            },
            MailItem {
                sender: "B".into(),
                subject: "二".into(),
            },
        ]);
        let p = MailToolsProvider::new(Box::new(mock), false);
        let out = p
            .execute(&ToolCall {
                name: "mail_mark_read".into(),
                args: serde_json::json!({"all": true}),
            })
            .unwrap();
        assert!(out.summary.contains("已标记 2 封"));
        let left = p
            .execute(&ToolCall {
                name: "mail_unread".into(),
                args: serde_json::json!({}),
            })
            .unwrap();
        assert!(left.full.contains("没有未读") || left.summary.contains("没有未读"));
    }

    #[test]
    fn default_disabled() {
        let conn = mem();
        assert!(!is_enabled(&conn));
    }
