//! Nightly consolidation job v2 (plan-memory.md §5 — report §4.3).
//!
//! Pipeline per run, single transaction, idempotent by construction:
//!   ② extract    window's unconsumed events → candidate facts (extractor)
//!   ③ merge      normalized duplicates bump confidence (plan §5.1)
//!   ④ contradict correction candidates stamp `invalid_at` on the old fact;
//!                targets resolve at APPLY time so same-run facts count
//!   ⑤ promote    confidence ≥ 0.8 → preference (idempotent via dedup guard);
//!                stale low-confidence facts are invalidated (defensive sweep)
//!   finish       mark window events consumed; write the audit row
//!
//! Stage ⑥ (outside the transaction, plan-context §6.5): L2 digest rewrite for
//! the sessions touched yesterday — **默认关**（`settings.ctx_digest_model`），
//! 失败保留 L1 文本。
//!
//! Stage ① (session summaries) is deliberately absent in P0 — see the plan's
//! open-question recommendation.
//!
//! Double idempotency (plan §5.4): events carry `consumed` and the audit row
//! records the window, so a retried run can never double-extract. On any
//! error the transaction rolls back: no loss, no duplication.

use rusqlite::Connection;
use serde::Serialize;

use super::db;
use super::extract::{CandidateFact, Category, FactExtractor, RuleExtractor, SessionDigest};

/// L2 摘要重写（plan-context §6.5）：默认关。值只认 `local`，其它一律当关。
pub const SETTING_DIGEST_MODEL: &str = "ctx_digest_model";
/// 一次夜间最多重写几个会话（§6.5：最多 3 个）。
pub const DIGEST_L2_MAX_SESSIONS: usize = 3;
/// L2 输出上限（字）：超了就截，不重试。
pub const DIGEST_L2_MAX_CHARS: usize = 300;
/// L2 单次推理超时（秒）：2B 冷加载也不该要更久，超了就留 L1 文本。
pub const DIGEST_L2_TIMEOUT_SECS: u64 = 10;

/// L2 的结果。`enabled=false` 表示开关没开（不是失败）。
#[derive(Debug, Default, serde::Serialize)]
pub struct DigestReport {
    pub enabled: bool,
    pub rewritten: usize,
    pub skipped: usize,
}

const DIGEST_L2_PROMPT: &str = r#"你是对话摘要压缩器。把用户给的「较早对话摘要」压成一段不超过 300 字的纯文本：
- 只保留用户在做什么、关心什么、已经解决的事，以及还没定下来的事；
- 不评价、不寒暄、不加标题、不用列表、不用 markdown；
- 直接输出正文，不要说明你在做什么，也不要复述这条要求。"#;

/// Facts at/above this confidence are promoted into the preferences layer.
const PROMOTION_THRESHOLD: f64 = 0.8;
/// Merge bump applied when a candidate repeats an existing active fact.
const REPEAT_BUMP: f64 = 0.1;
/// Deletion sweep: confidence below this AND older than 30 days → invalidate.
const DELETE_MAX_CONFIDENCE: f64 = 0.5;
const DELETE_AGE_DAYS: i64 = 30;

#[derive(Debug, Serialize)]
pub struct Report {
    pub trigger: String,
    pub window_start: String,
    pub window_end: String,
    pub events_in_window: usize,
    pub extracted: usize,
    pub merged: usize,
    pub contradicted: usize,
    pub promoted: usize,
    /// q4 interception (plan-onboarding.md §3.2): user events whose content
    /// matches a "不准记录：" boundary — counted, never extracted.
    pub blocked: usize,
    pub deleted: usize,
    pub consumed: usize,
}

pub struct Options<'a> {
    pub trigger: &'a str, // 'nightly' | 'catchup' | 'manual'
    pub window_start: &'a str,
    pub window_end: &'a str,
}

