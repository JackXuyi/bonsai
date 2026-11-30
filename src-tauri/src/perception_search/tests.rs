    use super::*;
    use crate::memory::db;

    fn mem() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        db::init_schema_for_test(&conn).unwrap();
        conn
    }

    /// Raw insert with an explicit UTC ts (add_event stamps the pinned clock).
    fn insert_perception(conn: &Connection, ts: &str, content: &str) {
        conn.execute(
            "INSERT INTO events (ts, kind, content, role, session_id)
             VALUES (?1, 'perception', ?2, NULL, NULL)",
            rusqlite::params![ts, content],
        )
        .unwrap();
    }

    #[test]
    fn gate_hits_perceive_markers_and_date_verb_pairs() {
        for t in [
            "我今天在用什么应用",
            "我昨天用了什么软件",
            "剪贴板里有什么",
            "我复制过什么",
            "刚才下载了什么文件",
            "看看我开着什么",
            "18号我在用什么应用",
            "昨天在用啥",
            "3天前打开过什么",
        ] {
            assert!(might_perceive(t), "gate must fire on: {t}");
        }
        for t in [
            "我今天好累",
            "天气怎么样",
            // 裸日期是 memory_search 的地盘，感知门不许抢。
            "总结一下我18号说了啥",
            "18号说了啥",
            "周四聊天原文",
            "18号开心吗",
            "",
        ] {
            assert!(!might_perceive(t), "gate must stay quiet on: {t}");
        }
    }

    /// plan-perception-forced-edge v3：E2 字面工具名 + E3 日期∧环境名词。
    #[test]
    fn gate_hits_literal_tool_name_and_date_event_nouns() {
        for t in [
            "调用 perception_search 工具获取昨日事件",
            "列出昨日事件",
            "昨天的感知事件",
            "列出昨天的事件",
            "perception_search",
        ] {
            assert!(might_perceive(t), "gate must fire on: {t}");
        }
        for t in [
            "这件事怎么办",
            "事件驱动架构",
            // 有日期无环境名词 / 感知动词 → 仍归 recall，不抢感知门。
            "昨天我做了啥",
            "天气怎么样",
        ] {
            assert!(!might_perceive(t), "gate must stay quiet on: {t}");
        }
    }

    #[test]
    fn execute_without_conn_is_unsupported_like_memory_search() {
        let p = PerceptionSearchProvider;
        assert_eq!(
            p.execute(&ToolCall {
                name: "perception_search".into(),
                args: serde_json::json!({})
            })
            .unwrap_err(),
            "unsupported"
        );
    }

    #[test]
    fn aggregates_apps_clipboard_and_downloads() {
        let _g = clock::pinned("2026-11-23T07:00:00Z"); // 本地 11-23 15:00
        let conn = mem();
        for _ in 0..3 {
            insert_perception(&conn, "2026-11-23T01:10:00+00:00", "app: Cursor");
        }
        insert_perception(&conn, "2026-11-23T02:30:00+00:00", "app: 微信");
        insert_perception(&conn, "2026-11-23T03:00:00+00:00", "app: 微信");
        insert_perception(
            &conn,
            "2026-11-23T03:05:00+00:00",
            "clipboard: https://example.com/very/long/link/that/exceeds/the/preview/budget",
        );
        insert_perception(
            &conn,
            "2026-11-23T02:00:00+00:00",
            "download: design-v2.pdf (2400000 bytes)",
        );
        // 窗口外的事件不许进来。
        insert_perception(&conn, "2026-11-20T02:00:00+00:00", "app: 旧应用");

        let p = PerceptionSearchProvider;
        let out = p
            .execute_with_conn(
                &conn,
                &ToolCall {
                    name: "perception_search".into(),
                    args: serde_json::json!({ "query": "今天在用什么应用" }),
                },
            )
            .unwrap();

        assert!(out.summary.contains("【11月23日"), "label: {}", out.summary);
        assert!(
            out.summary.contains("Cursor ×3"),
            "count desc: {}",
            out.summary
        );
        assert!(out.summary.contains("微信 ×2"), "{}", out.summary);
        assert!(out.summary.contains("剪贴板 1 条"), "{}", out.summary);
        assert!(out.summary.contains("下载 1 个"), "{}", out.summary);
        assert!(out.summary.contains("design-v2.pdf"), "{}", out.summary);
        assert!(
            !out.summary.contains("旧应用"),
            "out-of-window row: {}",
            out.summary
        );

        // 隐私硬约束：模型侧剪贴板只有 ≤24 字符预览。
        let pv_line = out
            .summary
            .lines()
            .find(|l| l.starts_with("剪贴板："))
            .unwrap();
        assert!(
            pv_line.contains("https://example.com/very"),
            "preview present: {pv_line}"
        );
        assert!(pv_line.contains('…'), "ellipsis marks the cut: {pv_line}");
        assert!(
            !pv_line.contains("preview/budget"),
            "full text must NOT reach the model: {pv_line}"
        );

        // full 是 JSON（/trace 结构化渲染），剪贴板全文只在 user 自己的 trace 里。
        let parsed: serde_json::Value = serde_json::from_str(&out.full).expect("full must be JSON");
        assert_eq!(parsed["perception_enabled"], true);
        assert_eq!(parsed["app_count"], 2);
        assert_eq!(parsed["apps"][0]["name"], "Cursor");
        assert_eq!(parsed["apps"][0]["count"], 3);
        assert_eq!(parsed["clipboard"][0]["ts"], "11-23 11:05");
        assert!(
            parsed["clipboard"][0]["text"]
                .as_str()
                .unwrap()
                .contains("preview/budget"),
            "full text belongs to the user's trace page only"
        );
        // summary 仍受预算钳制。
        assert!(out.summary.chars().count() <= SUMMARY_TOTAL_CHARS);
    }

    #[test]
    fn clipboard_preview_is_hard_capped_at_24_chars() {
        let long = "a".repeat(200);
        let pv = preview(&long, CLIPBOARD_PREVIEW_CHARS);
        assert_eq!(pv.chars().count(), CLIPBOARD_PREVIEW_CHARS + 1); // + ellipsis
        let short = preview("short", CLIPBOARD_PREVIEW_CHARS);
        assert_eq!(short, "short");
    }

    #[test]
    fn keyword_legs_filter_each_dimension() {
        let _g = clock::pinned("2026-11-23T07:00:00Z");
        let conn = mem();
        insert_perception(&conn, "2026-11-23T01:00:00+00:00", "app: Cursor");
        insert_perception(&conn, "2026-11-23T01:10:00+00:00", "app: 微信");
        insert_perception(
            &conn,
            "2026-11-23T02:00:00+00:00",
            "clipboard: cursor 配置备忘",
        );

        let p = PerceptionSearchProvider;
        let out = p
            .execute_with_conn(
                &conn,
                &ToolCall {
                    name: "perception_search".into(),
                    args: serde_json::json!({ "query": "今天在用 Cursor" }),
                },
            )
            .unwrap();
        assert!(
            out.summary.contains("Cursor"),
            "kw app kept: {}",
            out.summary
        );
        assert!(
            !out.summary.contains("微信"),
            "non-matching app dropped: {}",
            out.summary
        );
    }

    #[test]
    fn no_date_phrase_falls_back_to_trailing_24h_and_garbage_args_do_not_error() {
        let _g = clock::pinned("2026-11-23T07:00:00Z");
        let conn = mem();
        insert_perception(&conn, "2026-11-23T05:00:00+00:00", "app: bonsai");
        let p = PerceptionSearchProvider;
        let out = p
            .execute_with_conn(
                &conn,
                &ToolCall {
                    name: "perception_search".into(),
                    args: serde_json::json!({}),
                },
            )
            .unwrap();
        assert!(
            out.summary.contains("最近 24 小时"),
            "fallback label: {}",
            out.summary
        );
        assert!(out.summary.contains("bonsai"));

        // 坏日期对 → 落回 24h 兜底，不报错。
        let out2 = p
            .execute_with_conn(
                &conn,
                &ToolCall {
                    name: "perception_search".into(),
                    args: serde_json::json!({ "date_from": "11月23日", "date_to": "not-a-date" }),
                },
            )
            .unwrap();
        assert!(out2.summary.contains("bonsai"));
    }

    #[test]
    fn empty_window_and_explicit_dates_are_honest() {
        let _g = clock::pinned("2026-11-23T07:00:00Z");
        let conn = mem();
        let p = PerceptionSearchProvider;
        let out = p
            .execute_with_conn(
                &conn,
                &ToolCall {
                    name: "perception_search".into(),
                    args: serde_json::json!({ "query": "今天在用什么" }),
                },
            )
            .unwrap();
        assert!(out.summary.contains("没有感知记录"), "{}", out.summary);

        let out2 = p
            .execute_with_conn(
                &conn,
                &ToolCall {
                    name: "perception_search".into(),
                    args: serde_json::json!({ "date_from": "2026-11-22", "date_to": "2026-11-22" }),
                },
            )
            .unwrap();
        assert!(
            out2.summary.contains("11月22日"),
            "explicit window label: {}",
            out2.summary
        );
    }

    /// Off-collection is explained, never faked as "no records". Requires a
    /// FILE-backed conn so the PRAGMA path resolution finds perception.json.
    #[test]
    fn disabled_perception_is_explained_not_faked() {
        let dir = std::env::temp_dir().join(format!("bonsai_pst_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("mem.sqlite");
        let conn = Connection::open(&db_path).unwrap();
        db::init_schema_for_test(&conn).unwrap();
        crate::perception::save_config(
            &crate::perception::PerceptionConfig::default(),
            &dir.join("perception.json"),
        )
        .unwrap();

        let p = PerceptionSearchProvider;
        let out = p
            .execute_with_conn(
                &conn,
                &ToolCall {
                    name: "perception_search".into(),
                    args: serde_json::json!({ "query": "今天在用什么应用" }),
                },
            )
            .unwrap();
        assert!(out.summary.contains("感知采集没开"), "{}", out.summary);
        let parsed: serde_json::Value = serde_json::from_str(&out.full).unwrap();
        assert_eq!(parsed["perception_enabled"], false);
        drop(conn);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Registry single-source: the descriptor lives here and the settings
    /// page reads the same registry (agent_tools::builtin_tools).
    #[test]
    fn registry_carries_the_descriptor() {
        let reg = crate::agent_tools::builtin_tools();
        assert!(reg.iter().any(|d| d.name == "perception_search"));
        let d = reg.iter().find(|d| d.name == "perception_search").unwrap();
        assert_eq!(d.kind, ToolKind::Builtin);
        assert!(!d.remote);
        assert_eq!(d.access, ToolAccess::Read);
        // 校验器认这份 schema：query 可选、显式日期对可选。
        assert!(crate::agent_tools::validate_args(
            &d.detail,
            &serde_json::json!({ "query": "今天在用什么" })
        )
        .is_ok());
        assert!(crate::agent_tools::validate_args(
            &d.detail,
            &serde_json::json!({ "date_from": "2026-11-23", "date_to": "2026-11-23" })
        )
        .is_ok());
    }
