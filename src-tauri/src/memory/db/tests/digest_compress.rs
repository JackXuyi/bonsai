//! plan-memory-layers：C1 轮数腿查询与 covered_turns。

use super::*;

#[test]
fn dialogue_turns_pending_compress_skips_keep_window() {
    let conn = mem();
    // 5 轮；keep=3 → 应压前 2 轮。
    for i in 0..5 {
        add_event_meta(
            &conn,
            "dialogue",
            &format!("问{i}"),
            Some("user"),
            Some("s1"),
        )
        .unwrap();
        add_event_meta(
            &conn,
            "dialogue",
            &format!("答{i}"),
            Some("assistant"),
            Some("s1"),
        )
        .unwrap();
    }
    let pending = dialogue_turns_pending_compress(&conn, "s1", 0, 3).unwrap();
    assert_eq!(pending.len(), 2);
    assert!(pending[0].user.contains("问0"));
    assert!(pending[1].user.contains("问1"));

    let upto = pending[0].upto_id;
    let again = dialogue_turns_pending_compress(&conn, "s1", upto, 3).unwrap();
    assert_eq!(again.len(), 1);
    assert!(again[0].user.contains("问1"));

    let empty = dialogue_turns_pending_compress(&conn, "s1", 0, 5).unwrap();
    assert!(empty.is_empty());
}

#[test]
fn digest_covered_turns_counts_assistants_upto() {
    let conn = mem();
    let mut last = 0i64;
    for i in 0..4 {
        add_event_meta(&conn, "dialogue", "u", Some("user"), Some("s1")).unwrap();
        last = add_event_meta(
            &conn,
            "dialogue",
            &format!("a{i}"),
            Some("assistant"),
            Some("s1"),
        )
        .unwrap();
    }
    assert_eq!(digest_covered_turns(&conn, "s1", 0).unwrap(), 0);
    assert_eq!(digest_covered_turns(&conn, "s1", last).unwrap(), 4);
    let third = dialogue_turns_meta(&conn, "s1", 4).unwrap()[2].upto_id;
    assert_eq!(digest_covered_turns(&conn, "s1", third).unwrap(), 3);
}