/// Run one consolidation pass (direct-connection form: tests + eval
/// harness). Phase-split so the extractor's model round runs conn-less:
///   read (short) → extract (NO lock/tx) → write (one tx).
/// On a write-phase error the transaction rolls back: events stay
/// unconsumed, the next run re-extracts (double idempotency preserved).
pub fn run(
    conn: &mut Connection,
    extractor: &dyn FactExtractor,
    opts: &Options,
) -> rusqlite::Result<Report> {
    let (events, user_events, blocked, facts) = read_phase(conn, opts)?;
    let mut report = report_skeleton(opts, events.len(), blocked);
    let candidates = if events.is_empty() {
        Vec::new()
    } else {
        extractor.extract(&SessionDigest {
            user_utterances: &user_events,
            active_facts: &facts,
        })
    };
    report.extracted = candidates.len();
    write_phase(conn, &mut report, &candidates)?;
    Ok(report)
}

/// Store-backed form (scheduler tick / manual command): the store lock is
/// held ONLY for the read and write phases — the extractor's LLM calls
/// (seconds to minutes) run with ZERO locks, so a catchup consolidation can
/// never freeze chat turns (2026-11-20 lock-narrowing, M-C).
pub fn run_with_store(
    store: &super::MemoryStore,
    extractor: &dyn FactExtractor,
    opts: &Options,
) -> rusqlite::Result<Report> {
    let (events, user_events, blocked, facts) = {
        let conn = store.write_guard()?;
        read_phase(&conn, opts)?
    };
    let mut report = report_skeleton(opts, events.len(), blocked);
    let candidates = if events.is_empty() {
        Vec::new()
    } else {
        extractor.extract(&SessionDigest {
            user_utterances: &user_events,
            active_facts: &facts,
        })
    };
    report.extracted = candidates.len();
    let mut conn = store.write_guard()?;
    write_phase(&mut conn, &mut report, &candidates)?;
    Ok(report)
}

/// Phase 1: read everything the run needs as OWNED data, so the lock can be
/// released before extraction.
fn read_phase(
    conn: &Connection,
    opts: &Options,
) -> rusqlite::Result<(
    Vec<db::EventRow>,
    Vec<db::EventRow>,
    usize,
    Vec<db::ActiveFact>,
)> {
    // Window events (unconsumed only — the second idempotency leg).
    let events = db::unconsumed_events(conn, opts.window_start, opts.window_end)?;

    // q4 interception (plan-onboarding.md §3.2): content matching a
    // "不准记录：" boundary stops at the extraction door. The raw event
    // row stays (it is ground truth, and the forget path needs it) — it
    // just never becomes a fact, preference, or boundary.
    let no_record = crate::onboarding::no_record_items(conn)?;
    let mut blocked = 0usize;
    // P4-3（plan-external-content/v1）：只抽对话用户侧（`dialogue`/`chat`）——
    // perception / system / security / onboarding 绝不进 facts（E2）。
    // `chat` 为历史/评测夹具；生产写入一律 `dialogue`。
    let user_events: Vec<db::EventRow> = events
        .iter()
        .filter(|e| matches!(e.kind.as_str(), "dialogue" | "chat"))
        .filter(|e| e.role.as_deref() != Some("assistant"))
        .filter(|e| {
            let hit = no_record.iter().any(|item| e.content.contains(item));
            if hit {
                blocked += 1;
            }
            !hit
        })
        .cloned()
        .collect();

    let facts = db::active_facts(conn)?;
    Ok((events, user_events, blocked, facts))
}

fn report_skeleton(opts: &Options, events_in_window: usize, blocked: usize) -> Report {
    Report {
        trigger: opts.trigger.to_string(),
        window_start: opts.window_start.to_string(),
        window_end: opts.window_end.to_string(),
        events_in_window,
        extracted: 0,
        merged: 0,
        contradicted: 0,
        promoted: 0,
        blocked,
        deleted: 0,
        consumed: 0,
    }
}

