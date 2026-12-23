//! In-memory turn trace collector (spec-s8 + plan-session-stats P1).

use std::time::Duration;

use rusqlite::Connection;

use crate::llm::{LlmUsage, DECODE_MIN_MS};
use crate::memory::db;

use super::display_blocks::DisplayBlock;

/// One `context_budget` observation (latest turn wins in SessionStats).
pub(crate) struct ContextBudgetObservation {
    pub est: i64,
    pub usable: i64,
    pub window: i64,
    pub dropped: i64,
    pub context_pct: Option<f64>,
    /// system prompt 估算。
    pub system: i64,
    /// tools[] 定义估算（云端工具循环才非 0）。
    pub tools: i64,
    /// 历史轮 + 本轮用户消息估算。
    pub messages: i64,
}

/// In-memory collector for one turn's trace steps (spec-s8 §3.1). Steps
/// accumulate while the pipeline runs; the finished draft is persisted in
/// the SAME lock scope that writes the dialogue events (one transaction).
/// D1 (2026-11-20): prompts/outputs are stored full-text — no clipping.
pub(crate) struct TraceRecorder {
    started: std::time::Instant,
    steps: Vec<db::TraceStepDraft>,
    /// The current user message. It travels as the user message (NOT inside
    /// the system prompt), so without this field every trace step hides what
    /// the user actually asked (2026-11-21 /trace 盲点).
    user_text: Option<String>,
    /// T5 v17：本轮失败类别与重试次数（来自 error llm_round 步，落 turn_trace
    /// 两列——诊断页「最近一周失败分布」的数据源，plan-retry §6）。
    error_kind: Option<String>,
    attempts: Option<i64>,
    /// plan-session-stats / plan-context T7
    prompt_tokens_est: Option<i64>,
    prompt_tokens_actual: Option<i64>,
    dropped_turns: Option<i64>,
    completion_tokens: Option<i64>,
    cache_read_tokens: Option<i64>,
    cache_write_tokens: Option<i64>,
    /// Σ TTFT over streamed LLM legs that saw a first token.
    ttft_ms: i64,
    ttft_steps: i64,
    /// Σ decode windows that pass the ≥200ms guard (+ matching tokens).
    decode_ms: i64,
    decode_tokens: i64,
    /// Running Σ so `stats_tick` does not rescan steps.
    llm_ms: i64,
    tool_ms: i64,
    context_pct: Option<f64>,
    context_usable: Option<i64>,
    context_window: Option<i64>,
    context_system: Option<i64>,
    context_tools: Option<i64>,
    context_messages: Option<i64>,
    /// 气泡展示块（plan-chat-structured-display v2）；空 = 不落库。
    display_blocks: Vec<DisplayBlock>,
}

impl TraceRecorder {
    /// Recorder that stamps the current user message onto every step.
    pub(crate) fn with_user(user: &str) -> Self {
        Self {
            started: std::time::Instant::now(),
            steps: Vec::new(),
            user_text: Some(user.into()),
            error_kind: None,
            attempts: None,
            prompt_tokens_est: None,
            prompt_tokens_actual: None,
            dropped_turns: None,
            completion_tokens: None,
            cache_read_tokens: None,
            cache_write_tokens: None,
            ttft_ms: 0,
            ttft_steps: 0,
            decode_ms: 0,
            decode_tokens: 0,
            llm_ms: 0,
            tool_ms: 0,
            context_pct: None,
            context_usable: None,
            context_window: None,
            context_system: None,
            context_tools: None,
            context_messages: None,
            display_blocks: Vec::new(),
        }
    }

    /// 气泡展示块：本轮结束随 trace 一起写 turn_trace.blocks_json。
    pub(crate) fn set_display_blocks(&mut self, blocks: Vec<DisplayBlock>) {
        self.display_blocks = blocks;
    }

    /// Context budget observation (est / dropped / pct for stats_tick).
    pub(crate) fn set_context_budget(&mut self, obs: ContextBudgetObservation) {
        self.prompt_tokens_est = Some(obs.est);
        self.dropped_turns = Some(obs.dropped);
        self.context_pct = obs.context_pct;
        self.context_usable = Some(obs.usable);
        self.context_window = Some(obs.window);
        self.context_system = Some(obs.system);
        self.context_tools = Some(obs.tools);
        self.context_messages = Some(obs.messages);
    }

