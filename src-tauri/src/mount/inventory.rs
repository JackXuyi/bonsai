//! 静态登记。新增能力 = 新结构体 + 在 `sources()` 加一行。

use rusqlite::Connection;
use tauri::Manager;

use crate::agent_tools::{ToolDescriptor, ToolProvider};
use crate::mcp::{McpClient, ERR_UNREACHABLE};
use crate::mcp_admin::servers::list_raw;

use super::ctx::MountCtx;
use super::source::MountSource;

pub fn sources() -> Vec<Box<dyn MountSource>> {
    vec![
        Box::new(MemorySource),
        Box::new(PerceptionSource),
        Box::new(FileSource),
        Box::new(WebSource),
        Box::new(CalendarSource),
        Box::new(MailSource),
        Box::new(ShellSource),
        Box::new(SkillSource),
        Box::new(MarketSource),
        Box::new(McpSource),
        Box::new(McpResourceSource),
    ]
}

/// 设置页内置清单。当前各源的描述符不读库，连接只为满足 trait 签名。
pub fn settings_descriptors() -> Vec<ToolDescriptor> {
    let conn = Connection::open_in_memory().expect("sqlite memory");
    sources()
        .iter()
        .flat_map(|s| s.settings_descriptors(&conn))
        .collect()
}

struct MemorySource;
struct PerceptionSource;
struct FileSource;
struct WebSource;
struct CalendarSource;
struct MailSource;
struct ShellSource;
struct SkillSource;
struct MarketSource;
struct McpSource;
struct McpResourceSource;

impl MountSource for MemorySource {
    fn id(&self) -> &'static str {
        "memory_search"
    }
    fn settings_descriptors(&self, _: &Connection) -> Vec<ToolDescriptor> {
        vec![crate::memory_search::builtin_descriptor()]
    }
    fn mount(&self, ctx: &MountCtx<'_>) -> Vec<Box<dyn ToolProvider>> {
        // 云端常挂：目录稳定（plan-context/v1）；强制执行仍靠 might_recall。
        // 本地仍仅词表命中才挂（零 tools[] 路径的代码腿入口）。
        if ctx.cloud || crate::memory_search::might_recall(ctx.user_text) {
            vec![Box::new(crate::memory_search::MemorySearchProvider)]
        } else {
            Vec::new()
        }
    }
}

impl MountSource for PerceptionSource {
    fn id(&self) -> &'static str {
        "perception_search"
    }
    fn settings_descriptors(&self, _: &Connection) -> Vec<ToolDescriptor> {
        vec![crate::perception_search::builtin_descriptor()]
    }
    fn mount(&self, ctx: &MountCtx<'_>) -> Vec<Box<dyn ToolProvider>> {
        if ctx.cloud || crate::perception_search::might_perceive(ctx.user_text) {
            vec![Box::new(crate::perception_search::PerceptionSearchProvider)]
        } else {
            Vec::new()
        }
    }
}

impl MountSource for FileSource {
    fn id(&self) -> &'static str {
        "filetools"
    }
    fn settings_descriptors(&self, _: &Connection) -> Vec<ToolDescriptor> {
        crate::filetools::builtin_descriptors()
    }
    fn mount(&self, ctx: &MountCtx<'_>) -> Vec<Box<dyn ToolProvider>> {
        // 本地零可执行工具（记忆/感知除外）。
        if !ctx.cloud || !crate::filetools::fs_enabled(ctx.conn) {
            return Vec::new();
        }
        let Ok((_, app_mem)) = crate::filetools::ensure_app_dirs(&ctx.state.app_data) else {
            return Vec::new();
        };
        let mut user_roots = crate::filetools::load_roots(ctx.conn);
        let bound = crate::memory::db::session_workspace(ctx.conn, ctx.session_id);
        if let Some(ref ws) = bound {
            user_roots.retain(|r| r == ws);
        }
        // M5：未绑用户目录时 location=workspace → sessions/<id>/，防并行互踩。
        let Ok(app_ws) = crate::filetools::effective_workspace(
            &ctx.state.app_data,
            ctx.session_id,
            bound.as_deref(),
        ) else {
            return Vec::new();
        };
        let cloud_read = crate::filetools::cloud_read_enabled(ctx.conn);
        vec![Box::new(crate::filetools::FileToolsProvider::with_app_dirs(
            user_roots, app_ws, app_mem, cloud_read,
        ))]
    }
}

