//! Cloud tool loop (plan-task-card / plan-planning / plan-cloud-forced-recall).
//!
//! Helpers live in `cloud_util` / `cloud_plan` / `cloud_forced` (AGENTS §12).

use std::sync::atomic::Ordering;

use crate::memory::db;
use crate::memory::MemoryStore;

use super::cloud_forced::inject_recall_legs;
use super::cloud_plan::{
    bridge_plan_step, parse_submitted_plan, plan_confirm_gate, plan_intent, promote_plan_to_do,
    submit_plan_spec,
};
use super::cloud_router;
use super::cloud_util;
use super::display_blocks::{self, DisplayBlock};
use super::llm_call::{invoke_tools, record_llm_tools_error, record_llm_tools_round};
use super::trace::TraceRecorder;
use super::types::{TaskCard, TaskStep, CHAT_TEMPERATURE};

/// 云端工具循环（v0.2 §4）：模型决定调什么，Rust 执行并回传，直到模型
/// 给出最终散文或触发护栏上限。
/// 返回 `(reply, tool_label, 任务卡, streamed=false, failure, delivery)`——
/// `failure` 在整轮请求最终仍失败时带出（含本地拼装路径），供轮层
/// 把 hint 交给 UI，而不是抹成「脑子转不动」。
/// `delivery`：副作用工具成功清单（S2 办完汇报）。
#[allow(clippy::too_many_lines)]
pub(crate) fn cloud_tool_loop(
    store: &MemoryStore,
    client: std::sync::Arc<dyn crate::llm::ChatClient>,
    kit: &mut crate::mcp_admin::AgentKit,
    system: &str,
    history: &[crate::persona::eval::Turn],
    user_text: &str,
    session_id: &str,
    rec: &mut TraceRecorder,
    mut on_task: Option<&mut dyn FnMut(serde_json::Value)>,
    mut on_stats: Option<&mut dyn FnMut(serde_json::Value)>,
    stats_baseline: &crate::memory::db::SessionStats,
) -> rusqlite::Result<(
    String,
    Option<String>,
    Option<TaskCard>,
    bool,
    Option<crate::failure::Failure>,
    Option<Vec<super::types::DeliveryItem>>,
    Vec<DisplayBlock>,
)> {
    let (skill_text, _skill_names) = cloud_util::skill_section(kit);
    let mut system = if skill_text.is_empty() {
        system.to_string()
    } else {
        format!("{system}\n\n{skill_text}")
    };
    if !kit.mcp_instructions.is_empty() {
        system.push_str("\n\n");
        system.push_str(&kit.mcp_instructions);
    }

    // 任务卡外壳（v12 §8）：**惰性开卡**——产生第 1 次工具调用才建行
    // （模型直答不产生任务卡噪音）；id 写回 kit 让审计行关联。
    let task = std::cell::RefCell::new(TaskCard {
        id: String::new(),
        status: "running".into(),
        steps: Vec::new(),
    });
    let task_open = std::cell::Cell::new(false);

    // 消息序列（Chat Completion 协议：工具轮必须是尾部连续结构，
    // tool 消息紧跟对应 assistant(tool_calls)，不得插在中段 system 里）。
    let mut msgs: Vec<crate::llm::ToolMsg> = Vec::with_capacity(history.len() * 2 + 2);
    msgs.push(crate::llm::ToolMsg::system(&system));
    for t in history {
        msgs.push(crate::llm::ToolMsg::user(&t.user));
        msgs.push(crate::llm::ToolMsg::assistant(&t.assistant));
    }
    msgs.push(crate::llm::ToolMsg::user(user_text));

    let mut label: Option<String> = None;
    let mut executed = 0usize;
    let mut requests = 0usize;
    let mut summaries: Vec<String> = Vec::new();
    let mut delivery: Vec<super::types::DeliveryItem> = Vec::new();
    // plan-chat-structured-display v2：只读工具成功结果的展示投影，按调用序最多 4 块。
    let mut blocks: Vec<DisplayBlock> = Vec::new();
    let mut forced_note_sent = false;
    let resume_active = super::cloud_resume::try_mount_session_resume(
        store,
        kit,
        session_id,
        &mut msgs,
        &task,
        &task_open,
        &mut executed,
        rec,
        &mut on_task,
    );
    // T4 取消状态：命令置 kit.canceled，或用户自然语言取消。收尾据此写
    // cancel_reason 与 task_finish(status="canceled")。
    let mut cancel_reason: Option<&'static str> = None;
    let mut reply;
    // 整轮最终仍失败时带出（含「本地拼装」路径）——轮层用 hint 说话。
    let mut last_failure: Option<crate::failure::Failure> = None;
    // 预算开关：默认关；与逃生顶同为 32，只影响强制收尾文案（产品上限 vs 安全上限）。
    // 读失败 → false（不收紧文案），不得静默当成「已开启限制」。
    let tool_cap_on = cloud_util::setting_flag_true(store, cloud_util::SETTING_TOOL_CAP);
    let request_cap_on = cloud_util::setting_flag_true(store, cloud_util::SETTING_REQUEST_CAP);
    let product_cap_on = tool_cap_on || request_cap_on;

    // ---- P1 域路由（plan-perception-forced-edge）：词表未命中时可选补挂 Force 域 ----
    // 必须在 trim / inject 之前：Router 可能改 kit.providers。
    cloud_router::maybe_run_router(
        store,
        client.as_ref(),
        kit,
        &mut msgs,
        user_text,
        rec,
        &mut requests,
    );

    // 目录：Builtin 常驻；MCP 吃 CAP_TOOL_CATALOG_MCP（plan-context/v1）。
    // Plan 确认后可能 promote→Do 并重建（M3），故 tools 可变。
    let (mut tools, dropped_tools) = cloud_util::trimmed_tool_specs(kit);
    if !dropped_tools.is_empty() {
        rec.simple(
            "tools_truncated",
            "工具目录已裁剪",
            "trimmed",
            Some(&format!(
                "kept={} dropped={} names={}",
                tools.len(),
                dropped_tools.len(),
                dropped_tools.join(",")
            )),
        );
        // 明确告诉模型：被裁的 MCP 本轮不可调用。
        if let Some(sys) = msgs.first_mut() {
            if sys.role == "system" {
                let note = format!(
                    "\n\n（本轮不可调用的 MCP 工具：{}）",
                    dropped_tools.join(", ")
                );
                if let Some(c) = sys.content.as_mut() {
                    c.push_str(&note);
                }
            }
        }
    }
    let guide = cloud_util::tool_guidance(&tools);
    if !guide.is_empty() {
        if let Some(sys) = msgs.first_mut() {
            if sys.role == "system" {
                if let Some(c) = sys.content.as_mut() {
                    c.push_str("\n\n");
                    c.push_str(&guide);
                }
            }
        }
    }
    kit.trace(format!(
        "cloud:tools:{}",
        tools
            .iter()
            .map(|t| t.name.as_str())
            .collect::<Vec<_>>()
            .join(",")
    ));

    // ---- 云端强制召回（plan-cloud-forced-recall v3）：词表命中 → 资料注入 ----
    inject_recall_legs(
        store,
        kit,
        &mut msgs,
        user_text,
        session_id,
        rec,
        &task,
        &task_open,
        &mut executed,
        &mut summaries,
        &mut label,
        &mut on_task,
    )?;

    super::skill_preload::preload_pinned(
        store,
        kit,
        &mut msgs,
        user_text,
        session_id,
        rec,
        &task,
        &task_open,
        &mut executed,
        &mut summaries,
        &mut label,
        &mut on_task,
    )?;

    // ---- L1 规划入口（plan-planning v0.2 §5.2）：云端专属 ----
    // plan_intent 只在云端循环内调用——本地路径永不走到这里（A9 零工具硬约束）。
    // 续跑挂载时跳过：已有 plan_json，勿再开计划轮。
    // 未命中 → 零额外请求；命中 → 一次「计划轮」（submit_plan 协议工具），
    // 计划成功后接回现有循环执行，失败/解析失败 → 降级为无计划循环（用户无感）。
    if !resume_active && plan_intent(user_text, kit) {
        let t_plan = std::time::Instant::now();
        let mut plan_msgs = msgs.clone();
        plan_msgs.push(crate::llm::ToolMsg::user(
            "（系统指令：这是一个多步骤目标。请只调用 submit_plan 提交执行计划，不要调用其它工具；计划提交后系统会开始执行。）",
        ));
        let plan_specs = vec![submit_plan_spec()];
        // 计划轮也计入 HTTP 预算（§7：计划不放大预算）；usage 走 LlmCall。
        let plan_out = invoke_tools(
            client.as_ref(),
            &plan_msgs,
            &plan_specs,
            CHAT_TEMPERATURE,
            crate::llm::CHAT_TIMEOUT_SECS,
            rec,
            &mut on_stats,
            Some(stats_baseline),
        );
        requests += 1;
        let plan_log = serde_json::to_string(&plan_msgs).unwrap_or_default();
        match plan_out {
            Ok(pr) => {
                let call = pr.tool_calls.iter().find(|c| c.name == "submit_plan");
                match call.and_then(|c| parse_submitted_plan(&c.arguments)) {
                    Some(plan) => {
                        // 确认门：Plan 模式强制 manual；Do 读 settings（默认 auto）；Ask 不进此支。
                        let confirm_mode = if kit.run_mode == crate::mount::RUN_PLAN {
                            "manual".into()
                        } else {
                            let conn = store.write_guard()?;
                            db::get_setting(&conn, "plan_confirm")
                                .ok()
                                .flatten()
                                .unwrap_or_else(|| "auto".into())
                        };
                        if plan_confirm_gate(&confirm_mode, kit, &plan) {
                            let was_plan = kit.run_mode == crate::mount::RUN_PLAN;
                            let conn = store.write_guard()?;
                            // 强制腿可能已开卡：复用同一 task，避免双开孤儿行。
                            let id_result = if task_open.get() {
                                Ok(task.borrow().id.clone())
                            } else {
                                db::task_start_in(&conn, user_text, Some(session_id))
                            };
                            match id_result {
                                Ok(id) => {
                                    if !task_open.get() {
                                        task.borrow_mut().id = id.clone();
                                        if let Ok(mut g) = kit.task_id.lock() {
                                            *g = Some(id.clone());
                                        }
                                        kit.canceled = crate::mcp_admin::register_cancel(&id);
                                        task_open.set(true);
                                    }
                                    let _ = db::plan_put(&conn, &id, &plan);
                                    let _ = db::task_set_confirm_mode(&conn, &id, &confirm_mode);
                                    drop(conn);
                                    // M3：Plan 确认后同轮升 Do，重建 tools[] 放出写工具。
                                    if was_plan {
                                        promote_plan_to_do(store, kit);
                                        let (next, _) = crate::context::trim_tool_catalog(
                                            cloud_util::tool_specs(kit),
                                            crate::context::CAP_TOOL_CATALOG_MCP,
                                        );
                                        tools = next;
                                    }
                                    if let Some(cb) = on_task.as_deref_mut() {
                                        cb(serde_json::json!({
                                            "event": "task_start", "id": id,
                                            "goal": plan.goal, "planned": true,
                                            "steps": plan.steps.len(),
                                        }));
                                    }
                                    if let Some(c) = call {
                                        msgs.push(crate::llm::ToolMsg::assistant_tool_calls(vec![
                                            crate::llm::ToolCallOut {
                                                id: c.id.clone(),
                                                name: c.name.clone(),
                                                arguments: c.arguments.to_string(),
                                            },
                                        ]));
                                        msgs.push(crate::llm::ToolMsg::tool_result(
                                            &c.id,
                                            "计划已记录，开始执行。",
                                        ));
                                    }
                                    rec.plan_round(
                                        &plan_log,
                                        &serde_json::to_string(&plan).unwrap_or_default(),
                                        "submitted",
                                        t_plan.elapsed(),
                                    );
                                }
                                Err(e) => {
                                    log::warn!("plan: task_start failed (degrade): {e}");
                                    rec.plan_round(&plan_log, "", "error", t_plan.elapsed());
                                }
                            }
                        } else {
                            rec.plan_round(&plan_log, "", "blocked", t_plan.elapsed());
                        }
                    }
                    None => rec.plan_round(&plan_log, "", "degraded", t_plan.elapsed()),
                }
            }
            Err(e) => {
                let f = crate::failure::Failure::from_llm(&e);
                rec.plan_round(
                    &plan_log,
                    &format!(
                        "kind={} attempts={} {}",
                        f.kind.as_str(),
                        f.attempts,
                        f.detail
                    ),
                    "error",
                    t_plan.elapsed(),
                );
            }
        }
        kit.trace("plan:round-done".into());
    }

    loop {
        // T4-L4 取消检查：每轮循环开始检查命令标志与用户自然语言取消。
        // 一旦命中 → 剩余计划步骤标 skipped、写 cancel_reason、强制收尾。
        let external_cancel = kit.canceled.load(Ordering::SeqCst);
        let verbal_cancel = cloud_util::cancel_intent(user_text);
        if (external_cancel || verbal_cancel) && cancel_reason.is_none() {
            cancel_reason = Some(if verbal_cancel { "user" } else { "external" });
            if task_open.get() {
                cloud_util::skip_remaining_steps(store, &task.borrow().id, cancel_reason.unwrap());
            }
            if let Some(cb) = on_task.as_deref_mut() {
                cb(serde_json::json!({ "event": "task_canceled", "reason": cancel_reason }));
            }
        }

        // 护栏触发 → 强制收尾：去掉 tools（协议默认 tool_choice=none），
        // 模型只能基于已有结果散文作答。逃生顶恒 32（与产品上限同值）。
        let budget_hit = cloud_util::cloud_budget_hit(executed, requests);
        let force_answer = budget_hit || cancel_reason.is_some();
        if budget_hit && cancel_reason.is_none() {
            // A7：预算/安全顶耗尽 → 剩余步骤 skipped + cancel_reason='budget'。
            cancel_reason = Some("budget");
            if task_open.get() {
                cloud_util::skip_remaining_steps(store, &task.borrow().id, "budget");
            }
        }
        if force_answer && !forced_note_sent {
            forced_note_sent = true;
            let note = match cancel_reason {
                Some("user") | Some("external") => {
                    "（系统注入的一次性指令：用户已取消。请基于上面已获得的工具结果，简短说明现状并收尾，不要再调用工具。）"
                }
                Some("budget") if product_cap_on => {
                    "（系统注入的一次性指令：工具调用已达上限。请基于上面已获得的工具结果，直接面向用户作答；不要再调用工具。）"
                }
                Some("budget") => {
                    "（系统注入的一次性指令：已达安全上限。请基于上面已获得的工具结果，直接面向用户作答；不要再调用工具。）"
                }
                _ => {
                    "（系统注入的一次性指令：请基于上面已获得的工具结果，直接面向用户作答；不要再调用工具。）"
                }
            };
            msgs.push(crate::llm::ToolMsg::user(note));
        }
        let t = std::time::Instant::now();
        let round_tools: &[crate::llm::ToolSpec] = if force_answer { &[] } else { &tools };
        let mut out = invoke_tools(
            client.as_ref(),
            &msgs,
            round_tools,
            CHAT_TEMPERATURE,
            crate::llm::CHAT_TIMEOUT_SECS,
            rec,
            &mut on_stats,
            Some(stats_baseline),
        );
        requests += 1;
        let title = format!("云端工具轮 #{requests}");
        // T3 §5.2 三段式恢复：失败不是整轮放弃——已跑过的工具成果不许丢。
        let mut recovered_by_closing = false;
        if let Err(first) = &out {
            let f = crate::failure::Failure::from_llm(first);
            record_llm_tools_error(rec, &title, &msgs, &f, requests as u32, t.elapsed());
            if f.retryable && requests < cloud_util::CLOUD_REQUEST_CAP {
                rec.simple("retry", "轮层重发", "pending", Some(f.kind.as_str()));
                out = invoke_tools(
                    client.as_ref(),
                    &msgs,
                    &tools,
                    CHAT_TEMPERATURE,
                    crate::llm::CHAT_TIMEOUT_SECS,
                    rec,
                    &mut on_stats,
                    Some(stats_baseline),
                );
                requests += 1;
                rec.simple(
                    "retry",
                    "轮层重发",
                    if out.is_ok() { "ok" } else { "error" },
                    None,
                );
            }
            if out.is_err() && executed > 0 {
                rec.simple(
                    "closing",
                    "收尾请求",
                    "pending",
                    Some(&format!("executed={executed}")),
                );
                msgs.push(crate::llm::ToolMsg::user(
                    "（系统注入的一次性指令：刚才的请求失败了。请只根据上面已经拿到的工具结果，用一两句话告诉用户做到了什么、还没做完什么；不要再调用工具。）",
                ));
                out = invoke_tools(
                    client.as_ref(),
                    &msgs,
                    &[],
                    CHAT_TEMPERATURE,
                    crate::llm::CHAT_TIMEOUT_SECS,
                    rec,
                    &mut on_stats,
                    Some(stats_baseline),
                );
                requests += 1;
                recovered_by_closing = true;
            }
            if out.is_err() {
                let _ = out.unwrap_err();
                let f3 = f.clone().with_attempts(requests as u32);
                rec.simple(
                    "fallback",
                    "本地拼装",
                    if summaries.is_empty() { "empty" } else { "ok" },
                    Some(&format!("kind={}", f3.kind.as_str())),
                );
                reply = if summaries.is_empty() {
                    String::new()
                } else {
                    format!(
                        "我做到了：{}。剩下的没做完（{}）",
                        summaries.join("；"),
                        f3.hint
                    )
                };
                last_failure = Some(f3);
                break;
            }
            if recovered_by_closing {
                let r = out.unwrap();
                rec.simple("closing", "收尾成功", "ok", None);
                if let Some(f) = cloud_util::empty_answer_failure(&r) {
                    last_failure = Some(f);
                }
                reply = r.content.unwrap_or_default();
                break;
            }
        }
        let reply_text = out.unwrap();
        record_llm_tools_round(rec, &title, &msgs, &reply_text, t.elapsed());

        if reply_text.tool_calls.is_empty() || force_answer {
            if let Some(f) = cloud_util::empty_answer_failure(&reply_text) {
                last_failure = Some(f);
            }
            reply = reply_text.content.unwrap_or_default();
            break;
        }

        msgs.push(crate::llm::ToolMsg::assistant_tool_calls(
            reply_text
                .tool_calls
                .iter()
                .map(|c| crate::llm::ToolCallOut {
                    id: c.id.clone(),
                    name: c.name.clone(),
                    arguments: c.arguments.to_string(),
                })
                .collect(),
        ));
        for call in &reply_text.tool_calls {
            if kit.canceled.load(Ordering::SeqCst) && cancel_reason.is_none() {
                cancel_reason = Some("external");
                if task_open.get() {
                    cloud_util::skip_remaining_steps(store, &task.borrow().id, "external");
                }
                break;
            }
            executed += 1;
            cloud_util::ensure_task_open(
                store,
                kit,
                user_text,
                session_id,
                &task,
                &task_open,
                &mut on_task,
            )?;
            let args_text = call.arguments.to_string();
            let access = cloud_util::tool_access(kit, &call.name);
            let mut attempts = 0usize;
            let mut first_audit_before = None;
            let (step_outcome, final_summary) = loop {
                attempts += 1;
                let t_tool = std::time::Instant::now();
                if attempts == 1 && task_open.get() {
                    let tid = task.borrow().id.clone();
                    first_audit_before = store
                        .write_guard()
                        .ok()
                        .and_then(|c| cloud_util::audit_max_id(&c, &tid));
                }
                match crate::mcp_admin::execute_audited(
                    store,
                    kit,
                    &call.name,
                    call.arguments.clone(),
                ) {
                    Ok(out) => {
                        display_blocks::absorb(&mut blocks, &call.name, &out.display);
                        // 图片引用写入 trace summary 尾标，供气泡展开预览（不进模型）。
                        let trace_summary = if out.images.is_empty() {
                            out.full.clone()
                        } else {
                            format!(
                                "{}\n[[mcp_images:{}]]",
                                out.full,
                                serde_json::to_string(&out.images).unwrap_or_else(|_| "[]".into())
                            )
                        };
                        rec.tool_call(
                            &call.name,
                            &args_text,
                            &trace_summary,
                            "ok",
                            None,
                            t_tool.elapsed(),
                        );
                        let summary = out.summary;
                        summaries.push(format!("{}：{}", call.name, summary));
                        super::delivery::maybe_push(&mut delivery, &call.name, &summary);
                        if attempts > 1 {
                            rec.simple("retry", "工具重试成功", "ok", Some(&call.name));
                        }
                        break ("ok", summary);
                    }
                    Err(e) => {
                        let outcome = if e == "denied" { "denied" } else { "error" };
                        rec.tool_call(
                            &call.name,
                            &args_text,
                            "",
                            outcome,
                            Some(&e),
                            t_tool.elapsed(),
                        );
                        let f =
                            crate::failure::Failure::from_tool(&e).with_attempts(attempts as u32);
                        if cloud_util::should_retry(&f, access, &call.name) && attempts < 2 {
                            rec.simple("retry", "工具重试", "pending", Some(&e));
                            std::thread::sleep(cloud_util::RETRY_BACKOFF);
                            continue;
                        }
                        break (outcome, cloud_util::tool_failure_reply(access, &e));
                    }
                }
            };
            if task_open.get() {
                let tid = task.borrow().id.clone();
                if let Some((idx, plan_status, tcid)) = bridge_plan_step(
                    store,
                    &tid,
                    executed,
                    &call.name,
                    step_outcome,
                    first_audit_before,
                    attempts,
                ) {
                    let trace_outcome = match plan_status.as_str() {
                        "done" => "ok",
                        "skipped" => "denied",
                        _ => "error",
                    };
                    rec.step_state(idx, &plan_status, attempts, tcid, trace_outcome);
                }
            }
            label = cloud_util::tool_label(kit, &call.name).or_else(|| label.clone());
            {
                let mut t = task.borrow_mut();
                let seq = t.steps.len();
                let st = if step_outcome == "ok" {
                    "ok"
                } else if step_outcome == "denied" {
                    "denied"
                } else {
                    "error"
                };
                t.steps.push(TaskStep {
                    seq,
                    tool: call.name.clone(),
                    status: st.into(),
                });
            }
            let fed = crate::context::compact_tool_result(&final_summary);
            msgs.push(crate::llm::ToolMsg::tool_result(
                &call.id,
                fed.as_deref().unwrap_or(&final_summary),
            ));
            if let (Some(cb), true) = (on_task.as_deref_mut(), task_open.get()) {
                let t = task.borrow();
                let last = t.steps.last().unwrap();
                cb(serde_json::json!({
                    "event": "task_step",
                    "id": t.id,
                    "seq": last.seq,
                    "tool": last.tool,
                    "status": last.status,
                }));
            }
        }
    }

    // skill 正文不再因为「目录里有它」就标成已使用。
    if reply.trim().is_empty() && !summaries.is_empty() {
        reply = format!(
            "（查到的先放这儿：{}——盆栽这会儿没组织好语言。）",
            summaries.join("；")
        );
    }
    let status = if cancel_reason.is_some() {
        "canceled"
    } else if reply.trim().is_empty() {
        "failed"
    } else {
        "done"
    };
    let mut card = None;
    if task_open.get() {
        let t = task.borrow();
        let task_id = t.id.clone();
        let conn = store.write_guard()?;
        let _ = db::task_finish(&conn, &task_id, status, executed as i64, Some(&reply));
        // 日记忆先在锁内抄投影，放下写锁后再写文件。
        let mem_app = kit
            .app_workspace
            .as_ref()
            .and_then(|ws| ws.parent().map(|p| p.to_path_buf()));
        let day_block = if mem_app.is_some() {
            crate::task_memory::prepare_day_block(&conn, &task_id, status, &reply).ok()
        } else {
            None
        };
        if status == "done" {
            let _ = crate::skill_auto::enqueue_candidate(&conn, &task_id);
        }
        if let Some(reason) = cancel_reason {
            let _ = db::task_set_cancel_reason(&conn, &task_id, reason);
        }
        drop(conn);
        if let (Some(app), Some(block)) = (mem_app, day_block) {
            crate::task_memory::write_day_block(&app, &block);
        }
        if let Ok(mut g) = kit.task_id.lock() {
            *g = None;
        }
        card = Some(TaskCard {
            id: task_id.clone(),
            status: status.to_string(),
            steps: t.steps.clone(),
        });
        drop(t);
        crate::mcp_admin::unregister_cancel(&task_id);
        if let Some(cb) = on_task.as_deref_mut() {
            cb(serde_json::json!({ "event": "task_done", "id": task_id, "status": status }));
        }
    }
    let delivery = if delivery.is_empty() {
        None
    } else {
        Some(delivery)
    };
    // 与 trace 收尾同一轮写锁：persist 时把 blocks 写进 turn_trace.blocks_json。
    rec.set_display_blocks(blocks.clone());
    Ok((reply, label, card, false, last_failure, delivery, blocks))
}
