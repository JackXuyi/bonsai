//! Unified dialogue LLM call + TraceRecorder instrumentation
//! (`docs/zh/plan-llm-call-trace/v1`).
//!
//! Call sites must not hand-roll `add_usage` / error-string formatting.
//! Plan/router still own their `plan_round` / `router_round` outcomes after
//! `invoke_tools` (usage already applied).

use std::time::Duration;

use crate::failure::Failure;
use crate::llm::{ChatClient, LlmError, LlmUsage, ToolMsg, ToolReply, ToolSpec};
use crate::memory::db;
use crate::persona::eval::{DialogueBackend, Turn};

use super::trace::TraceRecorder;

/// Merge provider usage and push a live `stats_tick` (replaces cloud_loop's
/// local `note_usage_tick`).
pub(crate) fn note_usage_tick(
    rec: &mut TraceRecorder,
    usage: Option<&LlmUsage>,
    on_stats: &mut Option<&mut dyn FnMut(serde_json::Value)>,
    baseline: &db::SessionStats,
) {
    if let Some(u) = usage {
        rec.add_usage(u);
    }
    if let Some(cb) = on_stats.as_mut() {
        cb(rec.stats_tick_value(baseline));
    }
}

fn format_failure_output(f: &Failure, attempts: u32) -> String {
    format!(
        "kind={} attempts={} {}",
        f.kind.as_str(),
        attempts,
        f.detail
    )
}

fn tool_calls_json(reply: &ToolReply) -> String {
    serde_json::to_string(
        &reply
            .tool_calls
            .iter()
            .map(|c| {
                serde_json::json!({
                    "tool": c.name,
                    "args": c.arguments,
                })
            })
            .collect::<Vec<_>>(),
    )
    .unwrap_or_else(|_| "[]".into())
}

/// D3: content → `output`, tool_calls JSON → `summary` when both exist;
/// tool-only → `output` is the JSON, no summary.
pub(crate) fn tools_round_bodies(reply: &ToolReply) -> (String, Option<String>, &'static str) {
    let calls = tool_calls_json(reply);
    let outcome = if reply.tool_calls.is_empty() {
        "answered"
    } else {
        "tool_calls"
    };
    let content = reply
        .content
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    match content {
        Some(text) if !reply.tool_calls.is_empty() => (text.to_string(), Some(calls), outcome),
        Some(text) => (text.to_string(), None, outcome),
        None => (calls, None, outcome),
    }
}

/// After a custom `reply*` (e.g. JSON-gated stream), apply usage/TTFT/`llm_round`.
pub(crate) fn seal_plain(
    backend: &mut dyn DialogueBackend,
    title: &str,
    system: &str,
    raw: &str,
    started: std::time::Instant,
    first_token_at: Option<Duration>,
    last_token_at: Option<Duration>,
    rec: &mut TraceRecorder,
) -> Option<Failure> {
    let usage = backend.take_usage();
    if let Some(ref u) = usage {
        rec.add_usage(u);
    }
    let ttft = first_token_at.map(|d| d.as_millis() as i64);
    let decode = match (first_token_at, last_token_at) {
        (Some(f), Some(l)) if l > f => Some((l - f).as_millis() as i64),
        _ => None,
    };
    rec.add_stream_timing(
        ttft,
        decode,
        usage.as_ref().and_then(|u| u.completion_tokens),
    );
    let f = backend.take_failure();
    let outcome = match &f {
        Some(_) if !raw.trim().is_empty() => "interrupted",
        Some(_) => "error",
        None => "answered",
    };
    let output = match &f {
        Some(x) => format_failure_output(x, x.attempts),
        None => raw.to_string(),
    };
    rec.llm_round(title, system, &output, outcome, started.elapsed());
    f
}

