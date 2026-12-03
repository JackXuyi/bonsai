//! Pending candidate views for the settings UI.

use std::collections::HashSet;

use rusqlite::Connection;
use serde::Serialize;

use super::select::{load_task_snap, select_candidates};
use super::state::{load_state, save_state};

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
    let mut out = Vec::new();
    for c in cands {
        let Some(winner_id) = c.task_ids.first() else {
            continue;
        };
        let Some(s) = snaps.iter().find(|s| s.id == *winner_id) else {
            continue;
        };
        out.push(CandidateView {
            task_id: s.id.clone(),
            goal: s.goal.clone(),
            status: s.status.clone(),
            ok_tools: s.ok_tools,
            explicit: c.explicit,
            chain_key: c.chain_key,
            reason: c.reason.label(),
        });
    }
    Ok(out)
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
