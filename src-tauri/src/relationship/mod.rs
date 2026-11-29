//! P2 item 1 — the relationship line (docs/zh/plan-relationship.md).
//!
//! The plant changes SHAPE in the first week (morph.rs). The relationship
//! changes how it TALKS from day 9 on: 拘谨 → 熟络 → 会顶嘴. It advances on
//! **understanding accuracy**, not time and not check-ins (report §6.3
//! decision 2): the only evidence is "it guessed right what you were up to,
//! and you let it guess".
//!
//! Invariants (plan §3.4):
//! - Stage only increases. Going cold lowers the *temperature*, never the stage.
//! - Evidence is RECOMPUTED daily from predictions + events, never accumulated
//!   by a counter — same sources, same score (replayable, self-correcting).
//! - The numeric score NEVER leaves this process: no API field, no UI, no log.
//! - `shut_up` never subtracts points: clicking "别烦我" is the user exercising
//!   control, and punishing it trains them to stop giving feedback. It only
//!   pauses promotion for a while (better silent than annoying).

use chrono::{DateTime, Duration, NaiveDate, TimeZone, Utc};
use rusqlite::Connection;
use serde::Serialize;

use crate::memory::clock;
use crate::memory::db;

/// (min_day, min_cumulative_evidence) per stage. Both must hold — time only
/// provides the window, never the progress (plan §3.1).
pub const STAGE_THRESHOLDS: [(i64, i64); 3] = [(0, 0), (9, 12), (22, 30)];

pub const STAGE_NAMES: [&str; 3] = ["拘谨", "熟络", "会顶嘴"];

/// Days without any activity before the "rusty" mood sets in. Only applies
/// once there is something to be rusty about (stage >= 1).
pub const COLD_AFTER_DAYS: i64 = 7;

/// Recent back-off above this rate pauses promotion (plan §3.4).
pub const BACKOFF_PAUSE_RATE: f64 = 0.10;

/// Window for both the back-off rate and the cumulative evidence.
pub const EVIDENCE_WINDOW_DAYS: i64 = 30;
pub const BACKOFF_WINDOW_DAYS: i64 = 7;

/// The "first refusal" moment is only eligible this soon after R2 unlocks.
pub const FIRST_REFUSAL_WINDOW_DAYS: i64 = 7;

/// "The user is around" — same definition as the form line. Derived events
/// (disagreement / relationship_*) are deliberately excluded: counting our
/// own writes as activity would mean "keeping itself company", and the plant
/// already taught us this lesson with `face_state`.
pub const ACTIVITY_KINDS: &[&str] = &[
    "dialogue",
    "perception",
    "prediction_asked",
    "prediction_feedback",
];

// ---------------------------------------------------------------- derivation

/// Daily evidence score (plan §3.2). Three positive signals, each capped at
/// +1; one gentle negative capped at -1. `shut_ups` never subtracts.
pub fn score_day(present: bool, hits: i64, misses: i64, disagreements: i64, shut_ups: i64) -> i64 {
    let mut s = 0;
    if present {
        s += 1;
    }
    if hits > 0 {
        s += 1;
    }
    if disagreements > 0 && shut_ups == 0 {
        s += 1;
    }
    if misses > 0 {
        s -= 1;
    }
    s
}

/// Pure promotion rule: BOTH the day threshold and the cumulative evidence
/// must be met. `cum` excludes today (plan §3.3) — one lucky guess at noon
/// must not promote the relationship mid-day.
pub fn derive_stage(day_index: i64, cum: i64) -> i64 {
    let mut stage = 0;
    for (i, (min_day, min_cum)) in STAGE_THRESHOLDS.iter().enumerate() {
        if day_index >= *min_day && cum >= *min_cum {
            stage = i as i64;
        }
    }
    stage
}

/// The prompt-facing mode. Cold overrides the stage: a rusty friend talks
/// politely again without the relationship actually rewinding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipMode {
    Reserved,
    Familiar,
    Direct,
    Rusty,
}

