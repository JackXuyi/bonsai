//! P3-1 / S2 — 邮件只读 + 草稿 + 标已读 + 可选发送（plan-mail；plan-personal-agent-s2）。
//!
//! Apple Mail 无公开 API：路径走 AppleScript（Automation 权限）。
//! 不变量：Denied ≠ empty；不读正文；不落长期记忆；`mail_draft` 永不 send；
//! **仅** `mail_send`（Ask + `tools.mail.send`）可 send。

mod access;
mod fetch;
pub mod provider;

#[cfg(test)]
mod tests;

pub use access::*;
pub use fetch::*;
pub use provider::*;
