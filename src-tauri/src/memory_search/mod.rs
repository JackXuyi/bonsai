//! Built-in memory recall tool (plan-agent P3: 内置工具第一枚).
//!
//! The chat window only feeds the model the last few turns of the *current*
//! session (`context::HISTORY_MAX_TURNS`, trimmed oldest-first by budget),
//! so "总结一下我 18 号说了啥"
//! used to be answered from thin air. This module gives the agent pipeline
//! one deterministic, local-only capability: `memory_search`.
//!
//! Division of labor (mirrors plan-calendar.md §3.5's rule-first stance):
//! - Rust owns ALL parsing — date windows ("18号", "昨天", "3天前", "上周",
//!   "11月18日"), keyword extraction and the SQL. The 2B model only has to
//!   echo the user's utterance into `{"tool": "memory_search", "args":
//!   {"query": "…"}}`; even a garbled `query` degrades to a window scan.
//! - The model only owns the *wording* of the final answer (pipeline pass 3).
//!
//! Offering is gated by `might_recall`: without a recall signal in the user
//! text the provider is not added to the kit, so a plain chat turn keeps the
//! legacy single-round path (no extra model round trip, no catalog noise).
//!
//! Reading local dialogue events is NOT a remote capability — the call is
//! audited like every other tool (`tool_calls` row, kind `builtin`), but the
//! content is the user's own local log: no secrets, no untrusted text.

mod gate;
mod keywords;
mod provider;
mod search;
mod window;

#[cfg(test)]
mod tests;

pub use gate::{has_date_signal, might_recall, normalise};
pub use keywords::keywords_with;
#[cfg(test)]
pub(crate) use keywords::{keywords, legs};
pub use provider::{builtin_descriptor, MemorySearchProvider};
pub use search::{iso_pair, local_stamp, recall, recall_in_window, window_label, Recall};
pub use window::parse_window;

// Re-export caps used by colocated tests (`use super::*`).
#[cfg(test)]
pub(crate) use keywords::MAX_LIKE_LEGS;
#[cfg(test)]
pub(crate) use search::{MAX_DIALOGUE_ROWS, MAX_FACT_ROWS, SUMMARY_TOTAL_CHARS};
