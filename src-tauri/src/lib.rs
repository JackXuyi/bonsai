//! bonsai — a desktop AI companion that grows with you.
//!
//! Layered architecture (see docs/zh/research-report.md §8.2):
//! - L0 Shell:       Tauri 2, menu-bar resident, auto-start at login
//! - L1 Perception:  per-source switches, default off; local-only labels
//!   (front app / idle / clipboard / downloads) — see perception.rs
//! - L2 Memory:      local SQLite (events / facts / preferences / boundaries)
//! - L3 Personality: persona.json, model-independent
//! - L4 Decision:    "should it speak?" interruptibility model
//! - L5 Generation:  local-LLM dialogue + anti-sycophancy filter (scaffold)
//! - L6 Presentation: frontend in ../ui

pub mod ability;
pub mod action_rank;
pub mod agent_tools;
pub mod app_update;
pub mod boot;
pub mod calendar;
pub mod context;
pub mod debug;
pub mod decision;
pub mod dialogue;
pub mod face;
pub mod faceskins;
pub mod failure;
pub mod filetools;
pub mod generation;
pub mod injection;
pub mod intent_gate;
pub mod intent_router;
pub mod llm;
pub mod llm_admin;
pub mod llm_cloud;
pub mod llm_models;
pub mod llm_pull;
pub mod mail;
pub mod market;
pub mod mcp;
pub mod mcp_expand;
pub mod mcp_elicit;
pub mod mcp_handler;
pub mod mcp_ops;
pub mod mcp_oauth;
pub mod mcp_roots;
pub mod mcp_stdio;
pub mod mcp_admin;
pub mod mcp_discover;
pub mod mcp_images;
pub mod mcp_proto;
pub mod memory;
pub mod memory_search;
pub mod morph;
pub mod mount;
pub mod observability;
pub mod onboarding;
pub mod perception;
pub mod perception_search;
pub mod persona;
pub mod portability;
pub mod predict;
pub mod relationship;
pub mod report;
pub mod session;
pub mod shell;
pub mod skill;
pub mod skill_auto;
pub mod skill_pin;
pub mod skill_remote;
pub mod summary;
pub mod artifacts;
pub mod task_memory;
pub mod task_recovery;
pub mod tool_cache;
pub mod tool_paging;
pub mod tools;
pub mod tray;
pub mod webtools;

use memory::MemoryStore;
use tauri::Manager;
use tauri_plugin_autostart::MacosLauncher;

