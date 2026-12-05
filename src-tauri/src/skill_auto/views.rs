//! Pending candidate views for the settings UI.

use std::collections::HashSet;

use rusqlite::{params, Connection};
use serde::Serialize;

use super::select::{load_task_snap, select_candidates, Candidate, TaskSnap};
use super::state::{load_state, save_state};

const HISTORY_SHOW: usize = 20;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateView {
    pub task_id: String,
    pub goal: String,
    pub status: String,
    pub ok_tools: usize,
    pub explicit: bool,
    /// 折叠后的工具签名（叶名，连续重试合并）。
    pub chain_key: String,
    /// 入选理由：显式固化 / 重复 N 次 / 读后成文。
    pub reason: String,
}

pub fn list_pending_views(conn: &Connection) -> rusqlite::Result<Vec<CandidateView>> {
    let st = load_state(conn);
    let consumed: HashSet<String> = st.consumed.iter().cloned().collect();
    let mut snaps = Vec::new();
    for id in &st.pending {
        if let Some(s) = load_task_snap(conn, id)? {
            snaps.push(s);
        }
    }
    let cands = select_candidates(&snaps, &consumed);
    Ok(cands.iter().filter_map(|c| view_of(c, &snaps)).collect())
}

/// 近期已完成、尚未入队也未消费的可复用任务。不写状态，给手动提取用。
pub fn list_history_views(
    conn: &Connection,
    scan_limit: usize,
) -> rusqlite::Result<Vec<CandidateView>> {
    let scan_limit = scan_limit.clamp(1, 80);
    let st = load_state(conn);
    let consumed: HashSet<String> = st.consumed.iter().cloned().collect();
    let pending: HashSet<String> = st.pending.iter().cloned().collect();
    let ids: Vec<String> = {
        let mut stmt = conn.prepare(
            "SELECT id FROM tasks
             WHERE status = 'done'
               AND final_reply IS NOT NULL
               AND length(trim(final_reply)) > 0
             ORDER BY created_at DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![scan_limit as i64], |r| r.get::<_, String>(0))?;
        rows.collect::<Result<Vec<_>, _>>()?
    };
    let mut snaps = Vec::new();
    for id in ids {
        if consumed.contains(&id) || pending.contains(&id) {
            continue;
        }
        if let Some(s) = load_task_snap(conn, &id)? {
            snaps.push(s);
        }
    }
    let cands = select_candidates(&snaps, &consumed);
    Ok(cands
        .iter()
        .filter(|c| c.task_ids.iter().all(|id| !pending.contains(id)))
        .filter_map(|c| view_of(c, &snaps))
        .take(HISTORY_SHOW)
        .collect())
}

fn view_of(c: &Candidate, snaps: &[TaskSnap]) -> Option<CandidateView> {
    let winner_id = c.task_ids.first()?;
    let s = snaps.iter().find(|s| s.id == *winner_id)?;
    Some(CandidateView {
        task_id: s.id.clone(),
        goal: s.goal.clone(),
        status: s.status.clone(),
        ok_tools: s.ok_tools,
        explicit: c.explicit,
        chain_key: c.chain_key.clone(),
        reason: c.reason.label(),
    })
}

/// 丢弃这一条候选时，同一目标下的其余尝试一并消费，避免它们换个签名再出现。
pub fn dismiss_candidate(conn: &Connection, task_id: &str) -> rusqlite::Result<()> {
    let st = load_state(conn);
    let consumed: HashSet<String> = st.consumed.iter().cloned().collect();
    let mut snaps = Vec::new();
    for id in &st.pending {
        if let Some(s) = load_task_snap(conn, id)? {
            snaps.push(s);
        }
    }
    let cands = select_candidates(&snaps, &consumed);
    let ids: Vec<String> = cands
        .into_iter()
        .find(|c| c.task_ids.iter().any(|t| t == task_id))
        .map(|c| c.task_ids)
        .unwrap_or_else(|| vec![task_id.to_string()]);
    let mut st = load_state(conn);
    for id in ids {
        st.pending.retain(|x| x != &id);
        if !st.consumed.iter().any(|x| x == &id) {
            st.consumed.push(id);
        }
    }
    save_state(conn, &st)
}