impl RelationshipMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            RelationshipMode::Reserved => "reserved",
            RelationshipMode::Familiar => "familiar",
            RelationshipMode::Direct => "direct",
            RelationshipMode::Rusty => "rusty",
        }
    }
}

pub fn mode_of(stage: i64, cold: bool) -> RelationshipMode {
    if cold {
        return RelationshipMode::Rusty;
    }
    match stage {
        0 => RelationshipMode::Reserved,
        1 => RelationshipMode::Familiar,
        _ => RelationshipMode::Direct,
    }
}

/// Read-only convenience for the prompt layer (one query per chat turn).
pub fn current_mode(conn: &Connection) -> RelationshipMode {
    let state = db::relationship_state(conn).ok().flatten();
    let stage = state.as_ref().map(|s| s.stage).unwrap_or(0);
    let cold = state
        .as_ref()
        .map(|s| s.cold_since.is_some())
        .unwrap_or(false);
    mode_of(stage, cold)
}

/// Announcement wording. `from` matters only for the old-user backfill case
/// (0 → 2 in a single tick), which must sound like "we've been at this a
/// while", not like a double unlock.
fn announcement(from: i64, to: i64, day_index: i64) -> String {
    if from == 0 && to >= 2 {
        return "其实我们已经处了一阵子了。行吧，那就不绕弯了。".into();
    }
    let variant = (day_index.max(0) as usize) % 2;
    match (to, variant) {
        (1, 0) => "处了一阵子了。你几点犯困，我差不多摸清了。".into(),
        (1, _) => "熟了点了。以后我不总问「在吗」了。".into(),
        (2, 0) => "行吧，混熟了。以后你说错我直接讲，不绕。".into(),
        _ => "想明白了——光顺着你没意思。有不同意见我就说。".into(),
    }
}

// ---------------------------------------------------------------- evidence

/// One local day's raw evidence, derived fresh from the source tables.
pub fn day_evidence(
    conn: &Connection,
    day: NaiveDate,
    now_local: DateTime<chrono::Local>,
) -> rusqlite::Result<db::DayEvidence> {
    // Predictions carry their own local `date` column — no parsing needed.
    let (hits, misses, shut_ups): (i64, i64, i64) = conn.query_row(
        "SELECT
            COALESCE(SUM(CASE WHEN feedback = 'hit' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN feedback = 'miss' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN feedback = 'shut_up' THEN 1 ELSE 0 END), 0)
         FROM predictions WHERE date = ?1",
        rusqlite::params![day.to_string()],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;

    // Events only carry an RFC3339 UTC stamp — convert the local day to a
    // UTC half-open range and let SQL filter, then judge kinds in Rust.
    let start = local_midnight(day, now_local.offset()).to_rfc3339();
    let end = local_midnight(day + Duration::days(1), now_local.offset()).to_rfc3339();
    let mut stmt = conn.prepare(
        "SELECT kind FROM events
         WHERE ts >= ?1 AND ts < ?2
           AND kind IN ('dialogue', 'prediction_feedback', 'disagreement')",
    )?;
    let mut present = false;
    let mut disagreements = 0i64;
    let rows = stmt.query_map(rusqlite::params![start, end], |r| r.get::<_, String>(0))?;
    for kind in rows {
        match kind?.as_str() {
            "dialogue" | "prediction_feedback" => present = true,
            "disagreement" => disagreements += 1,
            _ => {}
        }
    }

    Ok(db::DayEvidence {
        present: i64::from(present),
        hits,
        misses,
        disagreements,
        shut_ups,
        score: score_day(present, hits, misses, disagreements, shut_ups),
    })
}

fn local_midnight(day: NaiveDate, offset: &chrono::FixedOffset) -> DateTime<Utc> {
    let naive = day.and_hms_opt(0, 0, 0).expect("midnight is always valid");
    offset
        .from_local_datetime(&naive)
        .earliest()
        .map(|t| t.with_timezone(&Utc))
        .unwrap_or_else(Utc::now)
}

/// `shut_up / asked` over the last `days` — parsed in Rust because mixing
/// RFC3339 strings with SQLite datetime() has burned us before.
pub fn backoff_rate_recent(
    conn: &Connection,
    now_local: DateTime<chrono::Local>,
    days: i64,
) -> rusqlite::Result<Option<f64>> {
    let cutoff = now_local.with_timezone(&Utc) - Duration::days(days);
    let mut stmt =
        conn.prepare("SELECT asked_at, feedback FROM predictions WHERE asked_at IS NOT NULL")?;
    let rows = stmt.query_map([], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
    })?;
    let (mut asked, mut shut) = (0usize, 0usize);
    for row in rows {
        let (asked_at, feedback) = row?;
        let Ok(t) = DateTime::parse_from_rfc3339(&asked_at) else {
            continue;
        };
        if t.with_timezone(&Utc) >= cutoff {
            asked += 1;
            if feedback.as_deref() == Some("shut_up") {
                shut += 1;
            }
        }
    }
    if asked == 0 {
        Ok(None)
    } else {
        Ok(Some(shut as f64 / asked as f64))
    }
}