    /// Merge provider usage (Σ across tool-loop HTTP requests).
    pub(crate) fn add_usage(&mut self, usage: &LlmUsage) {
        if let Some(p) = usage.prompt_tokens {
            self.prompt_tokens_actual = Some(self.prompt_tokens_actual.unwrap_or(0) + p);
        }
        if let Some(c) = usage.completion_tokens {
            self.completion_tokens = Some(self.completion_tokens.unwrap_or(0) + c);
        }
        if let Some(r) = usage.cache_read_tokens {
            self.cache_read_tokens = Some(self.cache_read_tokens.unwrap_or(0) + r);
        }
        if let Some(w) = usage.cache_write_tokens {
            self.cache_write_tokens = Some(self.cache_write_tokens.unwrap_or(0) + w);
        }
    }

    /// Record streamed first-token / decode window. Decode only accrues when
    /// `decode_ms >= DECODE_MIN_MS` and `completion_tokens` is known (>0).
    pub(crate) fn add_stream_timing(
        &mut self,
        ttft_ms: Option<i64>,
        decode_ms: Option<i64>,
        completion_tokens: Option<i64>,
    ) {
        if let Some(ttft) = ttft_ms.filter(|v| *v >= 0) {
            self.ttft_ms = self.ttft_ms.saturating_add(ttft);
            self.ttft_steps += 1;
        }
        if let (Some(dec), Some(tok)) = (decode_ms, completion_tokens) {
            if dec >= DECODE_MIN_MS && tok > 0 {
                self.decode_ms = self.decode_ms.saturating_add(dec);
                self.decode_tokens = self.decode_tokens.saturating_add(tok);
            }
        }
    }

    /// In-flight + baseline → Channel `stats_tick` payload (hint only).
    pub(crate) fn stats_tick_value(&self, baseline: &db::SessionStats) -> serde_json::Value {
        let llm_ms = baseline.llm_ms + self.llm_ms;
        let tool_ms = baseline.tool_ms + self.tool_ms;
        let steps = baseline.steps + self.steps.len() as i64;
        // Current turn not yet persisted → turns = baseline (+1 if we already
        // have steps, so the strip shows progress mid-turn).
        let turns = if self.steps.is_empty() {
            baseline.turns
        } else {
            baseline.turns + 1
        };
        let decode_ms = baseline.decode_ms + self.decode_ms;
        let decode_tokens = baseline.decode_tokens + self.decode_tokens;
        let tps = if decode_ms >= DECODE_MIN_MS && decode_tokens > 0 {
            Some((decode_tokens as f64) / (decode_ms as f64) * 1000.0)
        } else {
            baseline.tps
        };
        let prompt = sum_opt(baseline.prompt_tokens, self.prompt_tokens_actual);
        let completion = sum_opt(baseline.completion_tokens, self.completion_tokens);
        let cache_read = sum_opt(baseline.cache_read, self.cache_read_tokens);
        let cache_write = sum_opt(baseline.cache_write, self.cache_write_tokens);
        let cache_hit_rate = cache_hit_rate(prompt, cache_read, cache_write);
        let context_pct = self.context_pct.or(baseline.context_pct);
        let context_est = self.prompt_tokens_est.or(baseline.context_est);
        let context_usable = self.context_usable.or(baseline.context_usable);
        let context_window = self.context_window.or(baseline.context_window);
        let context_system = self.context_system.or(baseline.context_system);
        let context_tools = self.context_tools.or(baseline.context_tools);
        let context_messages = self.context_messages.or(baseline.context_messages);
        serde_json::json!({
            "turns": turns,
            "steps": steps,
            "llmMs": llm_ms,
            "toolMs": tool_ms,
            "ttftMs": baseline.ttft_ms + self.ttft_ms,
            "ttftSteps": baseline.ttft_steps + self.ttft_steps,
            "decodeMs": decode_ms,
            "decodeTokens": decode_tokens,
            "promptTokens": prompt,
            "completionTokens": completion,
            "cacheRead": cache_read,
            "cacheWrite": cache_write,
            "cacheHitRate": cache_hit_rate,
            "contextPct": context_pct,
            "contextEst": context_est,
            "contextUsable": context_usable,
            "contextWindow": context_window,
            "contextSystem": context_system,
            "contextTools": context_tools,
            "contextMessages": context_messages,
            "tps": tps,
        })
    }

    fn push_step(&mut self, step: db::TraceStepDraft) {
        // plan-llm-call-trace D1：凡真实 HTTP 模型腿都计入 llm_ms。
        match step.step_kind.as_str() {
            "llm_round" | "plan_submit" | "router_domains" => {
                self.llm_ms = self.llm_ms.saturating_add(step.duration_ms.unwrap_or(0));
            }
            "tool_call" => {
                self.tool_ms = self.tool_ms.saturating_add(step.duration_ms.unwrap_or(0));
            }
            _ => {}
        }
        self.steps.push(step);
    }

