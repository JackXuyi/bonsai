//! P2 item 2 — calendar / mail tool calls (docs/zh/plan-calendar.md).
//!
//! This module owns the **only** path from the machine's calendar into bonsai.
//!
//! Invariants (plan §1 / §3.4；写路径见 plan-personal-agent-s1):
//! - **Denied ≠ empty.** A missing permission returns an error, never an
//!   empty list. "No meetings today" and "I can't see your calendar" are
//!   different sentences and must never be conflated.
//! - **Titles live only in the cache.** `calendar_cache` is disposable
//!   (TTL 5 min); titles never reach `events` or `facts`, and the audit
//!   table only records counts and outcomes.
//! - **Writes: create only.** `calendar_create` 为 Ask；改/删不做。WriteOnly
//!   权限拒绝 create（须 Full，以便冲突预览）。
//! - **Must run inside this process.** TCC attributes permission to the
//!   responsible process; a helper binary would own a second identity and
//!   the app would still see nothing (report §3.3).
//! - **Only `fullAccess` counts.** macOS 14 returns `writeOnly` for "add
//!   only" — treating any `granted` boolean as success yields a permanently
//!   empty calendar.

mod bridge;
mod cache;
pub mod commands;
mod provider;
mod runtime;
mod types;

#[cfg(test)]
mod tests;

pub use bridge::*;
pub use cache::*;
pub use commands::*;
pub use provider::{builtin_descriptors, parse_new_event, CalendarToolsProvider};
pub use runtime::*;
pub use types::*;