/// Recompute + store the last `days` days (plan §3.7 backfill). Idempotent by
/// construction, so it also runs on every boot as a self-healing pass: the
/// window rolls forward and any stale day gets corrected from the sources.
pub fn backfill(
    conn: &Connection,
    now_local: DateTime<chrono::Local>,
    days: i64,
) -> rusqlite::Result<usize> {
    let today = now_local.date_naive();
    let mut n = 0;
    for back in 0..days {
        let day = today - Duration::days(back);
        let ev = day_evidence(conn, day, now_local)?;
        db::upsert_progress(conn, &day.to_string(), &ev)?;
        n += 1;
    }
    Ok(n)
}

// ---------------------------------------------------------------- tick

#[derive(Debug, Default, PartialEq)]
pub struct TickOutcome {
    /// (stage, note) when a new stage unlocked this tick.
    pub unlocked: Option<(i64, String)>,
    /// Some(true) = went cold · Some(false) = warmed up · None = no change.
    pub cold_changed: Option<bool>,
    pub stage: i64,
    pub day_index: i64,
    pub paused: bool,
}

pub fn tick(
    conn: &Connection,
    now_local: DateTime<chrono::Local>,
) -> rusqlite::Result<TickOutcome> {
    let state = db::ensure_relationship(conn)?;
    let today = now_local.format("%Y-%m-%d").to_string();
    let today_naive = now_local.date_naive();
    let mut out = TickOutcome {
        stage: state.stage,
        ..Default::default()
    };

    // ① Recompute today's evidence on EVERY tick. Sources unchanged → same
    //    row (idempotent); sources changed → the day corrects itself.
    let ev = day_evidence(conn, today_naive, now_local)?;
    db::upsert_progress(conn, &today, &ev)?;

    // ② Promotion: once per local day, double condition, pause on back-off.
    if state.last_tick_date.as_deref() != Some(today.as_str()) {
        let growth = db::ensure_growth(conn)?;
        let di = crate::morph::day_index(&growth.born_at, now_local);
        let from = today_naive - Duration::days(EVIDENCE_WINDOW_DAYS);
        let cum = db::progress_sum_between(conn, &from.to_string(), &today)?;
        let backoff = backoff_rate_recent(conn, now_local, BACKOFF_WINDOW_DAYS)?.unwrap_or(0.0);

        out.day_index = di;
        out.paused = backoff > BACKOFF_PAUSE_RATE;

        if !out.paused {
            let target = derive_stage(di, cum);
            if target > state.stage {
                let note = announcement(state.stage, target, di);
                db::set_relationship_stage(conn, target)?;
                db::add_relationship_log(conn, target, &note)?;
                db::add_event(
                    conn,
                    "relationship_stage",
                    &format!("{{\"stage\":{target},\"day\":{di}}}"),
                )?;
                out.unlocked = Some((target, note));
            }
        }
        db::set_relationship_tick_date(conn, &today)?;
        out.stage = db::relationship_state(conn)?
            .map(|s| s.stage)
            .unwrap_or(state.stage);
    } else {
        let growth = db::ensure_growth(conn)?;
        out.day_index = crate::morph::day_index(&growth.born_at, now_local);
    }

    // ③ Cold: only meaningful once there is a relationship (stage >= 1).
    //    A brand-new install is "polite", not "abandoned" — same guard as
    //    the form line's dormancy.
    let cutoff = (now_local.with_timezone(&Utc) - Duration::days(COLD_AFTER_DAYS)).to_rfc3339();
    let kinds = ACTIVITY_KINDS
        .iter()
        .map(|k| format!("'{k}'"))
        .collect::<Vec<_>>()
        .join(", ");
    let active: i64 = conn.query_row(
        &format!("SELECT COUNT(*) FROM events WHERE ts >= ?1 AND kind IN ({kinds})"),
        rusqlite::params![cutoff],
        |r| r.get(0),
    )?;
    let historical: i64 = conn.query_row(
        &format!("SELECT COUNT(*) FROM events WHERE ts < ?1 AND kind IN ({kinds})"),
        rusqlite::params![cutoff],
        |r| r.get(0),
    )?;
    let cold = out.stage >= 1 && active == 0 && historical > 0;
    let changed = if cold {
        db::set_relationship_cold(conn, Some(&clock::now_iso()))? > 0
    } else {
        db::set_relationship_cold(conn, None)? > 0
    };
    if changed {
        out.cold_changed = Some(cold);
        db::add_event(conn, "relationship_cold", if cold { "on" } else { "off" })?;
    }
    Ok(out)
}

