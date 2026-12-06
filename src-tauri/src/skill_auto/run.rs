//! Extract / nightly run / M3 prune & use feedback.

use std::collections::HashSet;
use std::path::Path;

use rusqlite::Connection;

use crate::llm::{self, Msg};
use crate::memory::db;
use crate::memory::MemoryStore;
use crate::skill::{self, SkillError};

use super::evidence::project_evidence;
use super::select::{load_task_snap, select_candidates, AdmitReason, Candidate};
use super::state::{
    enqueue_candidate, is_feature_enabled, load_meta, load_state, save_meta, save_state,
    AutoMetaEntry,
};
use super::validate::{build_prompt, descriptions_similar, make_auto_id, validate_generated};
use super::{DRAFT_MAX_AGE_DAYS, FAIL_BLACKLIST, GEN_TIMEOUT_SECS, NIGHTLY_CAP};

#[derive(Debug)]
pub struct ExtractResult {
    pub id: String,
    pub name: String,
}

#[derive(Debug)]
pub enum ExtractStatus {
    Created(ExtractResult),
    Skipped(String),
}

struct Prepared {
    prompt: String,
    goal: String,
    reply_full: String,
    observed: Vec<String>,
}

/// 读证据并组提示词。调用方在模型返回前不要持有库锁。
fn prepare_extract(conn: &Connection, cand: &Candidate) -> Result<Prepared, String> {
    let ev = project_evidence(conn, &cand.task_ids).map_err(|e| e.to_string())?;
    if ev.goal.is_empty() && ev.tool_summaries.is_empty() {
        return Err("empty_evidence".into());
    }
    Ok(Prepared {
        prompt: build_prompt(&ev),
        goal: ev.goal,
        reply_full: ev.reply_full,
        observed: ev.observed_tools,
    })
}

fn consume_tasks(conn: &Connection, task_ids: &[String]) {
    let mut st = load_state(conn);
    for tid in task_ids {
        st.pending.retain(|x| x != tid);
        if !st.consumed.iter().any(|x| x == tid) {
            st.consumed.push(tid.clone());
        }
        st.failures.remove(tid);
    }
    let _ = save_state(conn, &st);
}

fn draft_messages(prompt: &str) -> Vec<Msg> {
    vec![
        Msg::system(
            "先标 kind（methodology / episodic_note / thin_tool），再决定是否成包。\
             只有 methodology 可建技能；见闻笔记与薄工具包装必须 skip=true。\
             类似记忆抽取：只留换场景仍成立的判断与做法。不要求必须有工具。只输出 JSON；拿不准也 skip。",
        ),
        Msg::user(prompt.to_string()),
    ]
}

fn log_extract(event: &str, cand: &Candidate, kind: &str, detail: &str) {
    log::info!(
        "skill_auto event={event} kind={kind} reason={detail} tasks={} chain={} admit={}",
        cand.task_ids.join(","),
        cand.chain_key,
        cand.reason.label()
    );
}

fn confidence_of(reason: AdmitReason) -> f64 {
    match reason {
        AdmitReason::Explicit => 0.9,
        AdmitReason::Model => 0.7,
    }
}

/// 校验模型输出并落盘。`skip` 与「已有相近技能」消费任务、不记失败。
fn commit_extract(
    conn: &Connection,
    skills_dir: &Path,
    cand: &Candidate,
    model: &str,
    raw: &str,
    prepared: &Prepared,
) -> Result<ExtractStatus, String> {
    let gen = validate_generated(raw, &prepared.goal, &prepared.reply_full, &prepared.observed)
        .map_err(|e| {
            log_extract("validate_fail", cand, "", e);
            e.to_string()
        })?;
    if gen.skip {
        consume_tasks(conn, &cand.task_ids);
        let reason = {
            let t = gen.skip_reason.trim();
            if t.is_empty() {
                "不适合做成技能".to_string()
            } else {
                t.chars().take(80).collect()
            }
        };
        log_extract("skip", cand, &gen.kind, &reason);
        return Ok(ExtractStatus::Skipped(reason));
    }

    let packs: Vec<(String, String, String)> = skill::scan_skills(skills_dir)
        .into_iter()
        .filter_map(|r| r.ok().map(|p| (p.id, p.name, p.description)))
        .collect();
    if packs
        .iter()
        .any(|(_, _, desc)| descriptions_similar(desc, &gen.description))
    {
        consume_tasks(conn, &cand.task_ids);
        log_extract("skip", cand, &gen.kind, "已有相近技能");
        return Ok(ExtractStatus::Skipped("已有相近技能".into()));
    }

    let mut id = make_auto_id(&gen.name);
    if skill::validate_id(&id).is_err() {
        log_extract("validate_fail", cand, &gen.kind, "bad_id");
        return Err("bad_id".into());
    }
    if packs.iter().any(|(eid, name, _)| eid == &id && name == &gen.name) {
        consume_tasks(conn, &cand.task_ids);
        log_extract("skip", cand, &gen.kind, "已有相近技能");
        return Ok(ExtractStatus::Skipped("已有相近技能".into()));
    }
    if packs.iter().any(|(eid, _, _)| eid == &id) {
        id = format!("{id}-2");
    }
    if packs.iter().any(|(eid, _, _)| eid == &id) || skill::validate_id(&id).is_err() {
        log_extract("validate_fail", cand, &gen.kind, "id_exists");
        return Err("id_exists".into());
    }

    skill::create_skill_pack(skills_dir, &id, &gen.name, &gen.description, &gen.body)
        .map_err(|e: SkillError| {
            let key = e.map_key().to_string();
            log_extract("validate_fail", cand, &gen.kind, &key);
            key
        })?;

    let mut meta = load_meta(conn);
    meta.insert(
        id.clone(),
        AutoMetaEntry {
            source_task_ids: cand.task_ids.clone(),
            created_at: crate::memory::clock::now_iso(),
            model: model.to_string(),
            confidence: confidence_of(cand.reason),
            use_count: 0,
            last_used_at: None,
            constraints: gen.constraints,
        },
    );
    let _ = save_meta(conn, &meta);
    consume_tasks(conn, &cand.task_ids);
    log_extract("created", cand, &gen.kind, &id);
    Ok(ExtractStatus::Created(ExtractResult { id, name: gen.name }))
}

