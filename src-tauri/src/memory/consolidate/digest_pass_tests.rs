//! C2 digest_pass 测例（plan-memory-layers / plan-context §6.5）。

use super::{
    digest_pass, db, SETTING_DIGEST_MODEL, DIGEST_L2_MAX_CHARS,
};
use crate::memory::clock;
use rusqlite::Connection;

fn mem() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(db::SCHEMA).unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    conn
}

// ------------------------------------------------------ L2 digest（§6.5）

struct FakeClient {
    reply: Option<&'static str>,
    calls: std::sync::atomic::AtomicUsize,
}

impl FakeClient {
    fn new(reply: Option<&'static str>) -> Self {
        FakeClient {
            reply,
            calls: std::sync::atomic::AtomicUsize::new(0),
        }
    }
    fn calls(&self) -> usize {
        self.calls.load(std::sync::atomic::Ordering::SeqCst)
    }
}

impl crate::llm::ChatClient for FakeClient {
    fn chat(
        &self,
        _messages: &[crate::llm::Msg],
        _temperature: f64,
        _timeout: u64,
    ) -> Result<String, crate::llm::LlmError> {
        self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.reply
            .map(|s| s.to_string())
            .ok_or_else(|| crate::llm::LlmError::Decode("fake: no reply".into()))
    }
    fn chat_stream(
        &self,
        messages: &[crate::llm::Msg],
        temperature: f64,
        timeout: u64,
        _on_delta: &mut dyn FnMut(&str),
    ) -> Result<crate::llm::StreamOutcome, crate::llm::LlmError> {
        self.chat(messages, temperature, timeout)
            .map(crate::llm::StreamOutcome::from)
    }
    fn is_up(&self) -> bool {
        true
    }
}

/// 写入 ≥ Z 轮对话，使 `covered_turns` 满足 C2 门槛。
fn seed_covered(conn: &rusqlite::Connection, session: &str, n: usize) -> i64 {
    let mut last = 0i64;
    for i in 0..n {
        db::add_event_meta(
            conn,
            "dialogue",
            &format!("用户句{i}"),
            Some("user"),
            Some(session),
        )
        .unwrap();
        last = db::add_event_meta(
            conn,
            "dialogue",
            &format!("助手句{i}"),
            Some("assistant"),
            Some(session),
        )
        .unwrap();
    }
    last
}

/// 一个带摘要且已覆盖 ≥ Z 轮的会话（C2 可触发）。
fn store_with_digest(digest: &str) -> (crate::memory::MemoryStore, String) {
    let conn = mem();
    db::session_create(&conn, "s1", "封窗报价").unwrap();
    let z = crate::context::DIGEST_SECONDARY_AFTER_TURNS;
    let upto = seed_covered(&conn, "s1", z);
    db::session_set_digest(&conn, "s1", digest, upto).unwrap();
    (
        crate::memory::MemoryStore::from_connection(conn),
        "s1".to_string(),
    )
}

fn digest_of(store: &crate::memory::MemoryStore, id: &str) -> Option<String> {
    let conn = store.write_guard().unwrap();
    db::session_digest(&conn, id).unwrap().0
}

#[test]
fn digest_pass_is_off_unless_the_setting_says_local() {
    let _g = clock::pinned("2026-11-23T22:00:00Z");
    let (store, id) = store_with_digest("- [11-22] 问报价 → 给了估算");
    let client = FakeClient::new(Some("用户在看封窗报价。"));

    let report = digest_pass(&store, &client);

    assert!(!report.enabled, "默认关（D4）");
    assert_eq!(client.calls(), 0, "关着就不该花一次推理");
    assert_eq!(
        digest_of(&store, &id).as_deref(),
        Some("- [11-22] 问报价 → 给了估算")
    );
}

#[test]
fn digest_pass_rewrites_touched_sessions_when_enabled() {
    let _g = clock::pinned("2026-11-23T22:00:00Z");
    let (store, id) = store_with_digest("- [11-22] 问报价 → 给了估算");
    {
        let conn = store.write_guard().unwrap();
        db::set_setting(&conn, SETTING_DIGEST_MODEL, "local").unwrap();
    }
    let client = FakeClient::new(Some("  用户在比价封窗，倾向先做客厅阳台。  "));

    let report = digest_pass(&store, &client);

    assert!(report.enabled);
    assert_eq!(report.rewritten, 1);
    assert_eq!(report.skipped, 0);
    assert_eq!(
        digest_of(&store, &id).as_deref(),
        Some("用户在比价封窗，倾向先做客厅阳台。"),
        "C2 覆盖 C1，前后空白去掉"
    );
    // 防抖：二次 pass 同 upto 不再推理。
    let client2 = FakeClient::new(Some("不该写进去"));
    let again = digest_pass(&store, &client2);
    assert_eq!(again.rewritten, 0);
    assert_eq!(client2.calls(), 0);
    assert_eq!(
        digest_of(&store, &id).as_deref(),
        Some("用户在比价封窗，倾向先做客厅阳台。")
    );
}

#[test]
fn digest_pass_skips_when_covered_below_z() {
    let _g = clock::pinned("2026-11-23T22:00:00Z");
    let conn = mem();
    db::session_create(&conn, "s1", "短会话").unwrap();
    let upto = seed_covered(&conn, "s1", 3); // ≪ Z
    db::session_set_digest(&conn, "s1", "- [11-22] 短 → 答", upto).unwrap();
    db::set_setting(&conn, SETTING_DIGEST_MODEL, "local").unwrap();
    let store = crate::memory::MemoryStore::from_connection(conn);
    let client = FakeClient::new(Some("不该出现"));

    let report = digest_pass(&store, &client);
    assert!(report.enabled);
    assert_eq!(report.rewritten, 0);
    assert_eq!(client.calls(), 0);
    assert_eq!(
        digest_of(&store, "s1").as_deref(),
        Some("- [11-22] 短 → 答")
    );
}

#[test]
fn digest_pass_keeps_the_l1_text_when_the_model_fails() {
    let _g = clock::pinned("2026-11-23T22:00:00Z");
    let (store, id) = store_with_digest("- [11-22] 问报价 → 给了估算");
    {
        let conn = store.write_guard().unwrap();
        db::set_setting(&conn, SETTING_DIGEST_MODEL, "local").unwrap();
    }
    let client = FakeClient::new(None); // 超时 / 连不上

    let report = digest_pass(&store, &client);

    assert_eq!(report.rewritten, 0);
    assert_eq!(report.skipped, 1);
    assert_eq!(
        digest_of(&store, &id).as_deref(),
        Some("- [11-22] 问报价 → 给了估算"),
        "失败就留 L1，不重试、不清空"
    );
}

#[test]
fn digest_pass_clips_a_runaway_rewrite() {
    let _g = clock::pinned("2026-11-23T22:00:00Z");
    let (store, id) = store_with_digest("- [11-22] 问报价 → 给了估算");
    {
        let conn = store.write_guard().unwrap();
        db::set_setting(&conn, SETTING_DIGEST_MODEL, "local").unwrap();
    }
    let long: &'static str = Box::leak("很长的一句话。".repeat(80).into_boxed_str());
    let client = FakeClient::new(Some(long));

    let report = digest_pass(&store, &client);

    assert_eq!(report.rewritten, 1);
    let text = digest_of(&store, &id).expect("摘要应当被写回");
    assert!(
        text.chars().count() <= DIGEST_L2_MAX_CHARS,
        "L2 输出上限 300 字：{}",
        text.chars().count()
    );
}

