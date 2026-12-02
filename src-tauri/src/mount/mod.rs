//! 进程内挂载表（plan-agent-seams v1 M0）。
//!
//! 设置页与回合读同一张 `MountSource` 登记。卸载 = 下一轮 `mount` 返回空。

mod assemble;
mod ctx;
mod inventory;
mod preset;
mod source;

#[cfg(test)]
mod tests;

pub use assemble::assemble;
pub use ctx::MountCtx;
pub use inventory::settings_descriptors;
pub use preset::{filter_read_only, parse_preset, PRESET_READ_ONLY, PRESET_STANDARD};
pub use source::MountSource;
