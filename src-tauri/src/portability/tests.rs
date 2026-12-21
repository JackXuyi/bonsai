//! Portability unit tests（无 rfd）。

use super::manifest::*;
use rusqlite::Connection;

fn mem() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    crate::memory::db::init_schema_for_test(&conn).unwrap();
    conn
}

#[test]
fn allowlist_excludes_cloud_entries() {
    assert!(!SETTINGS_ALLOWLIST.contains(&"llm_cloud_entries"));
    assert!(SECRET_SETTING_KEYS.contains(&"llm_cloud_entries"));
    assert!(SECRET_SETTING_KEYS.contains(&"tools.web.deepseek.api_key"));
    assert!(!SETTINGS_ALLOWLIST.contains(&"tools.web.deepseek.api_key"));
    assert!(SETTINGS_ALLOWLIST.contains(&"tools.web.enabled"));
    assert!(SETTINGS_ALLOWLIST.contains(&"tools.web.search_provider"));
    assert!(SETTINGS_ALLOWLIST.contains(&"tools.web.deepseek.base_url"));
    assert!(SETTINGS_ALLOWLIST.contains(&"proactive_frequency"));
    assert!(SETTINGS_ALLOWLIST.contains(&"ui:session_stats"));
    assert!(SETTINGS_ALLOWLIST.contains(&"tools.mail.enabled"));
    assert!(SETTINGS_ALLOWLIST.contains(&"tools.mail.send"));
    assert!(SETTINGS_ALLOWLIST.contains(&"tools.calendar.write"));
}

#[test]
fn sanitize_keeps_boundaries_for_device_move() {
    let dir = tempfile_dir();
    let path = dir.join("t.sqlite");
    {
        let conn = Connection::open(&path).unwrap();
        crate::memory::db::init_schema_for_test(&conn).unwrap();
        crate::memory::db::set_setting(&conn, "llm_cloud_entries", r#"[{"apiKey":"sk-x"}]"#)
            .unwrap();
        crate::memory::db::set_setting(&conn, "tools.mail.enabled", "1").unwrap();
        let fact = crate::memory::db::add_fact(&conn, "边界锚点", None).unwrap();
        crate::memory::db::add_boundary(&conn, "不准推荐含花生的食物", Some(fact)).unwrap();
    }
    {
        let conn = Connection::open(&path).unwrap();
        for key in SECRET_SETTING_KEYS {
            conn.execute("DELETE FROM settings WHERE key = ?1", rusqlite::params![key])
                .unwrap();
        }
        assert!(crate::memory::db::get_setting(&conn, "llm_cloud_entries")
            .unwrap()
            .is_none());
        assert_eq!(
            crate::memory::db::get_setting(&conn, "tools.mail.enabled")
                .unwrap()
                .as_deref(),
            Some("1")
        );
        assert!(crate::memory::db::boundary_exists(&conn, "不准推荐含花生的食物").unwrap());
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sanitize_removes_cloud_and_scores_by_default() {
    let dir = tempfile_dir();
    let path = dir.join("t.sqlite");
    {
        let conn = Connection::open(&path).unwrap();
        crate::memory::db::init_schema_for_test(&conn).unwrap();
        crate::memory::db::set_setting(&conn, "llm_cloud_entries", r#"[{"apiKey":"sk-test"}]"#)
            .unwrap();
        crate::memory::db::set_setting(&conn, "proactive_frequency", "low").unwrap();
        let _ = conn.execute(
            "INSERT INTO relationship_progress
               (date, present, hits, misses, disagreements, shut_ups, score, computed_at)
             VALUES ('2026-11-01', 1, 0, 0, 0, 0, 1, '2026-11-01T00:00:00Z')",
            [],
        );
    }
    // Reuse export sanitize via opening + deletes (mirror export.rs).
    {
        let conn = Connection::open(&path).unwrap();
        for key in SECRET_SETTING_KEYS {
            conn.execute("DELETE FROM settings WHERE key = ?1", rusqlite::params![key])
                .unwrap();
        }
        let _ = conn.execute("DELETE FROM relationship_progress", []);
        assert!(crate::memory::db::get_setting(&conn, "llm_cloud_entries")
            .unwrap()
            .is_none());
        assert_eq!(
            crate::memory::db::get_setting(&conn, "proactive_frequency")
                .unwrap()
                .as_deref(),
            Some("low")
        );
        let n: i64 = conn
            .query_row("SELECT COUNT(*) FROM relationship_progress", [], |r| {
                r.get(0)
            })
            .unwrap_or(0);
        assert_eq!(n, 0);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn stage_persona_name_writes_default_when_override_missing() {
    let dir = tempfile_dir();
    let staging = dir.join("staging");
    std::fs::create_dir_all(&staging).unwrap();
    assert!(super::export::stage_persona_name(&dir, &staging).unwrap());
    let got = std::fs::read_to_string(staging.join("persona_name.txt")).unwrap();
    assert_eq!(got, "大肥鱼");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn stage_persona_name_copies_override_file() {
    let dir = tempfile_dir();
    let staging = dir.join("staging");
    std::fs::create_dir_all(&staging).unwrap();
    std::fs::write(dir.join("persona_name.txt"), "验收名").unwrap();
    assert!(super::export::stage_persona_name(&dir, &staging).unwrap());
    let got = std::fs::read_to_string(staging.join("persona_name.txt")).unwrap();
    assert_eq!(got, "验收名");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn frequency_limit_mapping() {
    let conn = mem();
    assert_eq!(crate::decision::daily_proactive_limit(&conn), 1);
    crate::memory::db::set_setting(&conn, "proactive_frequency", "low").unwrap();
    assert_eq!(crate::decision::daily_proactive_limit(&conn), 0);
    crate::memory::db::set_setting(&conn, "proactive_frequency", "high").unwrap();
    assert_eq!(crate::decision::daily_proactive_limit(&conn), 2);
}

fn tempfile_dir() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "bonsai-portability-test-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
