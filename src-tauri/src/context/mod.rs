//! 上下文预算（`docs/zh/plan-context.md` v0.1 §4 / T1）。
//!
//! 这一层只回答三个问题，**全部是纯函数**——不读库、不发请求、不依赖模型：
//!
//! 1. 这段文本大概多少 token？ → [`estimate`]
//! 2. 这个模型的窗口有多大？ → [`window_for`]
//! 3. 每个上下文分段最多给多少？ → [`Segment::cap`]
//!
//! 为什么不用 tokenizer：`tiktoken` 要几 MB BPE 文件与网络，而这里只需要
//! 「不低估」。低估的代价是 400 或本地窗口静默截断（连人格宪法一起丢），
//! 高估的代价只是少放一轮历史——所以估算系数一律保守取高，偏差再用
//! provider 的 `usage.prompt_tokens` 回流校准（T7）。
//!
//! T1 只做纯函数（估算器 / 窗口表 / 预算 / 分段上限），T2 接上装配
//! [`build`]（含 L0 按预算丢最旧轮），T3 补轮内压缩（[`compact_tool_result`]
//! 与 [`trim_tool_catalog`]），T6 补摘要（[`digest_line`] / [`digest_merge`]；
//! 写库与 L2 重写在 `memory::db` / `memory::consolidate`）。
//!
//! 会话压缩阶梯（[`plan-memory-layers/v1`](../../../docs/zh/plan-memory-layers/v1/index.md)）：
//! **C0** = [`build`] 预算裁剪；**C1** = 抽取式 digest（预算丢轮 ∨ 超 Y）；
//! **C2** = 夜间模型重写。常量 **X/Y/Z** = [`KEEP_RAW_TURNS`] /
//! [`COMPRESS_AFTER_TURNS`] / [`DIGEST_SECONDARY_AFTER_TURNS`]。

mod assemble;
mod budget;
mod compress;
mod derive;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod local_ctx_tests;

pub use assemble::*;
pub use budget::*;
pub use compress::*;
pub use derive::*;