/// L4 runtime state shared across the app.
pub struct AppState {
    pub proactivity: std::sync::Mutex<decision::ProactivityState>,
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            // Research note (report §3.2): LaunchAgent and interactive launch must
            // share the same UID, or TCC permissions diverge. SMAppService is the
            // preferred long-term path; the plugin's LaunchAgent mode is the
            // scaffold default.
            MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        // plan-app-updater/v1：检查/下载/安装走官方插件；重启用 process。
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| boot::setup(app))
        // Closing the window is "run in the background", not "quit": hide it and
        // fall back to tray-only so the companion keeps living in the menu bar.
        .on_window_event(|window, event| {
            tray::on_window_event(window, event);
        })
        .invoke_handler(tauri::generate_handler![
            persona::get_persona,
            persona::set_persona_name,
            memory::add_event,
            memory::add_fact,
            memory::search,
            memory::consolidate,
            memory::forget_session,
            memory::forget_all,
            memory::job::job_list,
            memory::job::job_set_enabled,
            session::session_list,
            session::session_create,
            session::session_rename,
            session::session_archive,
            session::session_delete,
            session::session_set_workspace,
            session::session_set_preset,
            session::session_set_run_mode,
            shell::shell_status,
            shell::shell_set_enabled,
            persona::snapshot::persona_snapshot,
            debug::debug_log_tail,
            debug::debug_open_log_dir,
            app_update::open_releases_page,
            failure::commands::loops_status,
            failure::commands::loop_autorestart_get,
            failure::commands::loop_autorestart_set,
            failure::commands::failures_recent,
            memory::memory_overview,
            memory::store_lock_stats,
            generation::scaffold_reply,
            face::face_current,
            face::face_poke,
            face::face_preview,
            tray::face_icon::tray_set_face_icon,
            tray::menu::tray_take_intent,
            tray::menu::tray_sync_current_session,
            tray::menu::tray_refresh_menu,
            perception::perception_get_config,
            perception::perception_set_config,
            perception::perception_status,
            decision::evaluate,
            decision::proactive_frequency_get,
            decision::proactive_frequency_set,
            decision::proactive_shut_up,
            portability::export::portability_export,
            portability::import::portability_import,
            portability::import::portability_pending_status,
            predict::prediction_feedback,
            predict::prediction_stats,
            morph::growth_status,
            morph::growth_ack,
            relationship::relationship_status,
            relationship::relationship_ack,
            relationship::relationship_reset,
            ability::ability_status,
            ability::ability_ack,
            ability::ability_reset,
            calendar::commands::calendar_status,
            calendar::commands::calendar_request_access,
            calendar::commands::calendar_set_config,
            calendar::commands::calendar_clear_cache,
            calendar::commands::calendar_mute_today,
            calendar::commands::calendar_open_settings,
            onboarding::onboarding_status,
            onboarding::onboarding_submit,
            onboarding::onboarding_reset,
            onboarding::boundary_list,
            onboarding::boundary_delete,
            memory::profile::profile_list,
            memory::profile::profile_set,
            memory::profile::profile_delete,
            dialogue::commands::dialogue_chat,
            dialogue::commands::dialogue_chat_stream,
            mcp_admin::runtime::dialogue_cancel,
            dialogue::commands::dialogue_proactive_now,
            dialogue::commands::dialogue_history,
            dialogue::commands::dialogue_rewind,
            dialogue::commands::turn_trace_get,
            dialogue::commands::turn_trace_find_by_event,
            dialogue::commands::session_stats_get,
            dialogue::commands::session_stats_ui_get,
            dialogue::commands::session_stats_ui_set,
            report::daily_report,
            summary::command::weekly_report,
            llm_admin::llm_config_get,
            llm_admin::llm_routing_set,
            llm_admin::llm_config_set_active,
            llm_models::llm_model_list_installed,
            llm_models::llm_catalog,
            llm_models::llm_model_remove,
            llm_pull::llm_model_download,
            llm_pull::llm_model_cancel,
            llm_cloud::llm_cloud_entries_get,
            llm_cloud::llm_cloud_entry_save,
            llm_cloud::llm_cloud_entry_remove,
            llm_cloud::llm_cloud_test,
            mcp_admin::servers::mcp_server_list,
            mcp_admin::servers::mcp_server_save,
            mcp_admin::servers::mcp_server_remove,
            mcp_admin::servers::mcp_server_toggle,
            mcp_admin::servers::mcp_server_test,
            mcp_admin::servers::mcp_server_tools,
            mcp_admin::servers::builtin_tools_list,
            mcp_admin::logs::mcp_logs_list,
            mcp_admin::logs::mcp_logs_clear,
            mcp_admin::config_io::mcp_config_export,
            mcp_admin::config_io::mcp_config_preview,
            mcp_admin::config_io::mcp_config_import,
            mcp_admin::catalog::mcp_enabled_catalog,
            mcp_admin::protocol::mcp_elicitation_reply,
            mcp_admin::protocol::mcp_open_external_url,
            mcp_admin::protocol::mcp_roots_reply,
            mcp_admin::protocol::mcp_server_resources,
            mcp_admin::protocol::mcp_resource_quote,
            mcp_admin::protocol::mcp_server_prompts,
            mcp_admin::protocol::mcp_prompt_get,
            mcp_admin::protocol::mcp_protocol_catalog,
            mcp_oauth::cmds::mcp_oauth_status,
            mcp_oauth::cmds::mcp_oauth_login,
            mcp_oauth::cmds::mcp_oauth_logout,
            mcp_oauth::cmds::mcp_oauth_set_secret,
            mcp_images::mcp_tool_image_data_url,
            mcp_discover::mcp_discover_scan,
            mcp_discover::mcp_discover_import,
            market::cmds::market_catalog,
            market::cmds::market_search_cmd,
            market::cmds::market_install,
            market::cmds::market_installed,
            mcp_admin::skill_cmds::skill_list,
            mcp_admin::skill_cmds::skill_toggle,
            mcp_admin::skill_cmds::skill_remove,
            mcp_admin::skill_cmds::skill_read,
            mcp_admin::skill_cmds::skill_import,
            mcp_admin::skill_cmds::skill_pick_zip,
            mcp_admin::skill_cmds::skill_create,
            mcp_admin::skill_cmds::skill_update,
            mcp_admin::skill_cmds::skill_load_remote,
            mcp_admin::skill_cmds::skill_extract_now,
            mcp_admin::skill_cmds::skill_auto_candidates,
            mcp_admin::skill_cmds::skill_auto_history,
            mcp_admin::skill_cmds::skill_auto_dismiss,
            mcp_admin::skill_cmds::skill_auto_get_enabled,
            mcp_admin::skill_cmds::skill_auto_set_enabled,
            mcp_admin::skill_cmds::skill_auto_prune_drafts,
            mcp_admin::gate_cmds::tool_call_records,
            mcp_admin::gate_cmds::plan_list,
            mcp_admin::gate_cmds::task_resume,
            mcp_admin::gate_cmds::task_reentry_choice,
            mcp_admin::gate_cmds::task_list_resumable,
            mcp_admin::gate_cmds::mcp_approval_reply,
            mcp_admin::gate_cmds::agent_approval_get,
            mcp_admin::gate_cmds::agent_approval_set,
            mcp_admin::gate_cmds::agent_budget_get,
            mcp_admin::gate_cmds::agent_budget_set,
            mcp_admin::gate_cmds::agent_router_get,
            mcp_admin::gate_cmds::agent_router_set,
            filetools::provider::fs_status,
            filetools::provider::fs_set_config,
            filetools::provider::fs_root_add,
            filetools::provider::fs_root_remove,
            filetools::provider::fs_pick_directory,
            artifacts::artifact_list_task,
            artifacts::artifact_list_session,
            artifacts::artifact_day_counts,
            artifacts::artifact_open,
            artifacts::artifact_preview,
            artifacts::artifact_save_as,
            artifacts::artifact_save_text,
            artifacts::media_data_url,
            artifacts::media_fetch_url,
            artifacts::artifact_reveal,
            webtools::provider::web_status,
            webtools::provider::web_set_config,
            mail::provider::mail_status,
            mail::provider::mail_set_enabled,
            mail::provider::mail_set_send_enabled,
            mail::provider::mail_probe,
            observability::observability_day_export,
            faceskins::face_skin_list,
            faceskins::face_skin_create,
            faceskins::face_skin_pick_and_import,
            faceskins::face_skin_clear_slot,
            faceskins::face_skin_delete,
        ])
        .build(tauri::generate_context!())
        .expect("error while running bonsai")
        .run(|app, event| {
            match event {
                // Cmd+Q / 系统退出前窗口可能尚未销毁，先趁早落盘几何信息。
                tauri::RunEvent::ExitRequested { .. } => {
                    tray::persist_window_geometry(app);
                }
                // Take the bundled LLM server down with us — nothing may leak.
                tauri::RunEvent::Exit => {
                    // 正常退出时窗口可能还开着（没走过 hide），把最后一次拖动写进设置。
                    tray::persist_window_geometry(app);
                    app.state::<llm::serve::ServerHandle>().stop();
                    // An in-flight `ollama pull` would otherwise outlive the app.
                    app.state::<llm_pull::PullState>().stop();
                    // Live MCP child processes / HTTP sessions: bounded shutdown,
                    // no orphans (spec-s1).
                    app.state::<mcp_admin::AgentState>().manager.shutdown_all();
                }
                _ => {}
            }
        });
}

