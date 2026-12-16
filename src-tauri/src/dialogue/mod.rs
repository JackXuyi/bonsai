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
pub(crate) use cloud_loop::cloud_tool_loop;
pub(crate) use cloud_plan::*;
pub(crate) use cloud_router::{
    mount_force_domains, RouteDomain, SETTING_CLOUD_MULTI_AGENT_ROUTER,
};
pub(crate) use cloud_util::*;
pub(crate) use local_honesty::*;
pub(crate) use local_legs::*;
pub(crate) use persist::{clip, filter_json, persist_model_turn};
pub(crate) use prompt::{
    env_prefix, is_weekend_today, mood_str, system_prompt, turn_budget, turns_to_history,
};
pub(crate) use summary_turn::*;
pub(crate) use trace::TraceRecorder;
pub(crate) use turn::{call_backend_with_trace, chat_turn_inner};
pub(crate) use types::{resolve_model_reply, CHAT_TEMPERATURE, FALLBACK_REPLY, INTERRUPTED_TAIL};