impl MountSource for WebSource {
    fn id(&self) -> &'static str {
        "webtools"
    }
    fn settings_descriptors(&self, _: &Connection) -> Vec<ToolDescriptor> {
        crate::webtools::builtin_descriptors()
    }
    fn mount(&self, ctx: &MountCtx<'_>) -> Vec<Box<dyn ToolProvider>> {
        if ctx.cloud && crate::webtools::web_enabled(ctx.conn) {
            vec![Box::new(crate::webtools::WebToolsProvider::from_settings(
                ctx.conn,
            ))]
        } else {
            Vec::new()
        }
    }
}

impl MountSource for CalendarSource {
    fn id(&self) -> &'static str {
        "calendar"
    }
    fn settings_descriptors(&self, _: &Connection) -> Vec<ToolDescriptor> {
        crate::calendar::builtin_descriptors()
    }
    fn mount(&self, ctx: &MountCtx<'_>) -> Vec<Box<dyn ToolProvider>> {
        if ctx.cloud && crate::calendar::is_enabled(ctx.conn) {
            let source = resolve_calendar_source(ctx);
            let write = crate::calendar::is_write_enabled(ctx.conn);
            vec![Box::new(crate::calendar::CalendarToolsProvider::new(
                ctx.calendar_access,
                source,
                write,
            ))]
        } else {
            Vec::new()
        }
    }
}

fn resolve_calendar_source(ctx: &MountCtx<'_>) -> std::sync::Arc<dyn crate::calendar::CalendarSource> {
    if let Some(app) = &ctx.state.app {
        if let Some(cal) = app.try_state::<crate::calendar::CalendarState>() {
            return cal.source.clone();
        }
    }
    // 无 AppHandle 的单测：用与当前 access 一致的 Mock，读路径行为对齐。
    std::sync::Arc::new(crate::calendar::MockCalendar::new(ctx.calendar_access))
}

impl MountSource for MailSource {
    fn id(&self) -> &'static str {
        "mail"
    }
    fn settings_descriptors(&self, _: &Connection) -> Vec<ToolDescriptor> {
        crate::mail::builtin_descriptors()
    }
    fn mount(&self, ctx: &MountCtx<'_>) -> Vec<Box<dyn ToolProvider>> {
        if ctx.cloud && crate::mail::is_enabled(ctx.conn) {
            let send = crate::mail::is_send_enabled(ctx.conn);
            vec![Box::new(crate::mail::MailToolsProvider::apple(send))]
        } else {
            Vec::new()
        }
    }
}

impl MountSource for ShellSource {
    fn id(&self) -> &'static str {
        "shell"
    }
    fn settings_descriptors(&self, _: &Connection) -> Vec<ToolDescriptor> {
        vec![crate::shell::descriptor()]
    }
    fn mount(&self, ctx: &MountCtx<'_>) -> Vec<Box<dyn ToolProvider>> {
        match crate::shell::mount_provider(ctx.conn, ctx.session_id, ctx.cloud) {
            Some(p) => vec![p],
            None => Vec::new(),
        }
    }
}

impl MountSource for SkillSource {
    fn id(&self) -> &'static str {
        "skill"
    }
    fn settings_descriptors(&self, _: &Connection) -> Vec<ToolDescriptor> {
        Vec::new()
    }
    fn mount(&self, ctx: &MountCtx<'_>) -> Vec<Box<dyn ToolProvider>> {
        if !ctx.cloud {
            return Vec::new();
        }
        let prepared = crate::skill::prepare_turn(
            ctx.conn,
            &ctx.state.skills_dir,
            ctx.pinned_skill_ids,
        );
        if prepared.catalog.is_empty() {
            return Vec::new();
        }
        vec![Box::new(crate::skill::SkillProvider::new(prepared.catalog))]
    }
}

impl MountSource for MarketSource {
    fn id(&self) -> &'static str {
        "market"
    }
    fn settings_descriptors(&self, _: &Connection) -> Vec<ToolDescriptor> {
        crate::market::builtin_descriptors()
    }
    fn mount(&self, ctx: &MountCtx<'_>) -> Vec<Box<dyn ToolProvider>> {
        if !ctx.cloud {
            return Vec::new();
        }
        vec![Box::new(crate::market::MarketToolsProvider {
            skills_dir: ctx.state.skills_dir.clone(),
            app: ctx.state.app.clone(),
        })]
    }
}

