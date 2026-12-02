//! 能力挂载：设置页描述符与本轮 provider 分开。

use rusqlite::Connection;

use crate::agent_tools::{ToolDescriptor, ToolProvider};

use super::ctx::MountCtx;

pub trait MountSource: Send + Sync {
    fn id(&self) -> &'static str;
    /// 设置页清单。不受本轮语句、云端开关影响。
    fn settings_descriptors(&self, conn: &Connection) -> Vec<ToolDescriptor>;
    /// 本轮可执行提供者。空 = 未挂载。
    fn mount(&self, ctx: &MountCtx<'_>) -> Vec<Box<dyn ToolProvider>>;
}
