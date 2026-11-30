//! W3 / P2-5：本地数据可携带（导出 zip / 导入暂存+重启）。
//! 方案：`docs/zh/plan-data-portability/v1`。

pub mod export;
pub mod import;
mod manifest;

pub use import::apply_pending_import_if_any;

pub(crate) use manifest::{
    SETTINGS_ALLOWLIST, SECRET_SETTING_KEYS, PortabilityManifest, PORTABILITY_VERSION,
};

/// App data 下暂存目录名（启动时消费）。
pub const PENDING_DIR: &str = "portable_import_pending";

#[cfg(test)]
mod tests;
