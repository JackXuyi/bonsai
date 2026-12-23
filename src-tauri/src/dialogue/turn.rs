//! Chat turn entry points and pipeline orchestrator (`chat_turn_inner`).

use crate::generation;
use crate::memory::db;
use crate::memory::MemoryStore;
use crate::persona::{eval::DialogueBackend, Persona};

use super::cloud_loop::cloud_tool_loop;
use super::local_honesty::{local_honesty_turn, local_needs_cloud_tools};
use super::local_legs::{local_perception_answer, local_recall_answer};
use super::persist::persist_model_turn;
use super::prompt::{env_prefix, system_prompt, turn_budget};
use super::summary_turn::summary_turn;
use super::trace::TraceRecorder;
use super::types::{resolve_model_reply, DialogueOutcome, CHAT_TEMPERATURE};

/// One user-initiated chat turn: render → backend → filter → record.
/// Always produces a reply (fallback line when the model is down).
///
/// Takes `&MemoryStore` and locks it per DB phase (lock-narrowing, 2026-11-20):
/// the model rounds below run with ZERO locks held, so a 45s cloud inference
/// never blocks the proactive thread, tray updates or consolidate jobs.
pub fn chat_turn(
    store: &MemoryStore,
    backend: &mut dyn DialogueBackend,
    card: &Persona,
    session_id: &str,
    user_text: &str,
    hour: u32,
    raining: bool,
    access: crate::calendar::CalendarAccess,
) -> rusqlite::Result<DialogueOutcome> {
    chat_turn_inner(
        store, backend, card, session_id, user_text, hour, raining, access, None, None, None, None,
    )
}

/// Same turn, with the agent pipeline (spec-s3): three-stage progressive
/// tool/skill selection runs only when the kit carries capabilities.
pub fn chat_turn_with_kit(
    store: &MemoryStore,
    backend: &mut dyn DialogueBackend,
    card: &Persona,
    session_id: &str,
    user_text: &str,
    hour: u32,
    raining: bool,
    access: crate::calendar::CalendarAccess,
    kit: &mut crate::mcp_admin::AgentKit,
) -> rusqlite::Result<DialogueOutcome> {
    chat_turn_inner(
        store,
        backend,
        card,
        session_id,
        user_text,
        hour,
        raining,
        access,
        Some(kit),
        None,
        None,
        None,
    )
}

/// Same turn with incremental delivery: every model chunk goes to `on_delta`
/// while it is still being generated (the frontend renders it live).
pub fn chat_turn_streaming(
    store: &MemoryStore,
    backend: &mut dyn DialogueBackend,
    card: &Persona,
    session_id: &str,
    user_text: &str,
    hour: u32,
    raining: bool,
    access: crate::calendar::CalendarAccess,
    on_delta: &mut dyn FnMut(&str),
) -> rusqlite::Result<DialogueOutcome> {
    chat_turn_inner(
        store,
        backend,
        card,
        session_id,
        user_text,
        hour,
        raining,
        access,
        None,
        Some(on_delta),
        None,
        None,
    )
}

/// Streaming + agent pipeline: deltas fire on the final round only
/// (spec-s3 deviation note — the selection rounds may be JSON).
pub fn chat_turn_streaming_with_kit(
    store: &MemoryStore,
    backend: &mut dyn DialogueBackend,
    card: &Persona,
    session_id: &str,
    user_text: &str,
    hour: u32,
    raining: bool,
    access: crate::calendar::CalendarAccess,
    kit: &mut crate::mcp_admin::AgentKit,
    on_delta: &mut dyn FnMut(&str),
    on_task: &mut dyn FnMut(serde_json::Value),
    on_stats: &mut dyn FnMut(serde_json::Value),
) -> rusqlite::Result<DialogueOutcome> {
    chat_turn_inner(
        store,
        backend,
        card,
        session_id,
        user_text,
        hour,
        raining,
        access,
        Some(kit),
        Some(on_delta),
        Some(on_task),
        Some(on_stats),
    )
}

