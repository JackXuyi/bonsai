//! 会话预设只收窄目录（plan-agent-seams D9）。

use crate::agent_tools::{ToolAccess, ToolCall, ToolDescriptor, ToolOutput, ToolProvider};

pub const PRESET_STANDARD: &str = "standard";
pub const PRESET_READ_ONLY: &str = "read_only";

pub fn parse_preset(raw: &str) -> Result<&'static str, String> {
    match raw {
        PRESET_STANDARD => Ok(PRESET_STANDARD),
        PRESET_READ_ONLY => Ok(PRESET_READ_ONLY),
        _ => Err("bad_tool_preset".into()),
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