/// Phase 3: one transaction — apply candidates, deletion sweep, mark
/// consumed, audit row. `report` must be pre-filled (skeleton + extracted).
fn write_phase(
    conn: &mut Connection,
    report: &mut Report,
    candidates: &[CandidateFact],
) -> rusqlite::Result<()> {
    let tx = conn.transaction()?;
    if !candidates.is_empty() {
        apply_candidates(&tx, candidates, report)?;
    }
    // Deletion sweep runs every pass, window or not (defensive hygiene).
    report.deleted = delete_stale(&tx)?;
    // Finish: mark consumed (only within the window — never touches events
    // outside it) and write the audit row.
    report.consumed = db::mark_events_consumed(&tx, &report.window_start, &report.window_end)?;
    write_audit(&tx, report)?;
    tx.commit()?; // on Err above, tx drops → rollback: events stay unconsumed
    Ok(())
}

/// Stages ③④⑤ applied to the candidate list, in event order.
fn apply_candidates(
    conn: &Connection,
    candidates: &[CandidateFact],
    report: &mut Report,
) -> rusqlite::Result<()> {
    // Local snapshot, refreshed as we insert — later candidates in the same
    // run can bump or correct what earlier ones created.
    let mut facts = db::active_facts(conn)?;

    for cand in candidates {
        // P4-3 E3：指令式候选永不进 facts（宁漏勿误）。
        if crate::injection::find_pattern(&cand.content).is_some() {
            report.blocked += 1;
            continue;
        }
        // Stage ④: corrections resolve their target against the CURRENT
        // snapshot (extraction time only had the pre-run state).
        if cand.is_correction {
            if let Some(old) = super::extract::resolve_correction_target(
                &facts,
                &cand.content,
                cand.target_fact_id,
            ) {
                let old_id = old.id;
                report.contradicted += db::invalidate_fact(conn, old_id)?;
                facts.retain(|f| f.id != old_id);
                let id = db::add_fact_confident(
                    conn,
                    &cand.content,
                    cand.source_event_id,
                    cand.confidence,
                )?;
                facts.push(new_fact(id, cand));
            }
            continue; // correction with no target: 宁漏勿误, skip
        }

        // 画像出口（plan-user-profile.md §3.4）：带 profile 的 candidate 在
        // facts 照旧落库的同时写 user_profile——一份抽取两个出口。白名单/
        // manual 保护/历史归档都在 profile::apply 里，这里不重复实现。
        if let Some((key, value)) = &cand.profile {
            crate::memory::profile::apply(
                conn,
                key,
                value,
                cand.source,
                cand.source_event_id,
                cand.confidence,
            )?;
        }

        // Stage ③: merge. Normalized exact match bumps confidence instead of
        // inserting a duplicate.
        let norm = super::extract::normalize(&cand.content);
        let fact_id = match facts
            .iter_mut()
            .find(|f| super::extract::normalize(&f.content) == norm)
        {
            Some(existing) => {
                // I3：同 independence_group 不重复 bump；跨会话才加置信。
                let mut bumped = false;
                if let Some(eid) = cand.source_event_id {
                    let group = crate::memory::evidence::group_for_event(conn, eid)?;
                    if crate::memory::evidence::fact_has_group(conn, existing.id, &group)? {
                        crate::memory::evidence::link_fact(conn, existing.id, eid)?;
                    } else {
                        db::bump_fact(conn, existing.id, REPEAT_BUMP)?;
                        crate::memory::evidence::link_fact(conn, existing.id, eid)?;
                        existing.confidence =
                            ((existing.confidence + REPEAT_BUMP).min(0.95) * 100.0).round() / 100.0;
                        bumped = true;
                    }
                } else {
                    db::bump_fact(conn, existing.id, REPEAT_BUMP)?;
                    existing.confidence =
                        ((existing.confidence + REPEAT_BUMP).min(0.95) * 100.0).round() / 100.0;
                    bumped = true;
                }
                if bumped {
                    report.merged += 1;
                }
                existing.id
            }
            None => {
                let id = db::add_fact_confident(
                    conn,
                    &cand.content,
                    cand.source_event_id,
                    cand.confidence,
                )?;
                facts.push(new_fact(id, cand));
                id
            }
        };

        // Boundaries: straight to the boundaries table (plan §5.3), traced to
        // the fact for explainability; normalized dedup keeps the table clean.
        if cand.category == Category::Boundary {
            if !db::boundary_exists(conn, &cand.content)? {
                db::add_boundary(conn, &cand.content, Some(fact_id))?;
            }
            continue;
        }

        // Stage ⑤: promotion gate.
        let conf = facts
            .iter()
            .find(|f| f.id == fact_id)
            .map(|f| f.confidence)
            .unwrap_or(cand.confidence);
        if conf >= PROMOTION_THRESHOLD {
            let mut eids: Vec<i64> = Vec::new();
            if let Some(eid) = cand.source_event_id {
                eids.push(eid);
            }
            // 升格必须挂源；无 event 的候选跳过（D3），不造孤儿 preference。
            if !eids.is_empty()
                && db::promote_fact(conn, cand.category.as_str(), &cand.content, conf, &eids)?
            {
                report.promoted += 1;
            }
        }
    }
    Ok(())
}

