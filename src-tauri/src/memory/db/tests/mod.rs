//! Split colocated DB tests (plan-line-budget-split/v1).


use rusqlite::{params, Connection};

use super::*;
use crate::memory::clock;

fn mem() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(SCHEMA).unwrap();
    conn
}

fn all_events(conn: &Connection) -> Vec<EventRow> {
    unconsumed_events(conn, "1970-01-01T00:00:00Z", "2999-01-01T00:00:00Z").unwrap()
}

mod schema_events;
mod dialogue_bubbles;
mod digest_compress;
mod progress_audit;
mod chat_trace;
