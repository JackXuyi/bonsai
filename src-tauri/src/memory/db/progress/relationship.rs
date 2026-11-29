use rusqlite::{params, Connection};

use crate::memory::clock;

// ------------------------------------------------- relationship (plan §3.3)

#[derive(Debug, Clone)]
pub struct RelationshipState {
    pub stage: i64,
    pub stage_since: Option<String>,
    pub cold_since: Option<String>,
    pub last_tick_date: Option<String>,
}

/// One day of understanding evidence (plan §3.2). `score` is derived by
/// `relationship::score_day` — it exists here only as an audit column and is
/// NEVER returned to the frontend.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DayEvidence {
    pub present: i64,
    pub hits: i64,
    pub misses: i64,
    pub disagreements: i64,
    pub shut_ups: i64,
    pub score: i64,
}

pub fn relationship_state(conn: &Connection) -> rusqlite::Result<Option<RelationshipState>> {
    let mut stmt = conn.prepare(
        "SELECT stage, stage_since, cold_since, last_tick_date FROM relationship WHERE id = 1",
    )?;
    let mut rows = stmt.query_map([], |row| {
        Ok(RelationshipState {
            stage: row.get(0)?,
            stage_since: row.get(1)?,
            cold_since: row.get(2)?,
            last_tick_date: row.get(3)?,
        })
    })?;
    rows.next().transpose()
}

/// Ensure the single row exists. Unlike `ensure_growth` there is no anchor to
/// backfill — the relationship timeline reuses `growth.born_at`.
pub fn ensure_relationship(conn: &Connection) -> rusqlite::Result<RelationshipState> {
    if let Some(s) = relationship_state(conn)? {
        return Ok(s);
    }
    conn.execute(
        "INSERT OR IGNORE INTO relationship (id, stage) VALUES (1, 0)",
        [],
    )?;
    Ok(RelationshipState {
        stage: 0,
        stage_since: None,
        cold_since: None,
        last_tick_date: None,
    })
}

/// Monotonic stage write (the WHERE re-asserts invariant 1: never rewinds).
pub fn set_relationship_stage(conn: &Connection, stage: i64) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE relationship SET stage = ?1, stage_since = ?2 WHERE id = 1 AND stage < ?1",
        params![stage, clock::now_iso()],
    )?;
    Ok(())
}

/// `Some(iso)` = went cold; `None` = warmed up. Same double-write guard as
/// `set_dormant`: the first cold stamp wins until it actually thaws.
pub fn set_relationship_cold(conn: &Connection, since: Option<&str>) -> rusqlite::Result<usize> {
    match since {
        Some(iso) => conn.execute(
            "UPDATE relationship SET cold_since = ?1 WHERE id = 1 AND cold_since IS NULL",
            params![iso],
        ),
        None => conn.execute(
            "UPDATE relationship SET cold_since = NULL WHERE id = 1 AND cold_since IS NOT NULL",
            [],
        ),
    }
}

pub fn set_relationship_tick_date(conn: &Connection, date: &str) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE relationship SET last_tick_date = ?1 WHERE id = 1",
        params![date],
    )?;
    Ok(())
}

/// Recompute-then-store for one local day. Idempotent by construction: the
/// caller derives `ev` from source tables every time, so a second call with
/// unchanged sources writes the same numbers.
pub fn upsert_progress(conn: &Connection, date: &str, ev: &DayEvidence) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO relationship_progress
             (date, present, hits, misses, disagreements, shut_ups, score, computed_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(date) DO UPDATE SET
             present = excluded.present,
             hits = excluded.hits,
             misses = excluded.misses,
             disagreements = excluded.disagreements,
             shut_ups = excluded.shut_ups,
             score = excluded.score,
             computed_at = excluded.computed_at",
        params![
            date,
            ev.present,
            ev.hits,
            ev.misses,
            ev.disagreements,
            ev.shut_ups,
            ev.score,
            clock::now_iso()
        ],
    )?;
    Ok(())
}

pub fn progress_on_day(conn: &Connection, date: &str) -> rusqlite::Result<Option<DayEvidence>> {
    let mut stmt = conn.prepare(
        "SELECT present, hits, misses, disagreements, shut_ups, score
         FROM relationship_progress WHERE date = ?1",
    )?;
    let mut rows = stmt.query_map(params![date], |row| {
        Ok(DayEvidence {
            present: row.get(0)?,
            hits: row.get(1)?,
            misses: row.get(2)?,
            disagreements: row.get(3)?,
            shut_ups: row.get(4)?,
            score: row.get(5)?,
        })
    })?;
    rows.next().transpose()
}

/// Cumulative evidence BEFORE `date` — today never counts, so a single hit
/// cannot promote the relationship mid-day (plan §3.3).
pub fn progress_sum_before(conn: &Connection, date: &str) -> rusqlite::Result<i64> {
    conn.query_row(
        "SELECT COALESCE(SUM(score), 0) FROM relationship_progress WHERE date < ?1",
        params![date],
        |r| r.get(0),
    )
}

/// Cumulative evidence in the half-open window `[from, before)` — the rolling
/// 30-day view used by the promotion rule (plan §3.3).
pub fn progress_sum_between(conn: &Connection, from: &str, before: &str) -> rusqlite::Result<i64> {
    conn.query_row(
        "SELECT COALESCE(SUM(score), 0) FROM relationship_progress
         WHERE date >= ?1 AND date < ?2",
        params![from, before],
        |r| r.get(0),
    )
}

pub fn add_relationship_log(conn: &Connection, stage: i64, note: &str) -> rusqlite::Result<i64> {
    add_relationship_log_kind(conn, "stage", stage, note)
}

pub fn add_relationship_log_kind(
    conn: &Connection,
    kind: &str,
    stage: i64,
    note: &str,
) -> rusqlite::Result<i64> {
    conn.execute(
        "INSERT INTO relationship_log (kind, stage, unlocked_at, note) VALUES (?1, ?2, ?3, ?4)",
        params![kind, stage, clock::now_iso(), note],
    )?;
    Ok(conn.last_insert_rowid())
}

/// (id, kind, stage, note) — oldest first, un-announced only.
pub fn pending_relationship_logs(
    conn: &Connection,
) -> rusqlite::Result<Vec<(i64, String, i64, String)>> {
    let mut stmt = conn.prepare(
        "SELECT id, kind, stage, note FROM relationship_log
         WHERE notified_at IS NULL ORDER BY id ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, i64>(2)?,
            row.get::<_, String>(3)?,
        ))
    })?;
    rows.collect()
}

pub fn mark_relationship_notified(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    let n = conn.execute(
        "UPDATE relationship_log SET notified_at = ?1 WHERE id = ?2 AND notified_at IS NULL",
        params![clock::now_iso(), id],
    )?;
    Ok(n > 0)
}