fn new_fact(id: i64, cand: &CandidateFact) -> db::ActiveFact {
    db::ActiveFact {
        id,
        ts: super::clock::now_iso(),
        content: cand.content.clone(),
        confidence: cand.confidence,
        importance: 3,
        source_event_id: cand.source_event_id,
    }
}

/// Stage ⑤ deletion sweep: stale low-confidence facts are invalidated, never
/// hard-deleted (system deletes stay soft — plan §3 invariant 2).
fn delete_stale(conn: &Connection) -> rusqlite::Result<usize> {
    let cutoff = chrono::DateTime::parse_from_rfc3339(&super::clock::now_iso())
        .map(|t| (t - chrono::Duration::days(DELETE_AGE_DAYS)).to_rfc3339())
        .unwrap_or_default();
    let ids = db::stale_low_confidence_facts(conn, &cutoff, DELETE_MAX_CONFIDENCE)?;
    let mut n = 0;
    for id in ids {
        n += db::invalidate_fact(conn, id)?;
    }
    Ok(n)
}

fn write_audit(conn: &Connection, report: &Report) -> rusqlite::Result<()> {
    let now = super::clock::now_iso();
    conn.execute(
        "INSERT INTO consolidate_runs
             (started_at, finished_at, trigger, window_start, window_end,
              extracted, merged, contradicted, promoted, deleted, consumed, status)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 'done')",
        rusqlite::params![
            now,
            now, // started == finished for P0; a long-running LocalExtractor run may differ later
            report.trigger,
            report.window_start,
            report.window_end,
            report.extracted as i64,
            report.merged as i64,
            report.contradicted as i64,
            report.promoted as i64,
            report.deleted as i64,
            report.consumed as i64,
        ],
    )?;
    Ok(())
}

/// Default P0 pipeline entry: rule extractor.
pub fn run_with_rules(conn: &mut Connection, opts: &Options) -> rusqlite::Result<Report> {
    run(conn, &RuleExtractor, opts)
}

/// Model-first entry (plan §5.2): use `LocalExtractor` when the local LLM
/// is reachable, fall back to rules otherwise. One cheap probe decides —
/// a dead server must never cost the pipeline its guarantees.
/// Store-backed: locks per phase (see `run_with_store`).
pub fn run_with_local_or_rules(
    store: &super::MemoryStore,
    opts: &Options,
) -> rusqlite::Result<Report> {
    let local = super::extract::LocalExtractor::new();
    if local.client.is_up() {
        log::info!(
            "consolidate: model leg = LocalExtractor ({})",
            local.client.label()
        );
        run_with_store(store, &local, opts)
    } else {
        log::info!("consolidate: local LLM unreachable, falling back to RuleExtractor");
        run_with_store(store, &RuleExtractor, opts)
    }
}