/// Direct-answer path (plan-retry §5.1 / plan-llm-call-trace T0).
/// Clears residual failure/usage, records TTFT on stream, writes `llm_round`.
/// `on_delta` 用 `&mut Option` 以便调用方在返回后仍能再借（如总结空回复补发）。
pub(crate) fn plain(
    backend: &mut dyn DialogueBackend,
    title: &str,
    system: &str,
    history: &[Turn],
    user_text: &str,
    temperature: f64,
    on_delta: &mut Option<&mut dyn FnMut(&str)>,
    rec: &mut TraceRecorder,
) -> (String, Option<Failure>) {
    let _ = backend.take_failure();
    let _ = backend.take_usage();
    let t = std::time::Instant::now();
    let mut first_token_at: Option<Duration> = None;
    let mut last_token_at: Option<Duration> = None;
    let raw = match on_delta.as_deref_mut() {
        Some(cb) => {
            let mut wrap = |d: &str| {
                if !d.is_empty() {
                    let elapsed = t.elapsed();
                    if first_token_at.is_none() {
                        first_token_at = Some(elapsed);
                    }
                    last_token_at = Some(elapsed);
                }
                cb(d);
            };
            backend.reply_streaming(system, history, user_text, temperature, &mut wrap)
        }
        None => backend.reply(system, history, user_text, temperature),
    };
    let f = seal_plain(
        backend,
        title,
        system,
        &raw,
        t,
        first_token_at,
        last_token_at,
        rec,
    );
    (raw, f)
}

/// Tools HTTP + usage/stats only. Caller records `plan_round` /
/// `router_round` / custom steps afterward.
pub(crate) fn invoke_tools(
    client: &dyn ChatClient,
    msgs: &[ToolMsg],
    tools: &[ToolSpec],
    temperature: f64,
    timeout: u64,
    rec: &mut TraceRecorder,
    on_stats: &mut Option<&mut dyn FnMut(serde_json::Value)>,
    baseline: Option<&db::SessionStats>,
) -> Result<ToolReply, LlmError> {
    let out = client.chat_with_tools(msgs, tools, temperature, timeout);
    if let Ok(ref reply) = out {
        if let Some(base) = baseline {
            note_usage_tick(rec, reply.usage.as_ref(), on_stats, base);
        } else if let Some(u) = reply.usage.as_ref() {
            rec.add_usage(u);
        }
    }
    out
}

/// Record a successful tools `llm_round` with D3 output/summary split.
pub(crate) fn record_llm_tools_round(
    rec: &mut TraceRecorder,
    title: &str,
    msgs: &[ToolMsg],
    reply: &ToolReply,
    dur: Duration,
) {
    let prompt = serde_json::to_string(msgs).unwrap_or_default();
    let (output, summary, outcome) = tools_round_bodies(reply);
    rec.llm_round_full(title, &prompt, &output, outcome, dur, summary.as_deref());
}

/// Record a failed tools `llm_round` (`kind=… attempts=… detail`).
pub(crate) fn record_llm_tools_error(
    rec: &mut TraceRecorder,
    title: &str,
    msgs: &[ToolMsg],
    f: &Failure,
    attempts_label: u32,
    dur: Duration,
) {
    let prompt = serde_json::to_string(msgs).unwrap_or_default();
    rec.llm_round(
        title,
        &prompt,
        &format_failure_output(f, attempts_label.max(1)),
        "error",
        dur,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::ToolCallReq;

    fn reply(content: Option<&str>, tools: &[(&str, &str)]) -> ToolReply {
        ToolReply {
            content: content.map(str::to_string),
            tool_calls: tools
                .iter()
                .map(|(n, a)| ToolCallReq {
                    id: "1".into(),
                    name: (*n).into(),
                    arguments: serde_json::from_str(a).unwrap_or(serde_json::json!({})),
                })
                .collect(),
            finish_reason: "stop".into(),
            usage: None,
        }
    }

    #[test]
    fn d3_content_with_tools_puts_calls_in_summary() {
        let r = reply(Some("你好"), &[("memory_search", "{\"q\":\"x\"}")]);
        let (out, summary, outcome) = tools_round_bodies(&r);
        assert_eq!(out, "你好");
        assert_eq!(outcome, "tool_calls");
        let s = summary.expect("summary");
        assert!(s.contains("memory_search"));
    }

    #[test]
    fn d3_tools_only_output_is_json() {
        let r = reply(None, &[("web_search", "{}")]);
        let (out, summary, outcome) = tools_round_bodies(&r);
        assert!(out.contains("web_search"));
        assert!(summary.is_none());
        assert_eq!(outcome, "tool_calls");
    }

    #[test]
    fn d3_prose_only() {
        let r = reply(Some(" done \n"), &[]);
        let (out, summary, outcome) = tools_round_bodies(&r);
        assert_eq!(out, "done");
        assert!(summary.is_none());
        assert_eq!(outcome, "answered");
    }
}
