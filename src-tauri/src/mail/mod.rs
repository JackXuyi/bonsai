//! P3-1 — 邮件只读 + 草稿 + 标已读（docs/zh/plan-mail/v2；roadmap G-04）。
//!
//! Apple Mail 无公开 API：路径走 AppleScript（Automation 权限）。
//! 不变量见 plan：Denied ≠ empty；不读正文；不落长期记忆；永不 send。

mod access;
mod fetch;
pub mod provider;

#[cfg(test)]
mod tests;

pub use access::*;
pub use fetch::*;
pub use provider::*;