/// C2：把 C1 短行摘要重写成一段人话（plan-memory-layers §3 / plan-context §6.5）。
///
/// 三条边界：
/// - **默认关**：开关没开就直接返回，不读候选、不构造 prompt；
/// - **只在夜间/手动巩固之后跑**（调用方是 scheduler），不进热路径；
/// - **触发**：`covered_turns ≥ Z` 且 `digest_upto > digest_secondary_upto`（防抖）；
/// - **写回用 compare-and-set**：并发 C1 追加则跳过，保留库里的版本。
pub fn digest_pass(
    store: &super::MemoryStore,
    client: &dyn crate::llm::ChatClient,
) -> DigestReport {
    let mut report = DigestReport::default();
    let z = crate::context::DIGEST_SECONDARY_AFTER_TURNS;

    let candidates = {
        let Ok(conn) = store.write_guard() else {
            return report;
        };
        match db::get_setting(&conn, SETTING_DIGEST_MODEL)
            .ok()
            .flatten()
            .as_deref()
        {
            Some("local") => {}
            _ => return report, // 默认 off
        }
        report.enabled = true;
        let rows =
            db::session_digest_candidates(&conn, &digest_window_start(), DIGEST_L2_MAX_SESSIONS)
                .unwrap_or_default();
        rows.into_iter()
            .filter(|row| {
                let upto = row.digest_upto_event_id.unwrap_or(0);
                let secondary = row.digest_secondary_upto.unwrap_or(0);
                if upto <= secondary {
                    return false;
                }
                let covered =
                    db::digest_covered_turns(&conn, &row.id, upto).unwrap_or(0);
                covered >= z
            })
            .collect::<Vec<_>>()
    };

    for row in candidates {
        let Some(old) = row
            .digest
            .as_deref()
            .map(str::trim)
            .filter(|d| !d.is_empty())
        else {
            continue;
        };
        let Some(new) = rewrite_digest(client, old) else {
            report.skipped += 1;
            continue;
        };
        // 锁只在读候选与写回这两小段里持有，模型推理全程零锁（同巩固管线）。
        let written = store
            .write_guard()
            .ok()
            .and_then(|conn| db::session_set_digest_if(&conn, &row.id, old, &new).ok())
            .unwrap_or(0);
        if written > 0 {
            report.rewritten += 1;
        } else {
            report.skipped += 1; // C1 抢先写入 / 会话被删：保留库里的版本
        }
    }
    report
}

/// 「昨天有摘要更新」的近似：`updated_at` 在最近 24 小时内。
fn digest_window_start() -> String {
    let now = chrono::DateTime::parse_from_rfc3339(&super::clock::now_iso())
        .map(|t| t.with_timezone(&chrono::Utc))
        .unwrap_or_else(|_| chrono::Utc::now());
    (now - chrono::Duration::hours(24)).to_rfc3339()
}

/// 一次模型重写。任何失败（超时 / 空输出 / 连接不上）→ `None`，保留 L1 文本。
fn rewrite_digest(client: &dyn crate::llm::ChatClient, digest: &str) -> Option<String> {
    let reply = client
        .chat(
            &[
                crate::llm::Msg::system(DIGEST_L2_PROMPT),
                crate::llm::Msg::user(digest),
            ],
            0.2, // 摘要是「复述」不是「创作」
            DIGEST_L2_TIMEOUT_SECS,
        )
        .ok()?;
    let text = reply
        .trim()
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    if text.is_empty() {
        return None;
    }
    Some(crate::context::clip_chars(text, DIGEST_L2_MAX_CHARS))
}


#[cfg(test)]
mod tests;
