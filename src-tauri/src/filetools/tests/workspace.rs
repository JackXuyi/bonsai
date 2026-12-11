//! plan-task-delivery M0：应用工作区挂载与 location 糖。
use super::*;
use std::fs;

use crate::agent_tools::{ToolCall, ToolProvider};

#[test]
fn location_workspace_write_and_escape_rejected() {
    let app = temp_root("app-ws");
    let (ws, mem) = crate::filetools::ensure_app_dirs(&app).unwrap();
    let p = FileToolsProvider::with_app_dirs(vec![], ws.clone(), mem.clone(), true);

    let out = p
        .execute(&ToolCall {
            name: "fs_write".into(),
            args: serde_json::json!({
                "path": "notes/hello.md",
                "location": "workspace",
                "content": "hi"
            }),
        })
        .unwrap();
    assert!(out.summary.contains("已新建"), "{out:?}");
    assert!(ws.join("notes/hello.md").is_file());

    let err = p
        .execute(&ToolCall {
            name: "fs_write".into(),
            args: serde_json::json!({
                "path": "../bonsai.sqlite3",
                "location": "workspace",
                "content": "x"
            }),
        })
        .unwrap_err();
    assert!(
        err.contains("fs_bad_filename") || err.contains("fs_outside"),
        "{err}"
    );
}

#[test]
fn memory_location_is_readonly() {
    let app = temp_root("app-mem");
    let (ws, mem) = crate::filetools::ensure_app_dirs(&app).unwrap();
    fs::write(mem.join("2026-12-03.md"), "# day\n").unwrap();
    let p = FileToolsProvider::with_app_dirs(vec![], ws, mem, true);

    let err = p
        .execute(&ToolCall {
            name: "fs_write".into(),
            args: serde_json::json!({
                "path": "2026-12-03.md",
                "location": "memory",
                "content": "nope"
            }),
        })
        .unwrap_err();
    assert!(err.contains("fs_memory_readonly"), "{err}");

    let out = p
        .execute(&ToolCall {
            name: "fs_read".into(),
            args: serde_json::json!({
                "path": "2026-12-03.md",
                "location": "memory"
            }),
        })
        .unwrap();
    assert!(out.summary.contains("day") || out.full.contains("day") || out.summary.contains("2026"));
}

#[test]
fn write_skips_ask_only_inside_workspace() {
    let app = temp_root("ask-skip");
    let (ws, _) = crate::filetools::ensure_app_dirs(&app).unwrap();
    assert!(crate::filetools::write_skips_ask(
        Some(&ws),
        &serde_json::json!({
            "path": "exports/a.md",
            "location": "workspace",
            "content": "x"
        })
    ));
    assert!(!crate::filetools::write_skips_ask(
        Some(&ws),
        &serde_json::json!({
            "path": "/tmp/not-workspace.md",
            "content": "x"
        })
    ));
}

#[test]
fn fs_read_continue_keeps_workspace_location() {
    let app = temp_root("read-cont");
    let (ws, mem) = crate::filetools::ensure_app_dirs(&app).unwrap();
    fs::write(ws.join("notes/long.md"), format!("# 标题\n{}", "正".repeat(3000))).unwrap();
    let p = FileToolsProvider::with_app_dirs(vec![], ws, mem, true);
    let out = p
        .execute(&ToolCall {
            name: "fs_read".into(),
            args: serde_json::json!({
                "path": "notes/long.md",
                "location": "workspace"
            }),
        })
        .unwrap();
    let hint = out.summary.split("传 ").nth(1).expect("续读提示");
    assert!(hint.contains("\"location\":\"workspace\""), "{hint}");
    assert!(hint.contains("notes/long.md"), "{hint}");
    assert!(hint.contains("\"offset\":"), "{hint}");
}

#[test]
fn effective_workspace_isolates_unbound_sessions() {
    let app = temp_root("m5-iso");
    let a = crate::filetools::effective_workspace(&app, "sess-a", None).unwrap();
    let b = crate::filetools::effective_workspace(&app, "sess-b", None).unwrap();
    assert_ne!(a, b);
    assert!(a.ends_with("sessions/sess-a"));
    assert!(b.ends_with("sessions/sess-b"));
    assert!(a.join("notes").is_dir());
    assert!(b.join("exports").is_dir());

    let pa = FileToolsProvider::with_app_dirs(
        vec![],
        a.clone(),
        crate::filetools::memory_dir(&app),
        true,
    );
    let pb = FileToolsProvider::with_app_dirs(
        vec![],
        b.clone(),
        crate::filetools::memory_dir(&app),
        true,
    );
    pa.execute(&ToolCall {
        name: "fs_write".into(),
        args: serde_json::json!({
            "path": "exports/weekly.md",
            "location": "workspace",
            "content": "from-a"
        }),
    })
    .unwrap();
    pb.execute(&ToolCall {
        name: "fs_write".into(),
        args: serde_json::json!({
            "path": "exports/weekly.md",
            "location": "workspace",
            "content": "from-b"
        }),
    })
    .unwrap();
    assert_eq!(
        fs::read_to_string(a.join("exports/weekly.md")).unwrap(),
        "from-a"
    );
    assert_eq!(
        fs::read_to_string(b.join("exports/weekly.md")).unwrap(),
        "from-b"
    );

    // 已绑用户目录 → 回落共享 workspace/
    let user = temp_root("m5-user");
    let shared =
        crate::filetools::effective_workspace(&app, "sess-a", Some(user.as_path())).unwrap();
    assert_eq!(shared, crate::filetools::workspace_dir(&app));
}

#[test]
fn project_workspace_rel_path_prefixes_unbound_session() {
    use crate::filetools::project_workspace_rel_path;
    use std::path::Path;

    assert_eq!(
        project_workspace_rel_path("sess-a", None, "shoe-cabinet.html"),
        "sessions/sess-a/shoe-cabinet.html"
    );
    assert_eq!(
        project_workspace_rel_path("sess-a", None, "notes/a.md"),
        "sessions/sess-a/notes/a.md"
    );
    // 已是 sessions/ 前缀或绝对路径 → 不改
    assert_eq!(
        project_workspace_rel_path("sess-a", None, "sessions/sess-a/x.html"),
        "sessions/sess-a/x.html"
    );
    assert_eq!(
        project_workspace_rel_path("sess-a", None, "/tmp/abs.html"),
        "/tmp/abs.html"
    );
    // 已绑用户目录 → 相对路径保持（落共享 workspace）
    let bound = Path::new("/Users/me/proj");
    assert_eq!(
        project_workspace_rel_path("sess-a", Some(bound), "shoe-cabinet.html"),
        "shoe-cabinet.html"
    );
}
