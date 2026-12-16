use rusqlite::Connection;

use crate::mcp_admin::{build_agent_kit, AgentKit, AgentState};
use crate::memory::db;

fn fresh_store() -> crate::memory::MemoryStore {
    let dir = std::env::temp_dir().join(format!(
        "bonsai-mount-{}-{}",
        std::process::id(),
        crate::mcp_admin::servers::SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    crate::memory::MemoryStore::open(&dir.join("t.sqlite3")).unwrap()
}

fn state() -> AgentState {
    AgentState {
        manager: crate::mcp::McpManager::default(),
        app_data: std::env::temp_dir(),
        skills_dir: std::env::temp_dir(),
        approvals: std::sync::Arc::new(crate::mcp_admin::ApprovalBroker::default()),
        elicit: std::sync::Arc::new(crate::mcp_elicit::ElicitBroker::default()),
        roots: std::sync::Arc::new(crate::mcp_roots::RootsBroker::default()),
        session_allow: std::sync::Arc::new(crate::mcp_admin::SessionToolAllow::default()),
        statuses: crate::mcp_admin::status::empty_store(),
        logs: crate::mcp_admin::logs::empty_buffer(),
        app: None,
    }
}

#[test]
fn local_mount_keeps_only_the_recall_leg() {
    let store = fresh_store();
    let conn = store.write_guard().unwrap();
    db::set_setting(&conn, "tools.fs.enabled", "1").unwrap();
    db::set_setting(&conn, "tools.web.enabled", "1").unwrap();
    let state = state();
    let kit = build_agent_kit(
        &conn,
        &state,
        "我今天好累",
        crate::calendar::CalendarAccess::Denied,
        false,
        &[],
        "s1",
    );
    assert!(kit.catalog_all().is_empty());
    let kit = build_agent_kit(
        &conn,
        &state,
        "总结一下我18号说了啥",
        crate::calendar::CalendarAccess::Denied,
        false,
        &[],
        "s1",
    );
    let names: Vec<_> = kit.catalog_all().into_iter().map(|d| d.name).collect();
    assert_eq!(names, vec!["memory_search".to_string()]);
    drop(conn);
}

#[test]
fn cloud_idle_always_mounts_retrieval_tools() {
    let store = fresh_store();
    let conn = store.write_guard().unwrap();
    let state = state();
    let kit = build_agent_kit(
        &conn,
        &state,
        "你好呀",
        crate::calendar::CalendarAccess::Denied,
        true,
        &[],
        "s1",
    );
    let names: Vec<_> = kit.catalog_all().into_iter().map(|d| d.name).collect();
    assert!(names.contains(&"memory_search".to_string()), "{names:?}");
    assert!(
        names.contains(&"perception_search".to_string()),
        "{names:?}"
    );
    drop(conn);
}

#[test]
fn calendar_create_only_when_write_and_do() {
    let store = fresh_store();
    let conn = store.write_guard().unwrap();
    db::session_touch(&conn, "s1", Some("hi")).unwrap();
    db::set_setting(&conn, "tools.calendar.enabled", "1").unwrap();
    db::set_setting(&conn, "tools.calendar.write", "1").unwrap();
    let state = state();
    let kit_do = build_agent_kit(
        &conn,
        &state,
        "约个会",
        crate::calendar::CalendarAccess::Full,
        true,
        &[],
        "s1",
    );
    assert!(
        kit_do
            .catalog_all()
            .iter()
            .any(|d| d.name == "calendar_create"),
        "do + write should mount create"
    );
    conn.execute(
        "UPDATE sessions SET run_mode = 'ask', tool_preset = 'read_only' WHERE id = 's1'",
        [],
    )
    .unwrap();
    let kit_ask = build_agent_kit(
        &conn,
        &state,
        "约个会",
        crate::calendar::CalendarAccess::Full,
        true,
        &[],
        "s1",
    );
    assert!(
        !kit_ask
            .catalog_all()
            .iter()
            .any(|d| d.name == "calendar_create"),
        "ask mode must hide create"
    );
    drop(conn);
}

#[test]
fn read_only_hides_ask_tools() {
    let store = fresh_store();
    let conn = store.write_guard().unwrap();
    db::session_touch(&conn, "s1", Some("hi")).unwrap();
    conn.execute(
        "UPDATE sessions SET run_mode = 'ask', tool_preset = 'read_only' WHERE id = 's1'",
        [],
    )
    .unwrap();
    db::set_setting(&conn, "tools.fs.enabled", "1").unwrap();
    let dir = std::env::temp_dir().join(format!("bonsai-ro-root-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    crate::filetools::fs_root_add_inner(&conn, &dir.display().to_string()).unwrap();
    let state = state();
    let kit = build_agent_kit(
        &conn,
        &state,
        "列一下文件",
        crate::calendar::CalendarAccess::Denied,
        true,
        &[],
        "s1",
    );
    drop(conn);
    assert!(kit.catalog_all().iter().any(|d| d.name == "fs_read"));
    assert!(!kit.catalog_all().iter().any(|d| d.access != crate::agent_tools::ToolAccess::Read));
    let err = crate::mcp_admin::execute_audited(
        &store,
        &kit,
        "fs_write",
        serde_json::json!({"path": "/tmp/x", "content": "a"}),
    )
    .unwrap_err();
    assert!(err == "unknown_tool" || err == "forbidden", "{err}");
}

#[test]
fn cloud_fs_mounts_app_workspace_without_user_roots() {
    let store = fresh_store();
    let app_data = std::env::temp_dir().join(format!(
        "bonsai-ws-mount-{}-{}",
        std::process::id(),
        crate::mcp_admin::servers::SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&app_data).unwrap();
    let conn = store.write_guard().unwrap();
    // 默认 enabled；不写 tools.fs.roots
    let mut st = state();
    st.app_data = app_data.clone();
    let kit = build_agent_kit(
        &conn,
        &st,
        "写一份笔记",
        crate::calendar::CalendarAccess::Denied,
        true,
        &[],
        "s1",
    );
    drop(conn);
    assert!(kit.catalog_all().iter().any(|d| d.name == "fs_write"));
    let ws = kit.app_workspace.expect("app workspace");
    assert!(
        ws.ends_with("workspace/sessions/s1"),
        "M5 unbound Do uses session sandbox, got {}",
        ws.display()
    );
    assert!(app_data.join("workspace").is_dir());
    assert!(app_data.join("workspace/sessions/s1/notes").is_dir());
    assert!(app_data.join("memory").is_dir());
}

#[test]
fn backfill_then_compaction_drops_old_turns() {
    let conn = Connection::open_in_memory().unwrap();
    db::init_schema_for_test(&conn).unwrap();
    db::add_event_meta(&conn, "dialogue", "旧问题", Some("user"), Some("s1")).unwrap();
    db::add_event_meta(&conn, "dialogue", "旧回答", Some("assistant"), Some("s1")).unwrap();
    db::add_event_meta(&conn, "dialogue", "新问题", Some("user"), Some("s1")).unwrap();
    db::add_event_meta(&conn, "dialogue", "新回答", Some("assistant"), Some("s1")).unwrap();
    // add_event_meta 已经写入 model_log，回填应跳过，避免双份。
    let history = crate::context::load_model_history(&conn, "s1").unwrap();
    assert_eq!(history.turns.len(), 2);
    assert_eq!(history.turns[0].user, "旧问题");
    db::compact(&conn, "s1", history.end_seqs[0], "以前问过旧问题").unwrap();
    let again = crate::context::load_model_history(&conn, "s1").unwrap();
    assert!(again.turns[0].assistant.contains("旧问题"));
    assert!(!again.turns.iter().any(|t| t.user == "旧问题"));
    assert!(again.turns.iter().any(|t| t.user == "新问题"));
}

#[test]
fn preset_for_run_mode_maps_ask_plan_do() {
    use crate::mount::{preset_for_run_mode, RUN_ASK, RUN_DO, RUN_PLAN};
    assert_eq!(preset_for_run_mode(RUN_ASK), "read_only");
    assert_eq!(preset_for_run_mode(RUN_PLAN), "read_only");
    assert_eq!(preset_for_run_mode(RUN_DO), "standard");
}

#[test]
fn ask_mode_hides_write_tools_on_mount() {
    let store = fresh_store();
    let app_data = std::env::temp_dir().join(format!(
        "bonsai-ask-mount-{}-{}",
        std::process::id(),
        crate::mcp_admin::servers::SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&app_data).unwrap();
    let conn = store.write_guard().unwrap();
    db::session_touch(&conn, "s1", Some("hi")).unwrap();
    conn.execute(
        "UPDATE sessions SET run_mode = 'ask', tool_preset = 'read_only' WHERE id = 's1'",
        [],
    )
    .unwrap();
    let mut st = state();
    st.app_data = app_data;
    let kit = build_agent_kit(
        &conn,
        &st,
        "写个文件",
        crate::calendar::CalendarAccess::Denied,
        true,
        &[],
        "s1",
    );
    drop(conn);
    assert_eq!(kit.run_mode, "ask");
    assert!(kit.catalog_all().iter().any(|d| d.name == "fs_read"));
    assert!(!kit.catalog_all().iter().any(|d| d.name == "fs_write"));
}

#[test]
fn plan_mode_forces_plan_intent() {
    use crate::mount::{RUN_ASK, RUN_DO, RUN_PLAN};
    let mut kit = AgentKit::empty();
    kit.run_mode = RUN_PLAN.into();
    assert!(crate::dialogue::plan_intent("随便说一句", &kit));
    kit.run_mode = RUN_ASK.into();
    assert!(!crate::dialogue::plan_intent("规划一下再执行", &kit));
    kit.run_mode = RUN_DO.into();
    assert!(crate::dialogue::plan_intent("帮我规划整理下载", &kit));
}
