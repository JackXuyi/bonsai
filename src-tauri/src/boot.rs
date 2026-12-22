//! App boot sequence (extracted from lib.rs for §12 line budget).
//! Called from `lib::run` `.setup(...)`.

use tauri::Manager;
use tauri_plugin_autostart::ManagerExt;

use crate::memory::MemoryStore;
use crate::{open_memory_store, AppState};

pub fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // Debug logs (spec-m4 §4B): init the logger FIRST so everything
    // after this line lands in app_log_dir/bonsai.log. (The spec
    // wanted pre-setup init, but the log dir needs the path resolver
    // that only exists inside setup; nothing before this logs.)
    if let Err(e) = crate::debug::init(
        &app.path()
            .app_log_dir()
            .unwrap_or_else(|_| std::env::temp_dir()),
    ) {
        eprintln!("logger init failed: {e}");
    }

    // Boot to tray: start as a menu-bar resident, no Dock icon. The Dock
    // tile appears only while the face window is on screen
    // (see crate::tray::show_main_window).
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);

    // L0: start at login so the companion is "there when the machine boots".
    // (Research note: boot with tray only, never pop a window.)
    let _ = app.autolaunch().enable();

    // L2: open / create the local SQLite store (data never leaves the machine).
    let db_path = app.path().app_data_dir()?.join("bonsai.sqlite3");
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
        // W3：replace 导入暂存在打开库之前应用。
        match crate::portability::apply_pending_import_if_any(parent) {
            Ok(true) => log::info!("portability: pending import applied before open"),
            Ok(false) => {}
            Err(e) => log::warn!("portability: pending import failed: {e}"),
        }
    }
    let store = open_memory_store(&db_path)?;
    {
        let conn = store.write_guard().map_err(|e| e.to_string())?;
        match crate::market::repair_stale_mcp(&conn) {
            Ok(n) if n > 0 => log::info!("market: repaired {n} stale MCP recipe(s)"),
            Ok(_) => {}
            Err(e) => log::warn!("market: stale MCP repair failed: {e}"),
        }
    }
    app.manage(store);

    // plan-loop-supervisor：进程内 loop 存活注册表（先于各 spawn 登记）。
    app.manage(crate::failure::LoopRegistry::default());

    // LLM config (spec-m1): UI settings win over env, survive restarts.
    // Backfill BEFORE the sidecar starts so `llm:ready` names the
    // configured model.
    {
        let store = app.state::<MemoryStore>();
        let conn = store.write_guard().map_err(|e| e.to_string())?;
        // §5.6 启动清残留：崩溃留下的 status='running' 幽灵行标
        // interrupted（超 24h 才动，刚崩完的保守不动）。turn_trace
        // 无 assistant_event_id 的失败轮过滤留给 T7（统计口径在
        // 查询侧，本分支不动 memory/db.rs）。
        // Phase 3 A1：标 interrupted + interrupt_kind；D1 不自动续跑。
        match crate::task_recovery::mark_stale_and_flag_resumable(&conn) {
            Ok(0) => {}
            Ok(n) => log::info!(
                "startup cleanup: {n} stale 'running' task(s) marked interrupted"
            ),
            Err(e) => log::warn!("startup cleanup of stale running tasks failed: {e}"),
        }
        match crate::task_recovery::list_resumable(&conn, 5) {
            Ok(list) if !list.is_empty() => {
                log::info!(
                    "startup: {} resumable task(s) available (explicit resume only)",
                    list.len()
                );
            }
            _ => {}
        }
        crate::llm_admin::load_from_settings(&conn);
    }
    app.manage(crate::llm_pull::PullState::default());

    // L1: perception — managed state (latest signals + collector with
    // primed downloads dedup) and the poll thread. Config is per-source
    // and defaults to all-off; the poll loop only records what the
    // user explicitly enabled.
    let cfg_path = db_path.parent().unwrap().join("perception.json");
    app.manage(crate::perception::PerceptionState {
        latest: std::sync::Mutex::new(crate::perception::LatestSignals::default()),
        collector: std::sync::Mutex::new(crate::perception::Collector::primed()),
        cfg_path: cfg_path.clone(),
    });
    crate::perception::spawn(app.handle().clone(), cfg_path);

    // L2: nightly consolidation — 03:00 local, catchup on restart.
    // (Report §4.3: "it thought about what you said last night" is a
    // real offline job, not a metaphor.)
    crate::memory::scheduler::spawn(app.handle().clone());

    // L3: persona card is plain text + state machine — model-independent.
    // Swapping models swaps only expression, not the being.
    // Mutex：显示名可在设置里改写（plan-presence-im v4）。
    let data_dir = app.path().app_data_dir()?;
    app.manage(std::sync::Mutex::new(crate::persona::load_runtime(&data_dir)));

    // Agent tool pipeline (plan-agent-mcp-skill.md): live MCP
    // connections + the skills directory, managed once, shared by
    // admin commands and the dialogue turn.
    let skills_dir = db_path.parent().unwrap().join("skills");
    std::fs::create_dir_all(&skills_dir)?;

    // 内置 skill 种子（总结引擎包 + 任务交付个人包）：各旗标只种一次。
    {
        let store = app.state::<MemoryStore>();
        let conn = store.write_guard().map_err(|e| e.to_string())?;
        crate::skill::seed_on_startup(&conn, &skills_dir);
    }

    // plan-task-delivery M0：确保应用工作区与日 memory 目录存在。
    let _ = crate::filetools::ensure_app_dirs(&data_dir);

    crate::mcp_images::set_image_dir(data_dir.join("mcp_images"));

    app.manage(crate::mcp_admin::AgentState {
        manager: crate::mcp::McpManager::default(),
        app_data: data_dir.clone(),
        skills_dir,
        approvals: std::sync::Arc::new(crate::mcp_admin::ApprovalBroker::default()),
        elicit: std::sync::Arc::new(crate::mcp_elicit::ElicitBroker::default()),
        roots: std::sync::Arc::new(crate::mcp_roots::RootsBroker::default()),
        session_allow: std::sync::Arc::new(crate::mcp_admin::SessionToolAllow::default()),
        statuses: crate::mcp_admin::status::empty_store(),
        logs: crate::mcp_admin::logs::empty_buffer(),
        app: Some(app.handle().clone()),
    });

    // MCP startup reconnect (2026-11-20 getHardwareInfo regression):
    // the connection pool only fills via the admin toggle, so a
    // restart left every enabled server "listed but not connected".
    // Background thread — connect latency (≤10s/server) must not
    // block boot; failures are logged, never fatal.
    {
        let handle = app.handle().clone();
        // T5 §5.6：一次性后台线程也走守卫——panic 记日志，不炸进程。
        crate::failure::spawn_guarded("mcp_reconnect", move || {
            let store = handle.state::<MemoryStore>();
            let agent = handle.state::<crate::mcp_admin::AgentState>();
            let n = crate::mcp_admin::reconnect_enabled_servers(&agent, &store);
            if n > 0 {
                log::info!("mcp_reconnect: {n} server(s) restored at startup");
            }
        });
    }

    // L4: decision-layer runtime state.
    app.manage(AppState {
        proactivity: std::sync::Mutex::new(crate::decision::ProactivityState::default()),
    });

    // LLM: spawn the bundled Ollama sidecar (best effort — missing
    // binary = degraded mode, rule legs keep working). Health check
    // runs in the background; `llm:ready` fires when the server is up.
    app.manage(crate::llm::serve::ServerHandle::default());
    // §5.6 看门狗：模型请求失败 → probe 探活 → try_wait 确认退出
    // → 每小时至多 1 次自动重启，期间 emit `llm:restarting`。
    crate::llm::watchdog::init(app.handle().clone());
    crate::llm::serve::start(app.handle().clone());

    // L6: face state machine — Rust owns the state, the frontend only
    // renders the 12 frames (6 states × 2 frames).
    app.manage(std::sync::Mutex::new(crate::face::FaceController::default()));
    crate::face::spawn_tick_loop(app.handle().clone());

    // L5 dialogue pipeline + proactive loop: L4 owns the 1-per-day
    // quota and idle gates; this loop only speaks on a `Speak` verdict
    // (and stays silent when the local model is down).
    crate::dialogue::spawn_proactive(app.handle().clone());

    // Predict-verify loop (P1 item 1, docs/zh/plan-predict.md):
    // one guess per day, evidence-backed, mutually exclusive with
    // the proactive chat channel.
    crate::predict::spawn(app.handle().clone());

    // Form-line growth (P1 item 2, docs/zh/plan-morph.md): four
    // stages over seven days, time-driven, no death — only dormancy.
    crate::morph::spawn(app.handle().clone());

    // Relationship line (P2 item 1, docs/zh/plan-relationship.md):
    // 拘谨 → 熟络 → 会顶嘴, driven by understanding accuracy only.
    crate::relationship::spawn(app.handle().clone());

    // Calendar bridge (P2 item 2, docs/zh/plan-calendar.md): read-only,
    // default off, and the permission prompt is only ever triggered by
    // the user flipping the switch (a first-run prompt gets denied and
    // macOS denials are sticky). The source lives in this process on
    // purpose — TCC attributes permission to the responsible process.
    #[cfg(target_os = "macos")]
    let calendar_source: std::sync::Arc<dyn crate::calendar::CalendarSource> =
        std::sync::Arc::new(crate::calendar::EkCalendarSource {
            app: app.handle().clone(),
        });
    #[cfg(not(target_os = "macos"))]
    let calendar_source: std::sync::Arc<dyn crate::calendar::CalendarSource> =
        std::sync::Arc::new(crate::calendar::MockCalendar::new(
            crate::calendar::CalendarAccess::NotDetermined,
        ));
    app.manage(crate::calendar::CalendarState {
        source: calendar_source,
    });
    crate::calendar::spawn(app.handle().clone());

    // P3-1 邮件（docs/zh/plan-mail/v1）：默认关；Automation 权限由用户
    // 开开关后首次读触发。MailSource 无状态，AppleScript 进程内执行。
    app.manage(crate::mail::MailState {
        source: Box::new(crate::mail::AppleMailSource),
    });

    // L0: tray icon + menu. The main window is created lazily on click,
    // keeping "boot to tray ready" fast.
    crate::tray::setup(app)?;
    // Dev/L3 only: `BONSAI_SHOW_ON_START=1` opens the face after tray
    // setup so automation can drive the WebView without clicking the
    // menu-bar extra (unsupported by app-scoped Computer Use).
    if std::env::var_os("BONSAI_SHOW_ON_START").is_some() {
        crate::tray::show_main_window(app.handle());
    }

    
    Ok(())
}