struct McpToolProvider {
    server_id: String,
    server_name: String,
    descriptors: Vec<ToolDescriptor>,
    client: Option<std::sync::Arc<McpClient>>,
    /// 可选：对话路径带回 AgentState 以便更新 live 状态 / 日志。
    statuses: Option<std::sync::Arc<crate::mcp_admin::status::ConnStatusStore>>,
    logs: Option<std::sync::Arc<crate::mcp_admin::logs::McpLogBuffer>>,
    app: Option<tauri::AppHandle>,
}

impl ToolProvider for McpToolProvider {
    fn descriptors(&self) -> Vec<ToolDescriptor> {
        self.descriptors.clone()
    }
    fn execute(&self, call: &crate::agent_tools::ToolCall) -> Result<ToolOutput, String> {
        self.execute_cancellable(call, &std::sync::atomic::AtomicBool::new(false))
    }
    fn execute_cancellable(
        &self,
        call: &crate::agent_tools::ToolCall,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<ToolOutput, String> {
        let client = self.client.as_ref().ok_or_else(|| {
            let msg = format!("{ERR_UNREACHABLE}: {} 未连接", self.server_name);
            self.note_call_err(&msg);
            msg
        })?;
        // 分页字段仅引擎认识，转发上游前剥离。
        let forward = crate::agent_tools::ToolCall {
            name: call.name.clone(),
            args: crate::tool_paging::strip_paging_args(&call.args),
        };
        if let Some(logs) = &self.logs {
            logs.push(
                Some(&self.server_id),
                Some(&self.server_name),
                "call_tool",
                "info",
                &format!("调用 {}", call.name),
            );
        }
        match client.call_tool_cancellable(&forward, cancel) {
            Ok(out) => {
                if let Some(logs) = &self.logs {
                    logs.push(
                        Some(&self.server_id),
                        Some(&self.server_name),
                        "call_tool",
                        "info",
                        &format!("{} 完成", call.name),
                    );
                }
                Ok(out)
            }
            Err(e) => {
                self.note_call_err(&e);
                Err(e)
            }
        }
    }
}

impl McpToolProvider {
    fn note_call_err(&self, err: &str) {
        if let Some(statuses) = &self.statuses {
            let status = if err.contains("mcp_timeout") {
                crate::mcp_admin::status::McpConnStatus::Degraded
            } else {
                crate::mcp_admin::status::McpConnStatus::Error
            };
            crate::mcp_admin::status::publish(
                statuses,
                self.app.as_ref(),
                &self.server_id,
                status,
                Some(err.to_string()),
            );
        }
        if let Some(logs) = &self.logs {
            logs.push(
                Some(&self.server_id),
                Some(&self.server_name),
                "call_tool",
                "error",
                err,
            );
        }
    }
}

use crate::agent_tools::ToolOutput;

impl MountSource for McpSource {
    fn id(&self) -> &'static str {
        "mcp"
    }
    fn settings_descriptors(&self, _: &Connection) -> Vec<ToolDescriptor> {
        Vec::new()
    }
    fn mount(&self, ctx: &MountCtx<'_>) -> Vec<Box<dyn ToolProvider>> {
        if !ctx.cloud {
            return Vec::new();
        }
        let mut out = Vec::new();
        for row in list_raw(ctx.conn).unwrap_or_default() {
            if !row.enabled {
                continue;
            }
            let descriptors: Vec<ToolDescriptor> = row
                .tool_cache
                .as_ref()
                .and_then(|c| serde_json::from_str(c).ok())
                .unwrap_or_default();
            if descriptors.is_empty() {
                continue;
            }
            let remote = row.transport == "http";
            let descriptors = descriptors
                .into_iter()
                .map(|mut d| {
                    d.remote = remote;
                    d
                })
                .collect();
            out.push(Box::new(McpToolProvider {
                server_id: row.id.clone(),
                server_name: row.name.clone(),
                descriptors,
                client: ctx.state.manager.get(&row.id),
                statuses: Some(ctx.state.statuses.clone()),
                logs: Some(ctx.state.logs.clone()),
                app: ctx.state.app.clone(),
            }) as Box<dyn ToolProvider>);
        }
        out
    }
}

impl MountSource for McpResourceSource {
    fn id(&self) -> &'static str {
        "mcp_resources"
    }
    fn settings_descriptors(&self, _: &Connection) -> Vec<ToolDescriptor> {
        Vec::new()
    }
    fn mount(&self, ctx: &MountCtx<'_>) -> Vec<Box<dyn ToolProvider>> {
        if !ctx.cloud {
            return Vec::new();
        }
        crate::mcp_proto::resource_provider(ctx.conn, ctx.state)
            .into_iter()
            .collect()
    }
}
