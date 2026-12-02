//! 一轮挂载需要的只读上下文。

use rusqlite::Connection;

use crate::calendar::CalendarAccess;
use crate::mcp_admin::AgentState;

pub struct MountCtx<'a> {
    pub conn: &'a Connection,
    pub state: &'a AgentState,
    pub user_text: &'a str,
    pub calendar_access: CalendarAccess,
    pub cloud: bool,
    pub pinned_skill_ids: &'a [String],
    pub session_id: &'a str,
}