// ---------------------------------------------------------------- first refusal

/// Called when the anti-sycophancy filter sees a HEDGED disagreement — the
/// model wanted to push back but softened it. If this happens inside the
/// 7-day window after R2 and the user did not wave it off that day, it is
/// the moment the relationship becomes real: "I wanted to agree, then
/// thought better of it." Fires at most once, ever.
pub fn maybe_first_refusal(
    conn: &Connection,
    now_local: DateTime<chrono::Local>,
) -> rusqlite::Result<bool> {
    let Some(state) = db::relationship_state(conn)? else {
        return Ok(false);
    };
    if state.stage < 2 {
        return Ok(false);
    }
    let Some(since) = state.stage_since.as_deref() else {
        return Ok(false);
    };
    let Ok(since) = DateTime::parse_from_rfc3339(since) else {
        return Ok(false);
    };
    if now_local.with_timezone(&Utc) - since.with_timezone(&Utc)
        > Duration::days(FIRST_REFUSAL_WINDOW_DAYS)
    {
        return Ok(false);
    }
    // Only once, ever.
    let done: i64 = conn.query_row(
        "SELECT COUNT(*) FROM relationship_log WHERE kind = 'first_refusal'",
        [],
        |r| r.get(0),
    )?;
    if done > 0 {
        return Ok(false);
    }
    // The user must not have waved anything off that day.
    let ev = day_evidence(conn, now_local.date_naive(), now_local)?;
    if ev.shut_ups > 0 {
        return Ok(false);
    }
    db::add_relationship_log_kind(
        conn,
        "first_refusal",
        2,
        "我今天本来想顺着你说，想了想——不。",
    )?;
    Ok(true)
}

// ---------------------------------------------------------------- spawn

