use rusqlite::Connection;

use super::*;
use crate::memory::db::init_schema_for_test;

mod extract;
mod unit;

fn mem() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    init_schema_for_test(&conn).unwrap();
    conn
}

fn snap(
    id: &str,
    status: &str,
    reply: &str,
    ok: usize,
    chain: &[&str],
    users: &[&str],
    crisis: bool,
) -> TaskSnap {
    TaskSnap {
        id: id.into(),
        status: status.into(),
        goal: id.into(),
        final_reply: Some(reply.into()),
        session_id: None,
        ok_tools: ok,
        chain: chain.iter().map(|s| (*s).into()).collect(),
        user_texts: users.iter().map(|s| (*s).into()).collect(),
        crisis,
    }
}

fn draft_json(name: &str, steps: &str, dont: &str) -> String {
    format!(
        r#"{{"skip":false,"kind":"methodology","layer":"planning","action":"add","target_id":"","name":"{name}","description":"当用户给出材料并要求整理成可复用产出时使用","when":"用户要按同一做法再做一次","principle":"先标出材料里真正缺的判断，只补这些缺口，够用即停，再按固定结构成文","steps":{steps},"pitfalls":["不要把这次的检索次数当成以后的固定步数"],"dont":{dont},"functional":[],"atomic":[]}}"#
    )
}

fn shot(id: &str, goal: &str, chain: &[&str]) -> TaskSnap {
    TaskSnap {
        id: id.into(),
        status: "done".into(),
        goal: goal.into(),
        final_reply: Some("完成了一份结果".into()),
        session_id: None,
        ok_tools: chain.len(),
        chain: chain.iter().map(|s| (*s).to_string()).collect(),
        user_texts: vec![goal.into()],
        crisis: false,
    }
}

struct Scripted(String);

impl crate::llm::ChatClient for Scripted {
    fn chat(
        &self,
        _: &[crate::llm::Msg],
        _: f64,
        _: u64,
    ) -> Result<String, crate::llm::LlmError> {
        Ok(self.0.clone())
    }
    fn chat_stream(
        &self,
        _: &[crate::llm::Msg],
        _: f64,
        _: u64,
        _: &mut dyn FnMut(&str),
    ) -> Result<crate::llm::StreamOutcome, crate::llm::LlmError> {
        Ok(crate::llm::StreamOutcome::default())
    }
    fn is_up(&self) -> bool {
        true
    }
    fn label(&self) -> String {
        "test".into()
    }
    fn chat_structured(
        &self,
        _: &[crate::llm::Msg],
        _: &serde_json::Value,
        _: f64,
        _: u64,
    ) -> Result<String, crate::llm::LlmError> {
        Ok(self.0.clone())
    }
}

fn seed_read_task(conn: &Connection, id: &str, goal: &str) {
    conn.execute(
        "INSERT INTO tasks (id, created_at, goal, status, final_reply)
         VALUES (?1, '2026-01-01T00:00:00+08:00', ?2, 'done', '已写好面试题')",
        rusqlite::params![id, goal],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO tool_calls (ts, tool, action, outcome, result_status, task_id, params_summary)
         VALUES ('2026-01-01T00:00:00+08:00', 'builtin', 'fs_read', 'ok', 'ok', ?1, '路径：/Users/a/简历.pdf')",
        rusqlite::params![id],
    )
    .unwrap();
}

fn temp_skills() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "bonsai-skill-gen-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
