//! Split mcp_admin tests (plan-line-budget-split/v1).

use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use crate::agent_tools::{
    mask_secrets, ApprovalDecision, ApprovalGate, ToolCall, ToolDescriptor, ToolKind, ToolOutput,
    ToolProvider,
};
use crate::memory::db;

use super::connect::connect_and_cache;
use super::servers::{
    delete_server, insert_server, list_raw, row_from, update_server, view, McpServerRow, RawRow,
};
use super::*;

fn mem() -> Connection {
    db::open(&{
        let dir = std::env::temp_dir().join("bonsai-mcp-admin-test");
        std::fs::create_dir_all(&dir).unwrap();
        dir.join(format!(
            "t-{}-{}.sqlite3",
            std::process::id(),
            crate::mcp_admin::servers::SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
        ))
    })
    .unwrap()
}

/// Store-backed twin for tests that go through `execute_audited` (it
/// locks the store internally — 2026-11-20 lock-narrowing).
fn mem_store() -> crate::memory::MemoryStore {
    let dir = std::env::temp_dir().join("bonsai-mcp-admin-test");
    std::fs::create_dir_all(&dir).unwrap();
    crate::memory::MemoryStore::open(&dir.join(format!(
        "s-{}-{}.sqlite3",
        std::process::id(),
        crate::mcp_admin::servers::SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
    )))
    .unwrap()
}

fn with_conn<T>(s: &crate::memory::MemoryStore, f: impl FnOnce(&Connection) -> T) -> T {
    let conn = s.write_guard().unwrap();
    f(&conn)
}

fn hdrs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

// cross-module helpers (mcp_discover tests share the temp-db pattern)
pub(crate) fn mem_conn() -> Connection {
    mem()
}

pub(crate) fn next_seq() -> u32 {
    crate::mcp_admin::servers::SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
}

pub(crate) fn view_for_test(row: &RawRow, conn: &Connection) -> McpServerRow {
    view(row, conn, None)
}

mod crud;
mod access;
mod cache_skills;
