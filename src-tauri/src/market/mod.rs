//! Capability market（plan-capability-market/v1）：策展目录 + 本机 join + 安装编排。
//!
//! 落盘只走既有 MCP/Skill API；本模块不做第二套连接器。

mod catalog;
pub mod cmds;
mod install;
mod local;
mod tools;

#[cfg(test)]
mod tests;

pub use catalog::{load_catalog, CatalogSource};
pub use install::InstallFields;
pub use local::{InstallState, LocalCapability, LocalOrigin, MergedItem};
pub use tools::{builtin_descriptors, MarketToolsProvider};

/// 发版种子（编译进二进制，断网仍可展示）。
pub const SEED_INDEX: &str = include_str!("../../resources/market/index.json");

pub const ERR_UNREACHABLE: &str = "market_unreachable";
pub const ERR_BAD_SCHEMA: &str = "market_bad_schema";
pub const ERR_UNKNOWN_ID: &str = "market_unknown_id";
pub const ERR_BLOCKED_COMMAND: &str = "market_blocked_command";
pub const ERR_ALREADY: &str = "already_installed";
pub const ERR_DISCOVER_HINT: &str = "market_discover_hint";
pub const ERR_NEEDS_FIELDS: &str = "market_needs_fields";
