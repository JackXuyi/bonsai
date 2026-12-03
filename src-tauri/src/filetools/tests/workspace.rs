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
