//! Tauri command entry for the weekly report tool-page button.
//!
//! MAIN-THREAD RULE（见 dialogue/commands.rs）：周报会跑后台 LLM，同步
//! `#[tauri::command]` 会冻窗；必须 `async` + `spawn_blocking`。
use chrono::Datelike;
use tauri::Manager;

use super::material::collect;
use super::prompts::{contract, empty_text, fallback, prompts, render_markdown};
use super::SummaryKind;

/// Tool-page button (「本周总结」): build the page and archive it next to the
/// memory db (`reports/2026-W48.md`), the same place daily reports land.
/// Unlike the chat path there is no persona preamble — this is an explicit
/// report request, and the contract alone sets the tone.
#[tauri::command]
pub async fn weekly_report(app: tauri::AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || weekly_report_inner(app))
        .await
        .map_err(|e| e.to_string())?
}

fn weekly_report_inner(app: tauri::AppHandle) -> Result<String, String> {
    let store = app.state::<crate::memory::MemoryStore>();
    let now = crate::memory::clock::now_local();
    let (digest, system, user) = {
        let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
        let agent = app.state::<crate::mcp_admin::AgentState>();
        let packs = crate::skill::load_engine_packs(&agent.skills_dir);
        let d = collect(&conn, SummaryKind::Weekly, now);
        let (s, u) = prompts(
            SummaryKind::Weekly,
            "",
            &contract(SummaryKind::Weekly, &packs),
            &d,
        );
        (d, s, u)
    };

    // Empty window → no model call at all: there is nothing to summarise,
    // and asking anyway invites invention.
    let text = if digest.is_empty() {
        empty_text(SummaryKind::Weekly)
    } else {
        let client = crate::llm::client_for(crate::llm::TaskLeg::Background);
        client
            .chat(
                &[crate::llm::Msg::system(system), crate::llm::Msg::user(user)],
                0.4,
                crate::llm::EXTRACT_TIMEOUT_SECS,
            )
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| fallback(&digest))
    };

    let md = render_markdown(&digest, &text);

    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("reports");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let iso = now.iso_week();
    let path = dir.join(format!("{}-W{:02}.md", iso.year(), iso.week()));
    std::fs::write(&path, &md).map_err(|e| e.to_string())?;

    Ok(md)
}
