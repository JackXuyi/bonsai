//! 把挂载表收成一轮 `AgentKit`。

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use crate::mcp_admin::approval::AskFirstGate;
use crate::mcp_admin::{AgentKit, AgentState};

use super::ctx::MountCtx;
use super::inventory::sources;
use super::preset::filter_read_only;

pub fn assemble(
    conn: &Connection,
    state: &AgentState,
    user_text: &str,
    calendar_access: crate::calendar::CalendarAccess,
    cloud: bool,
    pinned_skill_ids: &[String],
    session_id: &str,
) -> AgentKit {
    let ctx = MountCtx {
        conn,
        state,
        user_text,
        calendar_access,
        cloud,
        pinned_skill_ids,
        session_id,
    };
    let mut providers = Vec::new();
    for source in sources() {
        providers.extend(source.mount(&ctx));
    }
    let prepared = if cloud {
        crate::skill::prepare_turn(conn, &state.skills_dir, pinned_skill_ids)
    } else {
        crate::skill::PreparedSkills {
            catalog: Vec::new(),
            pinned: Vec::new(),
        }
    };
    let run_mode = crate::memory::db::session_run_mode(conn, session_id);
    let preset = crate::mount::preset_for_run_mode(&run_mode).to_string();
    // Plan：保留完整 providers，靠 tool_preset + tool_specs 过滤写工具；
    // 确认后同轮 promote 即可露出写工具（M3）。Ask 仍包 ReadOnly 硬挡。
    let providers = if run_mode == crate::mount::RUN_PLAN {
        providers
    } else {
        filter_read_only(&preset, providers)
    };
    let gate: Box<dyn crate::agent_tools::ApprovalGate> =
        match crate::memory::db::get_setting(conn, "approval_mode")
            .ok()
            .flatten()
            .as_deref()
        {
            Some("ask") => Box::new(AskFirstGate::new(
                state.approvals.clone(),
                state.app.clone(),
                state.session_allow.clone(),
            )),
            _ => Box::new(crate::agent_tools::AutoAllowGate),
        };
    let ask_gate: Box<dyn crate::agent_tools::ApprovalGate> = Box::new(AskFirstGate::new(
        state.approvals.clone(),
        state.app.clone(),
        state.session_allow.clone(),
    ));
    let instructions = if cloud {
        crate::mcp_proto::instructions_block(conn, state)
    } else {
        String::new()
    };
    let engine_skills = crate::skill::load_engine_packs(&state.skills_dir);
    let app_workspace = if cloud && crate::filetools::fs_enabled(conn) {
        let bound = crate::memory::db::session_workspace(conn, session_id);
        crate::filetools::effective_workspace(
            &state.app_data,
            session_id,
            bound.as_deref(),
        )
        .ok()
    } else {
        None
    };
    let kit = AgentKit {
        providers,
        gate,
        ask_gate,
        task_id: Mutex::new(None),
        prompt_trace: Mutex::new(Vec::new()),
        engine_skills,
        tool_cache: crate::tool_cache::TurnToolCache::new(),
        body_cache: crate::tool_paging::TurnBodyCache::new(),
        canceled: Arc::new(AtomicBool::new(false)),
        session_id: session_id.to_string(),
        tool_preset: preset,
        pinned_packs: prepared.pinned,
        mcp_instructions: instructions,
        app_workspace,
        run_mode,
    };
    if cloud && !pinned_skill_ids.is_empty() {
        let ids = prepared_ids(&kit.pinned_packs);
        kit.trace(format!("pinned:{ids}"));
    }
    let _ = prepared.catalog;
    kit
}

fn prepared_ids(packs: &[crate::skill::SkillPack]) -> String {
    packs
        .iter()
        .map(|p| p.id.as_str())
        .collect::<Vec<_>>()
        .join(",")
}