/// 对单个候选成包。模型调用在本函数内；生产入口先放开库锁再调它。
pub fn extract_candidate(
    conn: &Connection,
    skills_dir: &Path,
    cand: &Candidate,
    client: &dyn llm::ChatClient,
) -> Result<ExtractStatus, String> {
    let prepared = prepare_extract(conn, cand)?;
    let msgs = draft_messages(&prepared.prompt);
    let raw = client
        .chat_structured(&msgs, llm::schema::skill_draft(), 0.2, GEN_TIMEOUT_SECS)
        .map_err(|e| format!("llm:{e}"))?;
    commit_extract(conn, skills_dir, cand, &client.label(), &raw, &prepared)
}

fn record_failure(conn: &Connection, task_ids: &[String]) {
    let mut st = load_state(conn);
    for tid in task_ids {
        let n = st.failures.entry(tid.clone()).or_insert(0);
        *n += 1;
        if *n >= FAIL_BLACKLIST {
            st.pending.retain(|x| x != tid);
        }
    }
    let _ = save_state(conn, &st);
}

/// 定时/手动入口。总开关关闭 → 立即返回。
pub fn run_if_due(
    store: &MemoryStore,
    skills_dir: &Path,
    force: bool,
) -> Result<Vec<ExtractResult>, String> {
    {
        let conn = store.write_guard().map_err(|e| e.to_string())?;
        if !is_feature_enabled(&conn) {
            return Ok(Vec::new());
        }
        if !force {
            let today = chrono::Local::now().format("%Y-%m-%d").to_string();
            let st = load_state(&conn);
            if st.last_run_date.as_deref() == Some(today.as_str()) {
                return Ok(Vec::new());
            }
        }
    }

    // 读候选（短锁）
    let (cands, pending_ids) = {
        let conn = store.write_guard().map_err(|e| e.to_string())?;
        let st = load_state(&conn);
        let consumed: HashSet<String> = st.consumed.iter().cloned().collect();
        let mut snaps = Vec::new();
        for id in &st.pending {
            if let Ok(Some(s)) = load_task_snap(&conn, id) {
                snaps.push(s);
            }
        }
        let mut cands = select_candidates(&snaps, &consumed);
        cands.truncate(NIGHTLY_CAP);
        (cands, st.pending.clone())
    };
    let _ = pending_ids;

    if cands.is_empty() {
        if !force {
            let conn = store.write_guard().map_err(|e| e.to_string())?;
            let mut st = load_state(&conn);
            st.last_run_date = Some(chrono::Local::now().format("%Y-%m-%d").to_string());
            let _ = save_state(&conn, &st);
        }
        return Ok(Vec::new());
    }

    // 模型零锁：证据读完就放开写锁，校验落盘再拿回来。
    let client = llm::client_for(llm::TaskLeg::Background);
    let mut created = Vec::new();
    for cand in &cands {
        let prepared = {
            let conn = store.write_guard().map_err(|e| e.to_string())?;
            match prepare_extract(&conn, cand) {
                Ok(p) => p,
                Err(e) => {
                    log::warn!("skill_auto extract failed: {e}");
                    record_failure(&conn, &cand.task_ids);
                    continue;
                }
            }
        };
        let msgs = draft_messages(&prepared.prompt);
        let raw = match client.chat_structured(
            &msgs,
            llm::schema::skill_draft(),
            0.2,
            GEN_TIMEOUT_SECS,
        ) {
            Ok(raw) => raw,
            Err(e) => {
                log::warn!("skill_auto extract failed: llm:{e}");
                let conn = store.write_guard().map_err(|e| e.to_string())?;
                record_failure(&conn, &cand.task_ids);
                continue;
            }
        };
        let conn = store.write_guard().map_err(|e| e.to_string())?;
        match commit_extract(&conn, skills_dir, cand, &client.label(), &raw, &prepared) {
            Ok(ExtractStatus::Created(r)) => created.push(r),
            Ok(ExtractStatus::Skipped(reason)) => {
                log::info!("skill_auto skip: {reason}");
            }
            Err(e) => {
                log::warn!("skill_auto extract failed: {e}");
                record_failure(&conn, &cand.task_ids);
            }
        }
    }

    {
        let conn = store.write_guard().map_err(|e| e.to_string())?;
        let mut st = load_state(&conn);
        st.last_run_date = Some(chrono::Local::now().format("%Y-%m-%d").to_string());
        let _ = save_state(&conn, &st);
        match gc_stale_drafts(&conn, skills_dir) {
            Ok(ids) if !ids.is_empty() => {
                log::info!("skill_auto gc: removed {} stale drafts", ids.len());
            }
            Err(e) => log::warn!("skill_auto gc: {e}"),
            _ => {}
        }
    }

    Ok(created)
}

