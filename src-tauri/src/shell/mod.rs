//! `shell_exec`：在会话 workspace 里直接跑 argv（plan-agent-seams D5）。
//! 不经过 shell。默认关。每次调用都询问，不进会话白名单。

mod exec;
mod policy;

pub use exec::run;
pub use policy::{descriptor, validate, Reject};

use std::path::PathBuf;

use crate::agent_tools::ToolProvider;

/// 关、非云端、或没有 workspace → 不挂载。
pub fn mount_provider(
    conn: &rusqlite::Connection,
    session_id: &str,
    cloud: bool,
) -> Option<Box<dyn ToolProvider>> {
    if !cloud || !enabled(conn) {
        return None;
    }
    let workspace = crate::memory::db::session_workspace(conn, session_id)?;
    Some(Box::new(ShellProvider { workspace }))
}

pub fn enabled(conn: &rusqlite::Connection) -> bool {
    matches!(
        crate::memory::db::get_setting(conn, SETTING_ENABLED),
        Ok(Some(v)) if v == "1"
    )
}

#[tauri::command]
pub fn shell_status(
    store: tauri::State<'_, crate::memory::MemoryStore>,
) -> Result<bool, String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    Ok(enabled(&conn))
}

#[tauri::command]
pub fn shell_set_enabled(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    enabled_flag: bool,
) -> Result<bool, String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    crate::memory::db::set_setting(
        &conn,
        SETTING_ENABLED,
        if enabled_flag { "1" } else { "0" },
    )
    .map_err(|e| e.to_string())?;
    Ok(enabled_flag)
}

pub const SETTING_ENABLED: &str = "tools.shell.enabled";

struct ShellProvider {
    workspace: PathBuf,
}

impl ToolProvider for ShellProvider {
    fn descriptors(&self) -> Vec<crate::agent_tools::ToolDescriptor> {
        vec![descriptor()]
    }

    fn execute(&self, call: &crate::agent_tools::ToolCall) -> Result<crate::agent_tools::ToolOutput, String> {
        run(&self.workspace, &call.args).map_err(|e| e.to_string())
    }
}