/// Poll thread: every 60s, one relationship tick + a rolling backfill on
/// boot so a long absence is recomputed honestly.
pub fn spawn(app: tauri::AppHandle) {
    use tauri::Manager;
    // T5 §5.6/A9 + plan-loop-supervisor：双层守卫；CAP 留痕；D1 有界复活。
    crate::failure::spawn_guarded("relationship", move || {
        crate::failure::try_register(&app, "relationship");
        let mut booted = false;
        let mut pg = crate::failure::PanicGuard::new("relationship");
        loop {
            std::thread::sleep(std::time::Duration::from_secs(60));
            crate::failure::try_heartbeat(&app, "relationship");
            let Some(store) = app.try_state::<crate::memory::MemoryStore>() else {
                continue;
            };
            let Ok(conn) = store.inner().write_guard() else {
                continue;
            };
            let now = chrono::Local::now();
            let ability_boot = !booted;
            if !booted {
                booted = true;
                let _ = backfill(&conn, now, EVIDENCE_WINDOW_DAYS);
            }
            let _ = pg.tick(|| {
                // P4-4：能力线共跑（不新开 loop；LOOP_NAMES 仍为 8）。
                let ability_payload =
                    crate::ability::cotick_with_relationship(&conn, now, ability_boot);
                let rel_payload = match tick(&conn, now) {
                    Ok(out) if out.unlocked.is_some() || out.cold_changed.is_some() => {
                        Some(status_payload(&conn))
                    }
                    _ => None,
                };
                drop(conn);
                use tauri::Emitter;
                if let Some(payload) = rel_payload {
                    let _ = app.emit("relationship:stage", payload);
                }
                if let Some(ap) = ability_payload {
                    let _ = app.emit("ability:stage", ap);
                }
            });
            if pg.stopped() {
                if crate::failure::on_loop_cap(&app, "relationship", "consecutive panic cap") {
                    spawn(app.clone());
                }
                break;
            }
        }
    });
}

// ---------------------------------------------------------------- status

/// What the frontend may know. Deliberately has NO cumulative score field:
/// the number stays in the database (plan §3.2 — no progress bar, ever).
#[derive(Debug, Clone, Serialize)]
pub struct RelationshipStatus {
    pub stage: i64,
    pub stage_name: String,
    pub day_index: i64,
    pub stage_since: Option<String>,
    pub cold: bool,
    pub paused: bool,
    pub pause_reason: Option<String>,
    pub pending: Vec<PendingRelationship>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PendingRelationship {
    pub id: i64,
    pub kind: String,
    pub stage: i64,
    pub note: String,
}

pub fn status_payload(conn: &Connection) -> RelationshipStatus {
    let state = db::ensure_relationship(conn).ok();
    let growth = db::ensure_growth(conn).ok();
    let now = chrono::Local::now();
    let day_index = growth
        .as_ref()
        .map(|g| crate::morph::day_index(&g.born_at, now))
        .unwrap_or(0);
    let stage = state.as_ref().map(|s| s.stage).unwrap_or(0);
    let paused = backoff_rate_recent(conn, now, BACKOFF_WINDOW_DAYS)
        .ok()
        .flatten()
        .map(|r| r > BACKOFF_PAUSE_RATE)
        .unwrap_or(false);
    let pending = db::pending_relationship_logs(conn)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, kind, stage, note)| PendingRelationship {
            id,
            kind,
            stage,
            note,
        })
        .collect();
    RelationshipStatus {
        stage,
        stage_name: STAGE_NAMES
            .get(stage as usize)
            .unwrap_or(&"拘谨")
            .to_string(),
        day_index,
        stage_since: state.and_then(|s| s.stage_since),
        cold: db::relationship_state(conn)
            .ok()
            .flatten()
            .map(|s| s.cold_since.is_some())
            .unwrap_or(false),
        paused,
        pause_reason: paused.then(|| "最近你常让我别烦，我先不往前凑了。".to_string()),
        pending,
    }
}

// ---------------------------------------------------------------- commands

#[tauri::command]
pub fn relationship_status(
    store: tauri::State<'_, crate::memory::MemoryStore>,
) -> Result<RelationshipStatus, String> {
    store
        .inner()
        .with_read(|conn| Ok(status_payload(conn)))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn relationship_ack(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    id: i64,
) -> Result<bool, String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    db::mark_relationship_notified(&conn, id).map_err(|e| e.to_string())
}

/// Start over socially: wipes the relationship only. Memory, the plant and
/// the onboarding answers stay (plan §3.8 — reset should be per-line).
#[tauri::command]
pub fn relationship_reset(
    store: tauri::State<'_, crate::memory::MemoryStore>,
) -> Result<(), String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    db::forget_relationship(&conn).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- tests


#[cfg(test)]
mod tests;
