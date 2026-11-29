//! 通用重试与失败恢复（plan-retry.md §4）+ 后台循环守卫
//! （plan-loop-supervisor.md）。
//!
//! 一句话：失败不是异常分支，是**每层都有名字、有预算、有出口**的正常状态。
//!
//! 本模块做判定与算术：把 `LlmError` / 工具错误串 / `rusqlite::Error`
//! 收敛成同一个 [`Failure`]，并提供确定性的 [`Backoff`]。另含后台 loop 的
//! [`PanicGuard`] / [`spawn_guarded`] / [`LoopRegistry`]。
//!
//! 三条硬规矩（对应 plan-retry §3 不变量）：
//! - 只有 [`FailureKind::retryable`] 为真的 kind 才允许重试；
//! - 分类**只此一处**（字符串匹配在这退役，别在调用点再写 `starts_with`）；
//! - 退避必须可复现：同样的 attempt 得到同样的毫秒数，测试才能断言确切值。

mod backoff;
/// Tauri commands 放公开子模块，供 `generate_handler!` 寻址（对齐 dialogue/mcp_admin）。
pub mod commands;
mod kind;
mod loop_guard;

#[cfg(test)]
mod tests;

pub use backoff::{
    Backoff, JobGuard, JobState, JOB, JOB_DAILY_FAIL_CAP, MODEL, MODEL_RETRIES, STREAM,
    STREAM_RETRIES, TOOL, TOOL_RETRIES,
};
pub use commands::{
    failures_recent, list_recent_failures, loop_autorestart_get, loop_autorestart_set, loops_status,
    FailureRecentDto,
};
pub use kind::{is_busy_db, is_corrupt_db, Failure, FailureKind};
pub use loop_guard::{
    maybe_autorestart, on_loop_cap, record_loop_stop, spawn_guarded, try_heartbeat, try_register,
    LoopRegistry, LoopStatusDto, PanicGuard, LOOP_NAMES, SETTING_AUTORESTART,
};