/// 直答的唯一调用点（plan-retry §5.1 / plan-llm-call-trace）：薄包装
/// [`super::llm_call::plain`]，标题固定「直接对话」。
pub(crate) fn call_backend_with_trace(
    backend: &mut dyn DialogueBackend,
    system: &str,
    history: &[crate::persona::eval::Turn],
    user_text: &str,
    temperature: f64,
    on_delta: Option<&mut dyn FnMut(&str)>,
    rec: &mut TraceRecorder,
) -> (String, Option<crate::failure::Failure>) {
    let mut on_delta = on_delta;
    super::llm_call::plain(
        backend,
        "直接对话",
        system,
        history,
        user_text,
        temperature,
        &mut on_delta,
        rec,
    )
}

pub(crate) fn chat_turn_inner(
    store: &MemoryStore,
    backend: &mut dyn DialogueBackend,
    card: &Persona,
    session_id: &str,
    user_text: &str,
    hour: u32,
    raining: bool,
    access: crate::calendar::CalendarAccess,
    mut kit: Option<&mut crate::mcp_admin::AgentKit>,
    mut on_delta: Option<&mut dyn FnMut(&str)>,
    mut on_task: Option<&mut dyn FnMut(serde_json::Value)>,
    mut on_stats: Option<&mut dyn FnMut(serde_json::Value)>,
) -> rusqlite::Result<DialogueOutcome> {
    // Trace collector (spec-s8): lives for the whole turn; every path below
    // records its steps and persists the draft together with the dialogue
    // events (same lock scope, one transaction). 当前输入进每个 step
    // （2026-11-21：user message 不在 system prompt 里，trace 必须自带）。
    let mut rec = TraceRecorder::with_user(user_text);
    let stats_baseline = store
        .with_read(|conn| db::session_stats_get(conn, session_id))
        .unwrap_or_else(|_| db::SessionStats::empty());

    // 链路第 0 步（用户裁决 2026-11-22）：追踪必须从输入的对话开始。全文
    // 进 output（trace 是本地调试面），展开即见；每步的 user_text 字段
    // 照旧冗余携带。
    rec.simple("user_input", "用户输入", "", Some(user_text));

    // Crisis intercept (plan-onboarding.md §3.3): rule-level, BEFORE any
    // model call — a dead model must not change this behavior. Both sides
    // are still recorded (compliance audit), no streaming deltas are sent.
    let crisis = crate::onboarding::crisis_hit(user_text);
    rec.simple(
        "crisis_check",
        "危机拦截检查",
        if crisis { "hit" } else { "miss" },
        if crisis { Some(user_text) } else { None },
    );
    if crisis {
        let reply = crate::onboarding::CRISIS_REPLY.to_string();
        let conn = store.write_guard()?;
        let user_id =
            db::add_event_meta(&conn, "dialogue", user_text, Some("user"), Some(session_id))?;
        let asst_id = db::add_event_meta(
            &conn,
            "dialogue",
            &reply,
            Some("assistant"),
            Some(session_id),
        )?;
        let turn_id = rec.persist(
            &conn,
            session_id,
            Some(user_id),
            Some(asst_id),
            "crisis",
            false,
            None,
            None,
            Some(user_text),
            Some(&reply),
        )?;
        return Ok(DialogueOutcome {
            reply,
            filter: generation::FilterReport::default(),
            model_used: false,
            crisis: true,
            tool: None,
            task: None,
            turn_id: Some(turn_id),
            failure: None,
            cta: None,
            delivery: None,
            blocks: None,
        });
    }

    // 日历 / 邮件：已退役对话前置规则腿（2026-11-25）。
    // 仅云端 + 对应开关开时由 build_agent_kit 挂 CalendarToolsProvider /
    // MailToolsProvider，走 cloud_tool_loop → execute_audited（含 tool_call 迹）。
    // 本地模式不挂、不代答。2B 会编造日程/邮件，故本地在进模型前诚实拦截
    // （L3 B2）：只提示开云端，不查日历、不读邮件。`access` 在 kit 构建时快照。
    let _access = access;
    if backend.tool_client().is_none() && local_needs_cloud_tools(user_text) {
        let mut reborrow = on_delta.as_deref_mut();
        return local_honesty_turn(
            store,
            &mut rec,
            session_id,
            user_text,
            card,
            reborrow.as_mut().map(|f| &mut **f as &mut dyn FnMut(&str)),
        );
    }

    // ---- phase: context read (one short lock) → then inference runs FREE
    // 装配统一走 `context::build`（plan-context §6.3，T2）：预算充足时与旧
    // 行为逐条等价（system = env + body，历史原样），装不下时从最旧开始丢，
    // 最近 2 轮必留。这里仍是**唯一**装配点——云端循环 / 本地腿 /
    // 直答 / 总结全部消费这一份 system + history。
    let will_use_tools = kit
        .as_deref()
        .map(|k| k.has_capabilities())
        .unwrap_or(false);
    let (system, history) = {
        let conn = store.write_guard()?;
        let env = env_prefix(&conn);
        let body = system_prompt(&conn, card, hour, raining)?;
        let keep = crate::context::KEEP_RAW_TURNS;
        let turns = db::dialogue_turns_meta(&conn, session_id, keep)?;
        let model = crate::context::load_model_history(&conn, session_id)?;
        let (budget, cloud) = turn_budget(&conn);
        // 云端工具循环会往消息序列里插 `tool` 消息 → 必须预留；本地零工具
        // 调用，预留只会白占 2B 的 8192 窗口。
        let reserve = cloud && will_use_tools;
        let (digest, upto) = db::session_digest(&conn, session_id).unwrap_or((None, None));
        let digest_upto = upto.unwrap_or(0);
        // I1/I2：隐式轻量检索（装配期；本地零工具）。空 = 零注入。
        let retrieved = crate::memory::implicit::retrieve_block(&conn, user_text);
        // P2：云端才回放上一轮工具；本地零 tools[]，不注这段。
        let prior_tools: Vec<crate::context::PriorToolCall> = if cloud {
            db::last_turn_tool_calls(&conn, session_id, crate::context::PRIOR_TOOLS_MAX)
                .unwrap_or_default()
                .into_iter()
                .map(|(name, summary)| crate::context::PriorToolCall { name, summary })
                .collect()
        } else {
            Vec::new()
        };

        // 装一遍先看会丢几轮（纯计算，微秒级）。
        let mut built = crate::context::build(
            crate::context::BuildInput {
                env: &env,
                body: &body,
                digest: digest.as_deref(),
                retrieved: retrieved.as_deref(),
                prior_tools: &prior_tools,
                history: model.turns.clone(),
                user_text,
                reserve_tool_room: reserve,
            },
            budget,
        );

        // C1（plan-memory-layers D4）：预算丢轮 ∨ 滑出保留窗的旧轮 → digest。
        // 轮数腿必须查 (digest_upto, pivot]，不得复用 LIMIT=X 的 meta。
        let mut c1_owned: Vec<db::TurnMeta> =
            db::dialogue_turns_pending_compress(&conn, session_id, digest_upto, keep)
                .unwrap_or_default();
        if built.dropped > 0 {
            for t in turns.iter().take(built.dropped) {
                if t.upto_id > digest_upto && !c1_owned.iter().any(|x| x.upto_id == t.upto_id) {
                    c1_owned.push(t.clone());
                }
            }
            c1_owned.sort_by_key(|t| t.upto_id);
        }
        if !c1_owned.is_empty() {
            let fresh: Vec<crate::context::DigestTurn> = c1_owned
                .iter()
                .map(|t| crate::context::DigestTurn {
                    day: &t.day,
                    user: &t.user,
                    assistant: &t.assistant,
                    upto_id: t.upto_id,
                })
                .collect();
            let merged = crate::context::digest_merge(digest.as_deref(), &fresh);
            let new_upto = fresh.iter().map(|t| t.upto_id).max().unwrap_or(0);
            // 写库失败不挡这一轮；proactive 无 sessions 行时静默 0。
            let _ = db::session_set_digest(&conn, session_id, &merged, new_upto);
            built = crate::context::build(
                crate::context::BuildInput {
                    env: &env,
                    body: &body,
                    digest: Some(&merged),
                    retrieved: retrieved.as_deref(),
                    prior_tools: &prior_tools,
                    history: model.turns.clone(),
                    user_text,
                    reserve_tool_room: reserve,
                },
                budget,
            );
        }

        // tools[] 也占上下文窗口：云端工具循环才发送，按同一裁剪入口估算。
        let tool_tokens = if cloud && will_use_tools {
            kit.as_deref()
                .map(|k| {
                    let (tools, _) = super::cloud_util::trimmed_tool_specs(k);
                    serde_json::to_string(&tools)
                        .map(|json| crate::context::estimate(&json))
                        .unwrap_or(0)
                })
                .unwrap_or(0)
        } else {
            0
        };
        let context_est = built.est_tokens + tool_tokens;
        // 观测（A10 的数据来源）：估算值 / 丢弃轮数 / 两个预算数字 /
        // 「系统提示词 / 工具定义 / 对话消息」拆段（底部统计弹层消费）。
        let budget_out = format!(
            "est={} usable={} window={} dropped={} digest={} system={} tools={} messages={}",
            context_est,
            budget.usable,
            budget.window,
            built.dropped,
            built.system.contains(crate::context::DIGEST_HEADER),
            built.system_tokens,
            tool_tokens,
            built.message_tokens
        );
        rec.simple(
            "context_budget",
            "上下文预算",
            if built.dropped > 0 { "trimmed" } else { "ok" },
            Some(&budget_out),
        );
        let pct = if budget.usable > 0 {
            Some(
                ((context_est as f64) / (budget.usable as f64) * 100.0).clamp(0.0, 100.0),
            )
        } else {
            None
        };
        rec.set_context_budget(super::trace::ContextBudgetObservation {
            est: context_est as i64,
            usable: budget.usable as i64,
            window: budget.window as i64,
            dropped: built.dropped as i64,
            context_pct: pct,
            system: built.system_tokens as i64,
            tools: tool_tokens as i64,
            messages: built.message_tokens as i64,
        });
        if built.dropped > 0 {
            if let Some(seq) = model.end_seqs.get(built.dropped - 1).copied() {
                let summary: String = model
                    .turns
                    .iter()
                    .take(built.dropped)
                    .map(|t| {
                        let u: String = t.user.chars().take(40).collect();
                        let a: String = t.assistant.chars().take(40).collect();
                        format!("{u} / {a}")
                    })
                    .collect::<Vec<_>>()
                    .join("；");
                let _ = db::compact(&conn, session_id, seq, &summary);
            }
        }
        if let Some(cb) = on_stats.as_mut() {
            cb(rec.stats_tick_value(&stats_baseline));
        }
        (built.system, built.turns)
    };

    // 总结意图（plan-summary-skill）：规则命中就接管这一轮——素材由 Rust
    // 聚合，模型只负责成文；模型挂了还有确定性回落，所以本地/云端同一条
    // 路，不需要工具调用能力。放在日历路由之后：tools.rs 的排除词已经把
    // 「总结」类句子让出来了。
    if let Some(kind) = crate::summary::intent(user_text) {
        let packs: &[crate::skill::SkillPack] = kit
            .as_deref()
            .map(|k| k.engine_skills.as_slice())
            .unwrap_or(&[]);
        return summary_turn(
            store, backend, session_id, user_text, kind, packs, &system, &mut rec, on_delta,
        );
    }

    // 工具调用（plan-task-card v0.2 §2 分流）：kit 有能力时分两条路——
    // 云端传输 → 原生 function calling 循环；本地传输 → 零模型工具调用
    // （recall 代码路由 + 直答）。Anything it returns is final for the
    // turn — record both sides, filter, out.
    if let Some(kit) = kit.take().filter(|k| k.has_capabilities()) {
        let mut reborrow = on_delta.as_mut().map(|f| &mut **f as &mut dyn FnMut(&str));
        let reborrow = &mut reborrow;
        let (raw, tool_label, task_card, streamed, loop_fail, delivery, blocks) =
            match backend.tool_client() {
            Some(client) => {
                kit.trace("mode:cloud".into());
                cloud_tool_loop(
                    store,
                    client,
                    kit,
                    &system,
                    &history,
                    user_text,
                    session_id,
                    &mut rec,
                    on_task.take(),
                    on_stats.as_mut().map(|f| &mut **f as &mut dyn FnMut(serde_json::Value)),
                    &stats_baseline,
                )?
            }
            None => {
                kit.trace("mode:local".into());
                // 本地模式（2026-11-22 裁决）：模型不选工具。代码层强制路由
                // 两枚内置工具（None = 回落直答）：recall 信号 → memory_search；
                // perceive 信号 → perception_search（plan-perception-tool §5.2）。
                match local_recall_answer(
                    store,
                    backend,
                    kit,
                    &system,
                    &history,
                    user_text,
                    &mut rec,
                    reborrow.as_mut().map(|f| &mut **f as &mut dyn FnMut(&str)),
                )? {
                    Some(triple) => (triple.0, triple.1, None, triple.2, None, None, Vec::new()),
                    None => {
                        match local_perception_answer(
                            store,
                            backend,
                            kit,
                            &system,
                            &history,
                            user_text,
                            &mut rec,
                            reborrow.as_mut().map(|f| &mut **f as &mut dyn FnMut(&str)),
                        )? {
                            Some(triple) => {
                                (triple.0, triple.1, None, triple.2, None, None, Vec::new())
                            }
                            None => {
                                // 直答：Failure 进 trace 并交回轮层（T2/T7）。
                                let mut reborrow = on_delta.as_deref_mut();
                                let (raw, f) = call_backend_with_trace(
                                    backend,
                                    &system,
                                    &history,
                                    user_text,
                                    CHAT_TEMPERATURE,
                                    reborrow.as_mut().map(|f| &mut **f as &mut dyn FnMut(&str)),
                                    &mut rec,
                                );
                                (raw, None, None, true, f, None, Vec::new())
                            }
                        }
                    }
                }
            }
        };
        let (reply, model_used, failure) = resolve_model_reply(raw, loop_fail);
        // Rounds 1/2 and template replies were not streamed — emit once.
        // 失败 hint / 本地拼装也要推一次，否则气泡只剩空壳。
        if !streamed {
            if let Some(cb) = on_delta.as_mut() {
                if !reply.trim().is_empty() {
                    cb(&reply);
                }
            }
        }
        let filter = generation::filter(&reply);
        // disagreement 证据已并入 persist_model_turn（plan-store-lock T2/C2）。
        let turn_id = persist_model_turn(
            store,
            &mut rec,
            session_id,
            user_text,
            &reply,
            model_used,
            tool_label.clone(),
            Some(&filter),
            card.disagreement_policy.per_turns,
        )?;
        return Ok(DialogueOutcome {
            reply,
            filter,
            model_used,
            crisis: false,
            tool: tool_label,
            task: task_card,
            turn_id: Some(turn_id),
            failure,
            cta: None,
            delivery: delivery.filter(|d| !d.is_empty()),
            blocks: (!blocks.is_empty()).then_some(blocks),
        });
    }

    let mut reborrow = on_delta.as_deref_mut();
    let (raw, f) = call_backend_with_trace(
        backend,
        &system,
        &history,
        user_text,
        CHAT_TEMPERATURE,
        reborrow.as_mut().map(|f| &mut **f as &mut dyn FnMut(&str)),
        &mut rec,
    );
    let (reply, model_used, failure) = resolve_model_reply(raw, f);
    let filter = generation::filter(&reply);
    let turn_id = persist_model_turn(
        store,
        &mut rec,
        session_id,
        user_text,
        &reply,
        model_used,
        None,
        Some(&filter),
        card.disagreement_policy.per_turns,
    )?;
    Ok(DialogueOutcome {
        reply,
        filter,
        model_used,
        crisis: false,
        tool: None,
        task: None,
        turn_id: Some(turn_id),
        failure,
        cta: None,
        delivery: None,
        blocks: None,
    })
}
