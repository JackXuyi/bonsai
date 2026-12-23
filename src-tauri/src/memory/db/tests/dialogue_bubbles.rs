use super::*;

#[test]
fn dialogue_bubbles_flat_ordered_and_session_scoped() {
    let conn = mem();
    add_event_meta(&conn, "dialogue", "早上好", Some("user"), Some("default")).unwrap();
    add_event_meta(
        &conn,
        "dialogue",
        "早。今天有雨。",
        Some("assistant"),
        Some("default"),
    )
    .unwrap();
    add_event_meta(&conn, "dialogue", "明天呢？", Some("user"), Some("default")).unwrap();
    // noise: non-dialogue + other session — must be excluded.
    add_event_meta(&conn, "perception", "窗口打开", None, None).unwrap();
    add_event_meta(&conn, "dialogue", "别的会话", Some("user"), Some("other")).unwrap();

    let rows = dialogue_bubbles(&conn, "default", 50, None).unwrap();
    assert_eq!(
        rows.len(),
        3,
        "flat rows: proactive/reply-less kept, noise dropped"
    );
    assert_eq!(rows[0].role, "user");
    assert_eq!(rows[0].content, "早上好");
    assert_eq!(rows[2].role, "user");
    assert!(rows[1].ts.contains("20"), "ts carried from events");

    let capped = dialogue_bubbles(&conn, "default", 2, None).unwrap();
    assert_eq!(capped.len(), 2);
    assert_eq!(
        capped[0].content, "早。今天有雨。",
        "limit takes the newest, oldest first out"
    );

    // Pagination cursor: capped = [id2, id3]; page before id2 → only id1.
    let page2 = dialogue_bubbles(&conn, "default", 2, Some(capped[0].id)).unwrap();
    assert_eq!(page2.len(), 1);
    assert_eq!(
        page2[0].content, "早上好",
        "cursor returns strictly older rows"
    );
    let page1_only = dialogue_bubbles(&conn, "default", 1, Some(rows[2].id)).unwrap();
    assert_eq!(page1_only.len(), 1);
    assert_eq!(
        page1_only[0].content, "早。今天有雨。",
        "cursor excludes itself and everything after"
    );
}

#[test]
fn dialogue_bubbles_carry_blocks_for_assistant_rows_and_ignore_bad_json() {
    let conn = mem();
    add_event_meta(&conn, "dialogue", "问一", Some("user"), Some("default")).unwrap();
    let a1 = add_event_meta(&conn, "dialogue", "答一", Some("assistant"), Some("default")).unwrap();
    conn.execute(
        "INSERT INTO turn_trace
           (session_id, assistant_event_id, kind, model_used, blocks_json, ts)
         VALUES ('default', ?1, 'model', 1, ?2, '2026-12-01T00:00:00Z')",
        params![
            a1,
            r#"[{"kind":"web_hits","query":"q","hits":[{"title":"t","url":"https://e.com","snippet":"s"}]}]"#
        ],
    )
    .unwrap();
    add_event_meta(&conn, "dialogue", "问二", Some("user"), Some("default")).unwrap();
    let a2 = add_event_meta(&conn, "dialogue", "答二", Some("assistant"), Some("default")).unwrap();
    conn.execute(
        "INSERT INTO turn_trace
           (session_id, assistant_event_id, kind, model_used, blocks_json, ts)
         VALUES ('default', ?1, 'model', 1, '{broken', '2026-12-01T00:01:00Z')",
        params![a2],
    )
    .unwrap();

    let rows = dialogue_bubbles(&conn, "default", 50, None).unwrap();
    assert_eq!(rows.len(), 4);
    assert!(rows[0].blocks.is_none(), "user rows never carry cards");
    let blocks = rows[1].blocks.as_ref().expect("assistant row has blocks");
    assert_eq!(blocks.len(), 1);
    let json = serde_json::to_value(&blocks[0]).unwrap();
    assert_eq!(json["kind"], "web_hits");
    assert_eq!(json["hits"][0]["url"], "https://e.com");
    assert!(rows[2].blocks.is_none());
    assert!(
        rows[3].blocks.is_none(),
        "unparseable blocks_json degrades to no card, not a failed page"
    );

    // 向上分页走同一查询：旧页的助手行也带 blocks。
    let older = dialogue_bubbles(&conn, "default", 2, Some(rows[2].id)).unwrap();
    assert_eq!(older.len(), 2);
    assert!(older[1].blocks.is_some());
}

