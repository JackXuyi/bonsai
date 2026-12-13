//! Dialogue pipeline tests (plan-dialogue-split T5).

use super::*;
use crate::face::FaceState;
use crate::generation;
use crate::memory::db;
use crate::memory::MemoryStore;
use crate::persona::eval::{DialogueBackend, MockBackend};
use crate::persona::parse_card;
use crate::persona::Persona;
use crate::relationship;
use rusqlite::Connection;

mod common;
mod prompt_summary;
mod pipeline_plan;
mod cloud_loop;
mod cloud_recover;
mod cloud_router;
mod local_builtin;
mod local_honesty;
mod trace_lock;

#[allow(unused_imports)]
use common::*;

fn card() -> Persona {
    parse_card(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/resources/persona.json"
    )))
    .expect("card parses")
}

fn mem() -> MemoryStore {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    // Unique file per call: tests run in parallel inside one process, and
    // a shared path lets one test's remove_file yank rows from another.
    let dir = std::env::temp_dir().join("bonsai-dialogue-test");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!(
        "test-{}-{}.sqlite3",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::SeqCst)
    ));
    MemoryStore::open(&path).unwrap()
}

/// Scoped direct access for assertions. NEVER hold the guard across a
/// `chat_turn*` call — the turn locks the store internally per phase
/// (2026-11-20 lock-narrowing), so a live guard would self-deadlock.
fn with_conn<T>(s: &MemoryStore, f: impl FnOnce(&Connection) -> T) -> T {
    let conn = s.write_guard().unwrap();
    f(&conn)
}

