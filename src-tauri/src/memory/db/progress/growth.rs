use rusqlite::{params, Connection};

use crate::memory::clock;

// ------------------------------------------------- form-line growth
// (docs/zh/plan-morph.md §3.2)

#[derive(Debug, Clone)]
pub struct GrowthState {
    pub born_at: String,
    pub stage: i64,
    pub last_tick_date: Option<String>,
    pub dormant_since: Option<String>,
}

/// The single growth row, if it exists yet.
pub fn growth_state(conn: &Connection) -> rusqlite::Result<Option<GrowthState>> {
    let mut stmt = conn
        .prepare("SELECT born_at, stage, last_tick_date, dormant_since FROM growth WHERE id = 1")?;
    let mut rows = stmt.query_map([], |row| {
        Ok(GrowthState {
            born_at: row.get(0)?,
            stage: row.get(1)?,
            last_tick_date: row.get(2)?,
            dormant_since: row.get(3)?,
        })
    })?;
    rows.next().transpose()
}

/// Ensure the growth row exists, anchoring `born_at` to the earliest event
/// (plan open question 3: existing users don't restart the clock — "it has
/// actually been with you for N days" is the stronger first impression).
/// The anchor is written once and never changed afterwards.
pub fn ensure_growth(conn: &Connection) -> rusqlite::Result<GrowthState> {
    if let Some(s) = growth_state(conn)? {
        return Ok(s);
    }
    let earliest: Option<String> = conn
        .query_row("SELECT MIN(ts) FROM events", [], |r| r.get(0))
        .ok()
        .flatten();
    let born_at = earliest.unwrap_or_else(|| clock::now_iso());
    conn.execute(
        "INSERT INTO growth (id, born_at, stage) VALUES (1, ?1, 0)",
        params![born_at],
    )?;
    Ok(GrowthState {
        born_at,
        stage: 0,
        last_tick_date: None,
        dormant_since: None,
    })
}

pub fn set_growth_stage(conn: &Connection, stage: i64) -> rusqlite::Result<()> {
    // Guarded by `stage > ?2` at the call site; the WHERE re-asserts the
    // monotonicity invariant (stage only ever increases).
    conn.execute(
        "UPDATE growth SET stage = ?1 WHERE id = 1 AND stage < ?1",
        params![stage],
    )?;
    Ok(())
}

pub fn set_growth_tick_date(conn: &Connection, date: &str) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE growth SET last_tick_date = ?1 WHERE id = 1",
        params![date],
    )?;
    Ok(())
}

/// `Some(iso)` = went dormant; `None` = woke up. Never overwrites an
/// existing dormant_since with another one (first sleep wins until wake).
pub fn set_dormant(conn: &Connection, since: Option<&str>) -> rusqlite::Result<usize> {
    match since {
        Some(iso) => conn.execute(
            "UPDATE growth SET dormant_since = ?1 WHERE id = 1 AND dormant_since IS NULL",
            params![iso],
        ),
        None => conn.execute(
            "UPDATE growth SET dormant_since = NULL WHERE id = 1 AND dormant_since IS NOT NULL",
            [],
        ),
    }
}

pub fn add_growth_log(conn: &Connection, stage: i64, note: &str) -> rusqlite::Result<i64> {
    conn.execute(
        "INSERT INTO growth_log (stage, unlocked_at, note) VALUES (?1, ?2, ?3)",
        params![stage, clock::now_iso(), note],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Un-announced unlocks (oldest first) — the window-open announcement queue.
pub fn pending_growth_logs(conn: &Connection) -> rusqlite::Result<Vec<(i64, i64, String)>> {
    let mut stmt = conn.prepare(
        "SELECT id, stage, note FROM growth_log
         WHERE notified_at IS NULL ORDER BY id ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    rows.collect()
}

/// Idempotent announcement: only a row with notified_at still NULL is
/// marked, so a double window-open cannot announce twice.
pub fn mark_growth_notified(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    let n = conn.execute(
        "UPDATE growth_log SET notified_at = ?1 WHERE id = ?2 AND notified_at IS NULL",
        params![clock::now_iso(), id],
    )?;
    Ok(n > 0)
}