// ------------------------------------------------- 进程层恢复（plan-retry §5.6）

/// `SQLITE_BUSY` 的重试间隔（§5.6 / §11 风险矩阵：文件锁先重试再报错，
/// 绝不搬库）。
const BUSY_RETRY_DELAYS: [std::time::Duration; 3] = [
    std::time::Duration::from_secs(1),
    std::time::Duration::from_secs(2),
    std::time::Duration::from_secs(4),
];

/// L2 DB 打开的第二出口（plan-retry §5.6 / D5=A / A10）。
///
/// - `CORRUPT` / `NOTADB`：旧库文件改名备份（文件名带时间戳、保留原名可读）
///   → 建全新空库继续启动 → 写 `settings.db_recovered_at`（RFC3339）与
///   `settings.db_backup_path`（备份文件名）。**绝不静默**：这两个键是给
///   前端横幅的数据源（前端 T7 另做），用户必须知道「记忆是空的，旧库在这儿」。
/// - `SQLITE_BUSY`（文件锁）：按 1s/2s/4s 重试 3 次再报错，不进自愈。
/// - 其余错误原样上抛（`setup` Err → 应用起不来，维持现状语义）。
///
/// 只在调用侧改：memory/db.rs 的 schema/迁移代码一字不动。
pub(crate) fn open_memory_store(path: &std::path::Path) -> rusqlite::Result<MemoryStore> {
    let mut busy_retry = 0usize;
    loop {
        match MemoryStore::open(path) {
            Ok(store) => return Ok(store),
            Err(e) if failure::is_busy_db(&e) && busy_retry < BUSY_RETRY_DELAYS.len() => {
                let delay = BUSY_RETRY_DELAYS[busy_retry];
                busy_retry += 1;
                log::warn!(
                    "db busy（被别的进程锁着？）— retry {busy_retry}/{} in {delay:?}: {e}",
                    BUSY_RETRY_DELAYS.len()
                );
                std::thread::sleep(delay);
            }
            Err(e) if failure::is_corrupt_db(&e) => {
                log::error!("db corrupt（{e}）— 走第二出口：改名备份 + 建新库（plan-retry D5=A）");
                let backup = backup_corrupt_db(path).map_err(|io| {
                    rusqlite::Error::SqliteFailure(
                        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CANTOPEN),
                        Some(format!("备份损坏库失败（拒绝静默重建）: {io}")),
                    )
                })?;
                let store = MemoryStore::open(path)?;
                {
                    let conn = store.write_guard().map_err(|_| {
                        rusqlite::Error::SqliteFailure(
                            rusqlite::ffi::Error::new(1),
                            Some("internal_poisoned: memory store mutex poisoned".into()),
                        )
                    })?;
                    // 写失败只 warn 不阻断：库已经建好了，横幅少个键好过起不来。
                    // 但绝不静默——日志里必须有这条 error 级的事实。
                    let recovered_at = chrono::Local::now().to_rfc3339();
                    if let Err(e) = memory::db::set_setting(&conn, "db_recovered_at", &recovered_at)
                    {
                        log::error!("db recovery: 写 db_recovered_at 失败: {e}");
                    }
                    let backup_name = backup
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    if let Err(e) = memory::db::set_setting(&conn, "db_backup_path", &backup_name) {
                        log::error!("db recovery: 写 db_backup_path 失败: {e}");
                    }
                    log::warn!(
                        "db recovery 完成：旧库备份在 {}，新库为空（A10：用户必须被告知）",
                        backup.display()
                    );
                }
                return Ok(store);
            }
            Err(e) => return Err(e),
        }
    }
}

