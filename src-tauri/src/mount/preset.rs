//! 会话预设只收窄目录（plan-agent-seams D9）。

use crate::agent_tools::{ToolAccess, ToolCall, ToolDescriptor, ToolOutput, ToolProvider};

pub const PRESET_STANDARD: &str = "standard";
pub const PRESET_READ_ONLY: &str = "read_only";

pub const RUN_ASK: &str = "ask";
pub const RUN_PLAN: &str = "plan";
pub const RUN_DO: &str = "do";

pub fn parse_preset(raw: &str) -> Result<&'static str, String> {
    match raw {
        PRESET_STANDARD => Ok(PRESET_STANDARD),
        PRESET_READ_ONLY => Ok(PRESET_READ_ONLY),
        _ => Err("bad_tool_preset".into()),
    }
}

pub fn parse_run_mode(raw: &str) -> Result<&'static str, String> {
    match raw {
        RUN_ASK => Ok(RUN_ASK),
        RUN_PLAN => Ok(RUN_PLAN),
        RUN_DO => Ok(RUN_DO),
        _ => Err("bad_run_mode".into()),
    }
}

/// 运行模式 → 工具预设（Ask/Plan 只读；Do 标准）。
pub fn preset_for_run_mode(mode: &str) -> &'static str {
    match mode {
        RUN_ASK | RUN_PLAN => PRESET_READ_ONLY,
        _ => PRESET_STANDARD,
    }
}

/// 粗粒度预设回写运行模式（设置页「只读/标准」）。
pub fn run_mode_for_preset(preset: &str) -> &'static str {
    if preset == PRESET_READ_ONLY {
        RUN_ASK
    } else {
        RUN_DO
    }
}

/// `read_only` 丢掉非 Read 档。`standard` 原样返回。
pub fn filter_read_only(
    preset: &str,
    providers: Vec<Box<dyn ToolProvider>>,
) -> Vec<Box<dyn ToolProvider>> {
    if preset != PRESET_READ_ONLY {
        return providers;
    }
    providers
        .into_iter()
        .map(|inner| Box::new(ReadOnlyProvider { inner }) as Box<dyn ToolProvider>)
        .collect()
}

struct ReadOnlyProvider {
    inner: Box<dyn ToolProvider>,
}

impl ToolProvider for ReadOnlyProvider {
    fn descriptors(&self) -> Vec<ToolDescriptor> {
        self.inner
            .descriptors()
            .into_iter()
            .filter(|d| d.access == ToolAccess::Read)
            .collect()
    }

    fn execute(&self, call: &ToolCall) -> Result<ToolOutput, String> {
        let ask = self
            .inner
            .descriptors()
            .into_iter()
            .find(|d| d.name == call.name)
            .map(|d| d.access != ToolAccess::Read)
            .unwrap_or(true);
        if ask {
            return Err("forbidden".into());
        }
        self.inner.execute(call)
    }

    fn needs_conn(&self) -> bool {
        self.inner.needs_conn()
    }

    fn execute_with_conn(
        &self,
        conn: &rusqlite::Connection,
        call: &ToolCall,
    ) -> Result<ToolOutput, String> {
        let ask = self
            .inner
            .descriptors()
            .into_iter()
            .find(|d| d.name == call.name)
            .map(|d| d.access != ToolAccess::Read)
            .unwrap_or(true);
        if ask {
            return Err("forbidden".into());
        }
        self.inner.execute_with_conn(conn, call)
    }

    fn execute_cancellable(
        &self,
        call: &ToolCall,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<ToolOutput, String> {
        let ask = self
            .inner
            .descriptors()
            .into_iter()
            .find(|d| d.name == call.name)
            .map(|d| d.access != ToolAccess::Read)
            .unwrap_or(true);
        if ask {
            return Err("forbidden".into());
        }
        self.inner.execute_cancellable(call, cancel)
    }
}
