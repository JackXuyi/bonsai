use std::collections::HashMap;

use super::catalog::{parse_catalog, seed_catalog};
use super::install::{install_item, repair_stale_mcp};
use super::local::{merge_catalog, scan_local, InstallState};
use super::{ERR_ALREADY, ERR_BLOCKED_COMMAND, ERR_DISCOVER_HINT, SEED_INDEX};
use crate::memory::db::{self, SCHEMA_VERSION};

fn tmp_skills() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "bonsai-market-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn seed_parses_and_has_mcp_and_skill() {
    let cat = seed_catalog();
    assert_eq!(cat.schema, 1);
    assert!(cat.items.iter().any(|i| i.kind == "mcp"));
    assert!(cat.items.iter().any(|i| i.kind == "skill"));
    assert!(cat.items.len() >= 30);
    assert!(cat.items.iter().any(|i| i.id == "mcp.playwright"));
    assert!(cat.items.iter().any(|i| i.id == "mcp.chrome-devtools"));
    let time = cat.items.iter().find(|i| i.id == "mcp.time").unwrap();
    assert_eq!(time.install.command.as_deref(), Some("uvx"));
    assert_eq!(time.install.args, vec!["mcp-server-time".to_string()]);
    let wechat_local = cat.items.iter().find(|i| i.id == "mcp.wechat-local").unwrap();
    assert!(wechat_local
        .install
        .args
        .iter()
        .any(|a| a.ends_with("@31480650abe06bc03022a81569627405495f159c")));
    let wechat_agent = cat
        .items
        .iter()
        .find(|i| i.id == "mcp.wechat-local-agent")
        .unwrap();
    assert!(wechat_agent
        .install
        .args
        .iter()
        .any(|a| a.ends_with("@b7c1de20462e87a80e6c45b86eb17c7d1230d500")));
    assert!(!cat.items.iter().any(|i| i.id == "mcp.cursor-local"));
    assert!(cat.items.iter().any(|i| i.id == "skill.frontend-design"));
    assert!(cat.items.iter().any(|i| i.id == "skill.canvas-design"));
}

#[test]
fn install_wechat_local_uvx_disabled() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    db::init_schema_for_test(&conn).unwrap();
    let skills = tmp_skills();
    let cat = seed_catalog();
    let item = cat
        .items
        .iter()
        .find(|i| i.id == "mcp.wechat-local")
        .unwrap();
    assert_eq!(item.install.command.as_deref(), Some("uvx"));
    let r = install_item(&conn, &skills, item, &HashMap::new()).unwrap();
    assert!(!r.enabled);
    assert_eq!(r.market_id, "mcp.wechat-local");
    let (cmd, args_json): (String, String) = conn
        .query_row(
            "SELECT command, args_json FROM mcp_servers WHERE id=?1",
            [&r.local_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(cmd, "uvx");
    assert!(args_json.contains("wechat-local-mcp"));
    assert!(args_json.contains("cocohahaha/wechat-local-mcp"));
    assert!(args_json.contains(
        "wechat-local-mcp.git@31480650abe06bc03022a81569627405495f159c"
    ));
}

#[test]
fn install_postgres_needs_database_url() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    db::init_schema_for_test(&conn).unwrap();
    let skills = tmp_skills();
    let cat = seed_catalog();
    let item = cat.items.iter().find(|i| i.id == "mcp.postgres").unwrap();
    let err = install_item(&conn, &skills, item, &HashMap::new()).unwrap_err();
    assert!(err.contains("databaseUrl") || err.starts_with("market_needs_fields"));
    let mut fields = HashMap::new();
    fields.insert("databaseUrl".into(), "postgresql://localhost/db".into());
    let r = install_item(&conn, &skills, item, &fields).unwrap();
    assert!(!r.enabled);
    assert_eq!(r.market_id, "mcp.postgres");
}