    /// One model round: title, full prompt, raw output, outcome label.
    pub(crate) fn llm_round(
        &mut self,
        title: &str,
        prompt: &str,
        output: &str,
        outcome: &str,
        dur: std::time::Duration,
    ) {
        self.llm_round_full(title, prompt, output, outcome, dur, None);
    }

    /// D3：可选 `summary`（云端 tools 成功且有正文时挂 tool_calls JSON）。
    pub(crate) fn llm_round_full(
        &mut self,
        title: &str,
        prompt: &str,
        output: &str,
        outcome: &str,
        dur: std::time::Duration,
        summary: Option<&str>,
    ) {
        if outcome == "error" {
            // v17：error 轮的 output 形如 "kind=… attempts=… detail…"——
            // 解析出来落 turn_trace 两列（解析失败只丢观测，不丢正文）。
            for part in output.split_whitespace() {
                if let Some(k) = part.strip_prefix("kind=") {
                    self.error_kind = Some(k.to_string());
                }
                if let Some(a) = part.strip_prefix("attempts=").and_then(|v| v.parse().ok()) {
                    self.attempts = Some(a);
                }
            }
        }
        self.push_step(db::TraceStepDraft {
            step_kind: "llm_round".into(),
            title: title.into(),
            prompt: Some(prompt.into()),
            output: Some(output.into()),
            args_json: None,
            summary: summary.map(Into::into),
            outcome: Some(outcome.into()),
            duration_ms: Some(dur.as_millis() as i64),
            user_text: self.user_text.clone(),
        });
    }

    /// One audited tool execution.
    pub(crate) fn tool_call(
        &mut self,
        name: &str,
        args_json: &str,
        summary: &str,
        outcome: &str,
        output: Option<&str>,
        dur: std::time::Duration,
    ) {
        self.push_step(db::TraceStepDraft {
            step_kind: "tool_call".into(),
            title: format!("工具调用 · {name}"),
            prompt: None,
            output: output.map(Into::into),
            args_json: Some(args_json.into()),
            summary: Some(summary.into()),
            outcome: Some(outcome.into()),
            duration_ms: Some(dur.as_millis() as i64),
            user_text: self.user_text.clone(),
        });
    }

    /// 规划轮（plan-planning T2）：一次独立的计划提交请求。step_kind 固定
    /// `plan_submit`，T5 的 trace 计划卡据此识别；失败也留 step（A8）。
    pub(crate) fn plan_round(&mut self, prompt: &str, output: &str, outcome: &str, dur: Duration) {
        self.push_step(db::TraceStepDraft {
            step_kind: "plan_submit".into(),
            title: "规划轮".into(),
            prompt: Some(prompt.into()),
            output: Some(output.into()),
            args_json: None,
            summary: None,
            outcome: Some(outcome.into()),
            duration_ms: Some(dur.as_millis() as i64),
            user_text: self.user_text.clone(),
        });
    }

    /// 域路由轮（plan-perception-forced-edge P1）：`route_domains` 特判。
    pub(crate) fn router_round(
        &mut self,
        prompt: &str,
        output: &str,
        outcome: &str,
        dur: Duration,
    ) {
        self.push_step(db::TraceStepDraft {
            step_kind: "router_domains".into(),
            title: "域路由轮".into(),
            prompt: Some(prompt.into()),
            output: Some(output.into()),
            args_json: None,
            summary: None,
            outcome: Some(outcome.into()),
            duration_ms: Some(dur.as_millis() as i64),
            user_text: self.user_text.clone(),
        });
    }

    /// T5 计划步骤状态：状态桥每次回写 plan_json 后记一条，output 是结构化
    /// JSON（seq/status/attempts/tool_call_id），前端 /trace 计划卡据此展示
    /// 步骤状态并关联真实 tool_calls 审计行（A10：无凭空步骤）。
    pub(crate) fn step_state(
        &mut self,
        seq: usize,
        status: &str,
        attempts: usize,
        tool_call_id: Option<i64>,
        outcome: &str,
    ) {
        let payload = serde_json::json!({
            "seq": seq,
            "status": status,
            "attempts": attempts,
            "tool_call_id": tool_call_id,
        });
        self.push_step(db::TraceStepDraft {
            step_kind: "step_state".into(),
            title: format!("计划步骤 {} · {}", seq + 1, status),
            prompt: None,
            output: Some(payload.to_string()),
            args_json: None,
            summary: None,
            outcome: Some(outcome.into()),
            duration_ms: None,
            user_text: self.user_text.clone(),
        });
    }

