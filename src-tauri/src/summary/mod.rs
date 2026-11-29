//! Summary engine (plan-summary-skill): the 日报 / 周总结 pair.
//!
//! Two sub-skills, one engine. The packs on disk (`daily-summary`,
//! `weekly-summary`) are output contracts only — structure, length, tone,
//! the no-fabrication rules. They cannot fetch data, and on the local 2B
//! path the generic skill section is never injected at all. So the facts
//! come from here: `collect` reads a closed time window out of SQLite and
//! turns it into a bounded material block; the model only writes prose on
//! top of it. Model down → `fallback` still answers, deterministically and
//! without inventing a single event (same discipline as report.rs).
//!
//! Division of labour with report.rs: that module renders the perception
//! report page (clipboard / downloads / apps, deterministic markdown). This
//! one answers "总结一下今天 / 这周" inside the conversation, where the
//! material also spans dialogue, new facts, guess outcomes and the
//! relationship line. Both never depend on the model for *facts*.
//!
//! File split (plan-line-budget-split B7, AGENTS §12): behavior unchanged;
//! `crate::summary::*` re-exports keep stable paths.

/// Public so `generate_handler!` can see command inventory macros.
pub mod command;
mod intent;
mod material;
mod prompts;
mod window;

#[cfg(test)]
mod tests;

pub use command::weekly_report;
pub use intent::intent;
pub use material::{collect, collect_in, Digest};
pub use prompts::{contract, empty_text, fallback, prompts, render_markdown};
pub use window::{resolve_window, window, Window};

pub const DAILY_PACK: &str = "daily-summary";
pub const WEEKLY_PACK: &str = "weekly-summary";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SummaryKind {
    Daily,
    Weekly,
}

impl SummaryKind {
    pub fn id(self) -> &'static str {
        match self {
            SummaryKind::Daily => DAILY_PACK,
            SummaryKind::Weekly => WEEKLY_PACK,
        }
    }

    /// User-facing name, also what the frontend toast shows.
    pub fn name(self) -> &'static str {
        match self {
            SummaryKind::Daily => "日报",
            SummaryKind::Weekly => "周总结",
        }
    }

    /// `tool_calls.action` / outcome label suffix → `builtin:{action}`.
    pub fn action(self) -> &'static str {
        match self {
            SummaryKind::Daily => "daily_summary",
            SummaryKind::Weekly => "weekly_summary",
        }
    }

    pub(crate) fn from_pack_id(id: &str) -> Option<Self> {
        match id {
            DAILY_PACK => Some(SummaryKind::Daily),
            WEEKLY_PACK => Some(SummaryKind::Weekly),
            _ => None,
        }
    }

    /// Transcript lines the model may see (of the ≤60 recalled rows). Daily
    /// stays lean; a weekly report needs the whole week's shape.
    pub(crate) fn dialogue_sample(self) -> usize {
        match self {
            SummaryKind::Daily => 24,
            SummaryKind::Weekly => 60,
        }
    }

    pub(crate) fn fact_sample(self) -> usize {
        match self {
            SummaryKind::Daily => 6,
            SummaryKind::Weekly => 10,
        }
    }
}
