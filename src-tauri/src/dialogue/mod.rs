//! L5 dialogue pipeline (plan-dialogue-split).
//!
//! persona prompt (L3) → DialogueBackend → anti-sycophancy filter → memory.
//! Submodules are a pure file split: behavior stays in `chat_turn_inner`.

mod cloud_forced;
mod cloud_loop;
mod cloud_plan;
mod cloud_resume;
mod cloud_router;
mod cloud_util;
mod delivery;
pub mod display_blocks;
mod skill_preload;
/// Tauri commands live in a **public** submodule so `generate_handler!`
/// can see the inventory macros (`__cmd__*`) next to the fn items.
pub mod commands;
mod llm_call;
mod local_honesty;
mod local_legs;
mod persist;
mod proactive;
mod prompt;
mod summary_turn;
mod trace;
mod turn;
mod types;

#[cfg(test)]
mod tests;

// ---- public API (stable paths for predict / frontend payload types) ----
pub use proactive::{proactive_iteration, proactive_text, spawn_proactive};
pub use turn::{chat_turn, chat_turn_streaming, chat_turn_streaming_with_kit, chat_turn_with_kit};
pub use types::{
    DeliveryItem, DialogueOutcome, FailureInfo, ProactiveReply, TaskCard, TaskStep,
    PROACTIVE_POLL_SECS, PROACTIVE_SESSION,
};

// ---- crate-visible re-exports so `tests` can `use super::*` ----
#[cfg(test)]
pub(crate) use cloud_plan::*;
pub(crate) use cloud_router::SETTING_CLOUD_MULTI_AGENT_ROUTER;
#[cfg(test)]
pub(crate) use cloud_router::{mount_force_domains, RouteDomain};
pub(crate) use cloud_util::*;
#[cfg(test)]
pub(crate) use local_honesty::*;
#[cfg(test)]
pub(crate) use local_legs::*;
#[cfg(test)]
pub(crate) use prompt::{
    env_prefix, mood_str, system_prompt,
};
#[cfg(test)]
pub(crate) use types::FALLBACK_REPLY;
