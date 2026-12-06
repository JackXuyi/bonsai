//! 自动提取 Skill（docs/zh/plan-skill-auto-extract.md + v3 M3）。
//!
//! 事件入队（KV）+ 夜间/手动成包；落盘只走 `skill::create_skill_pack`。
//! 严禁投影 `trace_steps.prompt`（防自噬）。SCHEMA 不 bump，状态在 settings KV。
//! M3：草稿超时淘汰 + 启用后使用计数（见 `run::gc_stale_drafts` / `record_skill_use`）。
//! 入选对齐 memory：规则只认显式固化指令；其余成功对话交给模型抽象方法论（可不含工具）。
//! M4：模型先标 kind；仅 methodology 建包，episodic_note / thin_tool 强制 skip；成包/skip 打结构化日志。
//! M5：相对已有自动包 add/modify/keep；描述相近则合并改写，不堆双包。
//! M6：只落盘 planning；functional/atomic 不单独建包，写入规划正文章节。
//! 成包走后台腿结构化输出；专名泄漏 / 复述当次或工具流水账 / 模型 `skip` 都不落盘。

mod evidence;
mod prompt;
mod run;
mod select;
mod state;
mod validate;
mod validate_text;
mod views;

#[cfg(test)]
mod tests;

pub use evidence::{project_evidence, Evidence};
pub use run::{
    extract_candidate, extract_now, gc_stale_drafts, record_skill_use, run_if_due, ExtractResult,
    ExtractStatus,
};
pub use select::{select_candidates, AdmitReason, Candidate, TaskSnap};
pub use state::{
    enqueue_candidate, is_feature_enabled, load_meta, load_state, save_meta, save_state,
    set_feature_enabled, AutoMeta, AutoMetaEntry, AutoState, KEY_ENABLED, KEY_META, KEY_STATE,
};
pub use validate::{make_auto_id, validate_generated, Generated};
pub use views::{dismiss_candidate, list_history_views, list_pending_views, CandidateView};

/// 显式「固化流程」短语。
pub const EXPLICIT_PHRASES: &[&str] = &[
    "以后都这样",
    "每次都",
    "记住这个流程",
    "下次照这个来",
    "下次也这样",
    "按这个流程",
    "固定成技能",
    "做成技能",
];

pub(crate) const NIGHTLY_CAP: usize = 2;
pub(crate) const FAIL_BLACKLIST: u32 = 3;
pub(crate) const BODY_HARD_MAX: usize = 4096;
pub(crate) const GEN_TIMEOUT_SECS: u64 = 60;
/// M3：从未启用的自动草稿超过该天数则删除包 + meta。
pub const DRAFT_MAX_AGE_DAYS: i64 = 14;