    /// A non-model step (rule checks, retries, filter).
    pub(crate) fn simple(
        &mut self,
        step_kind: &str,
        title: &str,
        outcome: &str,
        output: Option<&str>,
    ) {
        self.push_step(db::TraceStepDraft {
            step_kind: step_kind.into(),
            title: title.into(),
            prompt: None,
            output: output.map(Into::into),
            args_json: None,
            summary: None,
            outcome: Some(outcome.into()),
            duration_ms: None,
            user_text: self.user_text.clone(),
        });
    }

    /// Serialize the turn (master + steps) and return its id. `user` /
    /// `reply` feed the trace page's summary card (spec-s8 §5.3).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn persist(
        &self,
        conn: &Connection,
        session_id: &str,
        user_event_id: Option<i64>,
        assistant_event_id: Option<i64>,
        kind: &str,
        model_used: bool,
        tool_label: Option<String>,
        filter_report: Option<String>,
        user: Option<&str>,
        reply: Option<&str>,
    ) -> rusqlite::Result<i64> {
        db::trace_turn_persist(
            conn,
            &db::TraceTurnDraft {
                session_id: session_id.to_string(),
                kind: kind.into(),
                model_used,
                tool_label,
                filter_report,
                duration_ms: Some(self.started.elapsed().as_millis() as i64),
                user_text: user.map(Into::into),
                reply_text: reply.map(Into::into),
                error_kind: self.error_kind.clone(),
                attempts: self.attempts,
                prompt_tokens_est: self.prompt_tokens_est,
                prompt_tokens_actual: self.prompt_tokens_actual,
                dropped_turns: self.dropped_turns,
                completion_tokens: self.completion_tokens,
                cache_read_tokens: self.cache_read_tokens,
                cache_write_tokens: self.cache_write_tokens,
                ttft_ms: if self.ttft_steps > 0 {
                    Some(self.ttft_ms)
                } else {
                    None
                },
                ttft_steps: if self.ttft_steps > 0 {
                    Some(self.ttft_steps)
                } else {
                    None
                },
                decode_ms: if self.decode_ms > 0 {
                    Some(self.decode_ms)
                } else {
                    None
                },
                decode_tokens: if self.decode_tokens > 0 {
                    Some(self.decode_tokens)
                } else {
                    None
                },
                blocks_json: if self.display_blocks.is_empty() {
                    None
                } else {
                    serde_json::to_string(&self.display_blocks).ok()
                },
                steps: self.steps.clone(),
            },
            user_event_id,
            assistant_event_id,
        )
    }
}

fn sum_opt(a: Option<i64>, b: Option<i64>) -> Option<i64> {
    match (a, b) {
        (None, None) => None,
        (Some(x), None) | (None, Some(x)) => Some(x),
        (Some(x), Some(y)) => Some(x.saturating_add(y)),
    }
}

fn cache_hit_rate(
    prompt: Option<i64>,
    cache_read: Option<i64>,
    cache_write: Option<i64>,
) -> Option<f64> {
    let read = cache_read.unwrap_or(0);
    let write = cache_write.unwrap_or(0);
    if cache_read.is_none() && cache_write.is_none() {
        return None;
    }
    // Uncached input ≈ prompt − cache_read when prompt includes cache (DeepSeek /
    // OpenAI style). Floor at 0 if provider reports disjoint buckets oddly.
    let uncached = prompt
        .map(|p| (p - read).max(0))
        .unwrap_or(0);
    let denom = uncached + read + write;
    if denom <= 0 {
        return None;
    }
    Some((read as f64) / (denom as f64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_tick_carries_the_context_breakdown() {
        let mut rec = TraceRecorder::with_user("hi");
        rec.set_context_budget(ContextBudgetObservation {
            est: 600,
            usable: 1000,
            window: 8192,
            dropped: 0,
            context_pct: Some(60.0),
            system: 200,
            tools: 100,
            messages: 300,
        });
        let tick = rec.stats_tick_value(&db::SessionStats::empty());
        assert_eq!(tick["contextPct"], 60.0);
        assert_eq!(tick["contextEst"], 600);
        assert_eq!(tick["contextUsable"], 1000);
        assert_eq!(tick["contextWindow"], 8192);
        assert_eq!(tick["contextSystem"], 200);
        assert_eq!(tick["contextTools"], 100);
        assert_eq!(tick["contextMessages"], 300);
    }
}