/// 把损坏的库（连同可能存在的 `-wal` / `-shm` 兄弟文件）改名备份。
/// 文件名形如 `bonsai.sqlite3.corrupt-20261124-153000.bak`：保留原名可读，
/// 时间戳防同名覆盖（同秒内第二次损坏会重定向失败——那种情况下本来
/// 也该停下来让人看一眼）。
fn backup_corrupt_db(path: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    let ts = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "bonsai.sqlite3".into());
    let dir = path.parent().unwrap_or(std::path::Path::new("."));
    let backup = dir.join(format!("{name}.corrupt-{ts}.bak"));
    std::fs::rename(path, &backup)?;
    for suffix in ["-wal", "-shm"] {
        let sibling = dir.join(format!("{name}{suffix}"));
        if sibling.exists() {
            let _ = std::fs::rename(
                &sibling,
                dir.join(format!("{name}{suffix}.corrupt-{ts}.bak")),
            );
        }
    }
    Ok(backup)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("bonsai-t6-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    // ---------------- DB 第二出口（A10）

    #[test]
    fn corrupt_db_gets_backed_up_and_replaced_with_fresh() {
        // A10：手工造一个损坏库（垃圾字节 ≠ sqlite 头），应用必须起得来。
        let dir = tmp_dir("corrupt");
        let db = dir.join("bonsai.sqlite3");
        std::fs::write(&db, b"definitely not a sqlite database, just noise bytes").unwrap();

        let store = open_memory_store(&db).expect("损坏库必须走第二出口而不是报错");

        // 旧库被改名保留，文件名带时间戳、保留原名可读。
        let entries: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok().and_then(|e| e.file_name().into_string().ok()))
            .collect();
        let backup = entries
            .iter()
            .find(|n| n.starts_with("bonsai.sqlite3.corrupt-") && n.ends_with(".bak"))
            .expect("改名备份的文件必须在");
        assert!(!entries.contains(&"bonsai.sqlite3.corrupt.bak".to_string()));

        // 全新空库 + settings 两键（前端横幅的数据源，绝不静默）。
        let conn = store.write_guard().unwrap();
        let recovered_at = memory::db::get_setting(&conn, "db_recovered_at")
            .unwrap()
            .expect("db_recovered_at 必须有值");
        assert!(
            chrono::DateTime::parse_from_rfc3339(&recovered_at).is_ok(),
            "必须是 RFC3339"
        );
        assert_eq!(
            memory::db::get_setting(&conn, "db_backup_path")
                .unwrap()
                .as_deref(),
            Some(backup.as_str()),
            "db_backup_path 存备份文件名"
        );
    }

    #[test]
    fn healthy_db_is_opened_without_any_recovery() {
        // 正常路径：不产生任何备份文件，也不写恢复键。
        let dir = tmp_dir("healthy");
        let db = dir.join("bonsai.sqlite3");

        let store = open_memory_store(&db).unwrap();
        let entries: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok().and_then(|e| e.file_name().into_string().ok()))
            .collect();
        assert!(!entries.iter().any(|n| n.contains(".corrupt-")));
        let conn = store.write_guard().unwrap();
        assert_eq!(
            memory::db::get_setting(&conn, "db_recovered_at").unwrap(),
            None
        );
    }

    // ---------------- 启动清残留 running

    #[test]
    fn stale_running_tasks_are_marked_interrupted() {
        let dir = tmp_dir("stale");
        let store = open_memory_store(&dir.join("bonsai.sqlite3")).unwrap();
        let conn = store.write_guard().unwrap();

        let old = (chrono::Utc::now() - chrono::Duration::hours(30)).to_rfc3339();
        let fresh = chrono::Utc::now().to_rfc3339();
        for (id, created_at, status) in [
            ("old-running", &old, "running"),
            ("fresh-running", &fresh, "running"),
            ("old-done", &old, "done"),
            ("fresh-failed", &fresh, "failed"),
        ] {
            conn.execute(
                "INSERT INTO tasks (id, created_at, goal, status) VALUES (?1, ?2, 'g', ?3)",
                [id, created_at, status],
            )
            .unwrap();
        }

        let n = task_recovery::mark_stale_and_flag_resumable(&conn).unwrap();
        assert_eq!(n, 1, "只有超 24h 的 running 被动");
        let status_of = |id: &str| -> String {
            conn.query_row("SELECT status FROM tasks WHERE id = ?1", [id], |r| r.get(0))
                .unwrap()
        };
        assert_eq!(status_of("old-running"), "interrupted");
        let kind: String = conn
            .query_row(
                "SELECT interrupt_kind FROM tasks WHERE id = 'old-running'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(kind, "crash");
        assert_eq!(status_of("fresh-running"), "running", "24h 内保守不动");
        assert_eq!(status_of("old-done"), "done", "非 running 不动");
        assert_eq!(status_of("fresh-failed"), "failed");
    }
}