#[test]
fn bad_schema_rejected() {
    assert!(parse_catalog("{}").is_err());
    assert!(parse_catalog(r#"{"schema":2,"updated_at":"x","items":[{"id":"a"}]}"#).is_err());
}

#[test]
fn install_mcp_disabled_with_market_id() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    db::init_schema_for_test(&conn).unwrap();
    // migrate columns for in-memory: init_schema uses SCHEMA which includes market cols after we bump
    let skills = tmp_skills();
    let cat = seed_catalog();
    let item = cat.items.iter().find(|i| i.id == "mcp.time").unwrap();
    let r = install_item(&conn, &skills, item, &HashMap::new()).unwrap();
    assert!(!r.enabled);
    assert_eq!(r.market_id, "mcp.time");
    let (cmd, args_json): (String, String) = conn
        .query_row(
            "SELECT command, args_json FROM mcp_servers WHERE id=?1",
            [&r.local_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(cmd, "uvx");
    assert_eq!(args_json, r#"["mcp-server-time"]"#);
    let enabled: i64 = conn
        .query_row(
            "SELECT enabled FROM mcp_servers WHERE id=?1",
            [&r.local_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(enabled, 0);
    let mid: String = conn
        .query_row(
            "SELECT market_id FROM mcp_servers WHERE id=?1",
            [&r.local_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(mid, "mcp.time");
}

#[test]
fn install_filesystem_expands_home_roots() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    db::init_schema_for_test(&conn).unwrap();
    let skills = tmp_skills();
    let cat = seed_catalog();
    let item = cat.items.iter().find(|i| i.id == "mcp.filesystem").unwrap();
    let mut fields = HashMap::new();
    fields.insert("roots".into(), "~/Desktop/Agent 应用".into());
    let r = install_item(&conn, &skills, item, &fields).unwrap();
    let args_json: String = conn
        .query_row(
            "SELECT args_json FROM mcp_servers WHERE id=?1",
            [&r.local_id],
            |row| row.get(0),
        )
        .unwrap();
    let home = std::env::var("HOME").expect("HOME");
    assert!(
        args_json.contains(&format!("{home}/Desktop/Agent 应用")),
        "roots must expand in args_json: {args_json}"
    );
    assert!(!args_json.contains("~/Desktop"));
}

#[test]
fn install_mcp_blocks_bad_command() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    db::init_schema_for_test(&conn).unwrap();
    let skills = tmp_skills();
    let mut cat = seed_catalog();
    let mut item = cat.items.iter().find(|i| i.id == "mcp.time").unwrap().clone();
    item.install.command = Some("/bin/evil".into());
    let err = install_item(&conn, &skills, &item, &HashMap::new()).unwrap_err();
    assert_eq!(err, ERR_BLOCKED_COMMAND);
    let _ = cat;
}

#[test]
fn install_discover_hint_errors() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    db::init_schema_for_test(&conn).unwrap();
    let skills = tmp_skills();
    let cat = seed_catalog();
    let mut item = cat
        .items
        .iter()
        .find(|i| i.id == "mcp.time")
        .unwrap()
        .clone();
    item.id = "mcp.cursor-local".into();
    item.install.discover_hint = true;
    let err = install_item(&conn, &skills, &item, &HashMap::new()).unwrap_err();
    assert_eq!(err, ERR_DISCOVER_HINT);
}

#[test]
fn install_seed_skill_writes_meta_not_enabled() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    db::init_schema_for_test(&conn).unwrap();
    let skills = tmp_skills();
    let cat = seed_catalog();
    let item = cat
        .items
        .iter()
        .find(|i| i.id == "skill.note-style")
        .unwrap();
    let r = install_item(&conn, &skills, item, &HashMap::new()).unwrap();
    assert!(!r.enabled);
    assert!(skills.join("note-style").join("SKILL.md").is_file());
    assert!(skills.join("note-style").join("market.json").is_file());
    let enabled = crate::skill::enabled_ids(
        db::get_setting(&conn, "skill_enabled").ok().flatten(),
    );
    assert!(!enabled.iter().any(|id| id == "note-style"));
    let err = install_item(&conn, &skills, item, &HashMap::new()).unwrap_err();
    assert_eq!(err, ERR_ALREADY);
}

#[test]
fn merge_omits_discover_hint() {
    let mut cat = seed_catalog();
    let mut hint = cat
        .items
        .iter()
        .find(|i| i.id == "mcp.time")
        .unwrap()
        .clone();
    hint.id = "mcp.cursor-local".into();
    hint.name = "本机已有 MCP".into();
    hint.install.discover_hint = true;
    cat.items.push(hint);
    let (merged, _) = merge_catalog(&cat, &[], &[]);
    assert!(!merged.iter().any(|m| m.item.id == "mcp.cursor-local"));
    assert!(merged.iter().any(|m| m.item.id == "mcp.time"));
}

#[test]
fn merge_marks_installed_skill() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    db::init_schema_for_test(&conn).unwrap();
    let skills = tmp_skills();
    let cat = seed_catalog();
    let item = cat
        .items
        .iter()
        .find(|i| i.id == "skill.note-style")
        .unwrap();
    install_item(&conn, &skills, item, &HashMap::new()).unwrap();
    let (mcps, sk) = scan_local(&conn, &skills).unwrap();
    let (merged, _) = merge_catalog(&cat, &mcps, &sk);
    let row = merged.iter().find(|m| m.item.id == "skill.note-style").unwrap();
    assert_eq!(row.state, InstallState::InstalledDisabled);
}

#[test]
fn schema_version_includes_market_columns() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    db::init_schema_for_test(&conn).unwrap();
    // After SCHEMA bump, fresh DB has columns; migrate path also adds them.
    let _ = SCHEMA_VERSION;
    let _ = SEED_INDEX;
    conn.query_row(
        "SELECT market_id, market_version FROM mcp_servers LIMIT 0",
        [],
        |_| Ok(()),
    )
    .ok();
    // ensure columns exist via pragma
    let mut stmt = conn.prepare("PRAGMA table_info(mcp_servers)").unwrap();
    let names: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .map(|r| r.unwrap())
        .collect();
    assert!(names.contains(&"market_id".into()));
    assert!(names.contains(&"market_version".into()));
}

#[test]
fn repair_rewrites_stale_time_npx_recipe() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    db::init_schema_for_test(&conn).unwrap();
    conn.execute(
        "INSERT INTO mcp_servers (id, name, transport, command, args_json, created_at, market_id, market_version)
         VALUES ('t1', 'Time', 'stdio', 'npx', '[\"-y\",\"@modelcontextprotocol/server-time@2025.7.29\"]', '2026-12-22', 'mcp.time', '2025.7.29')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO mcp_servers (id, name, transport, command, args_json, created_at)
         VALUES ('fs1', 'Filesystem', 'stdio', 'npx', '[\"-y\",\"@modelcontextprotocol/server-filesystem@2025.7.29\"]', '2026-12-22')",
        [],
    )
    .unwrap();
    assert_eq!(repair_stale_mcp(&conn).unwrap(), 1);
    let (cmd, args, ver): (String, String, String) = conn
        .query_row(
            "SELECT command, args_json, market_version FROM mcp_servers WHERE id='t1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(cmd, "uvx");
    assert_eq!(args, r#"["mcp-server-time"]"#);
    assert_eq!(ver, "2026.12.18");
    let fs_cmd: String = conn
        .query_row(
            "SELECT command FROM mcp_servers WHERE id='fs1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(fs_cmd, "npx");
    assert_eq!(repair_stale_mcp(&conn).unwrap(), 0);
}

#[test]
fn repair_leaves_custom_time_command_alone() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    db::init_schema_for_test(&conn).unwrap();
    conn.execute(
        "INSERT INTO mcp_servers (id, name, transport, command, args_json, created_at, market_id)
         VALUES ('t2', 'Time', 'stdio', 'uvx', '[\"mcp-server-time\"]', '2026-12-22', 'mcp.time')",
        [],
    )
    .unwrap();
    assert_eq!(repair_stale_mcp(&conn).unwrap(), 0);
    let cmd: String = conn
        .query_row("SELECT command FROM mcp_servers WHERE id='t2'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(cmd, "uvx");
}