/// 手动：指定 task_id 立即成包（无视 nightly 日期，仍受总开关约束可选）。
pub fn extract_now(
    store: &MemoryStore,
    skills_dir: &Path,
    task_id: &str,
    ignore_feature_flag: bool,
) -> Result<ExtractStatus, String> {
    {
        let conn = store.write_guard().map_err(|e| e.to_string())?;
        if !ignore_feature_flag && !is_feature_enabled(&conn) {
            return Err("skill_auto_disabled".into());
        }
        let _ = enqueue_candidate(&conn, task_id);
    }
    let client = llm::client_for(llm::TaskLeg::Background);
    let (cand, prepared) = {
        let conn = store.write_guard().map_err(|e| e.to_string())?;
        let st = load_state(&conn);
        let mut snaps = Vec::new();
        for id in &st.pending {
            if let Ok(Some(s)) = load_task_snap(&conn, id) {
                snaps.push(s);
            }
        }
        if snaps.iter().all(|s| s.id != task_id) {
            if let Ok(Some(s)) = load_task_snap(&conn, task_id) {
                snaps.push(s);
            }
        }
        let cand = select_candidates(&snaps, &HashSet::new())
            .into_iter()
            .find(|c| c.task_ids.iter().any(|id| id == task_id))
            .ok_or_else(|| "not_a_candidate".to_string())?;
        let prepared = prepare_extract(&conn, &cand)?;
        (cand, prepared)
    };
    let msgs = draft_messages(&prepared.prompt);
    let raw = client
        .chat_structured(&msgs, llm::schema::skill_draft(), 0.2, GEN_TIMEOUT_SECS)
        .map_err(|e| format!("llm:{e}"))?;
    let conn = store.write_guard().map_err(|e| e.to_string())?;
    commit_extract(&conn, skills_dir, &cand, &client.label(), &raw, &prepared)
}

/// M3：记录自动提取技能被注入 kit 的使用反馈。
pub fn record_skill_use(conn: &Connection, skill_ids: &[String]) {
    if skill_ids.is_empty() {
        return;
    }
    let mut meta = load_meta(conn);
    let now = crate::memory::clock::now_iso();
    let mut dirty = false;
    for id in skill_ids {
        if let Some(e) = meta.get_mut(id) {
            e.use_count = e.use_count.saturating_add(1);
            e.last_used_at = Some(now.clone());
            dirty = true;
        }
    }
    if dirty {
        let _ = save_meta(conn, &meta);
    }
}

fn parse_created_day(iso: &str) -> Option<chrono::NaiveDate> {
    // accept RFC3339 / date prefix
    let day = iso.get(..10)?;
    chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").ok()
}

/// M3：删除「从未启用」且创建超过 [`DRAFT_MAX_AGE_DAYS`] 的自动草稿包。
/// 返回删除的 skill id 列表。
pub fn gc_stale_drafts(conn: &Connection, skills_dir: &Path) -> Result<Vec<String>, String> {
    let enabled: HashSet<String> =
        skill::enabled_ids(db::get_setting(conn, "skill_enabled").ok().flatten())
            .into_iter()
            .collect();
    let today = chrono::Local::now().date_naive();
    let meta = load_meta(conn);
    let mut removed = Vec::new();
    for (id, entry) in &meta {
        if enabled.contains(id) {
            continue;
        }
        let Some(created) = parse_created_day(&entry.created_at) else {
            continue;
        };
        let age = (today - created).num_days();
        if age < DRAFT_MAX_AGE_DAYS {
            continue;
        }
        match skill::remove_skill_dir(skills_dir, id) {
            Ok(_) => removed.push(id.clone()),
            Err(e) => log::warn!("skill_auto gc remove {id}: {}", e.code()),
        }
    }
    if !removed.is_empty() {
        let mut meta = load_meta(conn);
        for id in &removed {
            meta.remove(id);
        }
        let _ = save_meta(conn, &meta);
    }
    Ok(removed)
}
