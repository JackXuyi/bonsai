//! Cloud planning round helpers (submit_plan / bridge).
//! Split from cloud_loop.rs for AGENTS §12.

use crate::memory::db;
use crate::memory::MemoryStore;

use super::cloud_util::audit_max_id;

pub(crate) fn plan_intent(user_text: &str, kit: &crate::mcp_admin::AgentKit) -> bool {
    crate::intent_gate::wants_plan(user_text, kit, false)
}

/// 计划步数安全软顶（plan-chat-agent-inline：取代原 MAX_PLAN_STEPS=6）。
pub(crate) const SOFT_PLAN_STEPS_CAP: usize = 32;

pub(crate) fn submit_plan_spec() -> crate::llm::ToolSpec {
    crate::llm::ToolSpec {
        name: "submit_plan".into(),
        description: "提交本轮多步执行计划。仅在规划轮调用一次；steps 不超过 32 步。".into(),
        parameters: Some(serde_json::json!({
            "type": "object",
            "properties": {
                "goal": { "type": "string", "description": "一句话目标" },
                "steps": {
                    "type": "array",
                    "description": "扁平步骤列表，最多 32 步",
                    "items": {
                        "type": "object",
                        "properties": {
                            "intent": { "type": "string", "description": "这一步要做什么" },
                            "tool_hint": { "type": "string", "description": "预期工具名，仅作提示" }
                        },
                        "required": ["intent"]
                    }
                }
            },
            "required": ["goal", "steps"]
        })),
        retain: true,
    }
}

/// 把模型提交的 `submit_plan` 参数解析为 PlanJson。
/// 校验：goal 非空、steps 1..=32、每步 intent 非空；tool_hint 缺省填 "*"
/// （表示「计划外/未指定」）。任一不满足 → None（降级为无计划循环）。
pub(crate) fn parse_submitted_plan(args: &serde_json::Value) -> Option<db::PlanJson> {
    let goal = args.get("goal")?.as_str()?.trim().to_string();
    if goal.is_empty() {
        return None;
    }
    let raw_steps = args.get("steps")?.as_array()?;
    if raw_steps.is_empty() || raw_steps.len() > SOFT_PLAN_STEPS_CAP {
        return None;
    }
    let mut steps = Vec::with_capacity(raw_steps.len());
    for (seq, s) in raw_steps.iter().enumerate() {
        let intent = s.get("intent")?.as_str()?.trim().to_string();
        if intent.is_empty() {
            return None;
        }
        let tool_hint = s
            .get("tool_hint")
            .and_then(|v| v.as_str())
            .unwrap_or("*")
            .to_string();
        steps.push(db::PlanStep {
            seq: seq as i32,
            intent,
            tool_hint,
            status: "pending".into(),
            attempts: 0,
            tool_call_id: None,
            idempotency_key: None,
            effect_class: None,
        });
    }
    Some(db::PlanJson {
        version: 1,
        goal,
        steps,
        replans: 0,
    })
}

/// D1 确认门（plan-planning §5.2）：本版恒放行。
///
/// - `auto`（默认）：计划提交后直接执行，零等待；
/// - `manual`（扩展位）：本版**同样放行**，只把模式写进 tasks 留痕，**不弹卡、
///   不阻塞**——避免「设了 manual 却卡住用户」（A12）。后续启用时在此接
///   `AskFirstGate` + 复用 `ApprovalBroker` 的 `tool:approval_required` 事件通道，
///   不触碰执行循环、不再动 schema。
pub(crate) fn plan_confirm_gate(mode: &str) -> bool {
    let _ = mode; // 本版两档都放行；manual 的留痕在调用点完成
    true
}

/// L2 状态桥（plan-planning §5.3）：把一次真实工具执行的结果回写 `plan_json`。
///
/// - `executed`：本轮第几次工具执行（1-based），按序号对齐计划步骤；
/// - `outcome`：与 `TaskStep.status` 同域（`ok` / `denied` / `error`），映射为
///   plan 语义 `done` / `skipped` / `failed`；
/// - `audit_before`：执行前该 task 的审计行最大 id，用于确认本次审计行真实落库。
///
/// 无计划（单步任务）时零开销直接返回。按**执行序号**对齐（第 N 次执行 →
/// 第 N 步），`tool_hint` 只是给模型/UI 的意图提示、不强制匹配——小模型换工具
/// 是常态，强绑定会让计划步骤永远卡 pending。真实工具名通过 `tool_call_id`
/// 关联审计行可查，不在这里双写。只有执行序号超出计划步数才算计划外，追加
/// 一条 `tool_hint="*"` 的步骤，保证计划行数与真实审计一致——**不凭空造步骤**。
/// 返回写入的 `(步骤序号, 状态, 真实审计行 id)`，供 T5 trace 记 step_state；
/// 无计划 / 读失败返回 None（单步任务零开销，不记状态步骤）。
pub(crate) fn bridge_plan_step(
    store: &MemoryStore,
    task_id: &str,
    executed: usize,
    call_name: &str,
    outcome: &str,
    audit_before: Option<i64>,
    attempts: usize,
) -> Option<(usize, String, Option<i64>)> {
    let conn = store.write_guard().ok()?;
    let mut plan = db::plan_get(&conn, task_id).ok()??;
    let status = match outcome {
        "ok" => "done",
        "denied" => "skipped",
        _ => "failed",
    };
    let after = audit_max_id(&conn, task_id);
    let tool_call_id = match (audit_before, after) {
        (_, Some(a)) if audit_before.map_or(true, |b| a > b) => Some(a),
        _ => None,
    };
    let idx = executed.saturating_sub(1);
    if idx < plan.steps.len() {
        let step = &mut plan.steps[idx];
        step.status = status.to_string();
        step.attempts = attempts as i32;
        step.tool_call_id = tool_call_id;
        // Phase 3 A2：成功审计时补幂等键（canonical = tool_hint + seq）。
        if let Some(tcid) = tool_call_id {
            if step.idempotency_key.is_none() {
                let key = crate::task_recovery::make_idempotency_key(
                    task_id,
                    step.seq,
                    call_name,
                    &step.tool_hint,
                );
                step.idempotency_key = Some(key.clone());
                let _ = db::set_tool_call_idempotency_key(&conn, tcid, &key);
            }
            if step.effect_class.is_none() {
                // 未知工具保守 unknown；有 hint 时由后续 kit 回填，这里先占位。
                step.effect_class = Some("unknown".into());
            }
        }
    } else {
        let seq = plan.steps.len() as i32;
        plan.steps.push(db::PlanStep {
            seq,
            intent: format!("计划外调用：{call_name}"),
            tool_hint: "*".into(),
            status: status.to_string(),
            attempts: attempts as i32,
            tool_call_id,
            idempotency_key: None,
            effect_class: None,
        });
    }
    db::plan_put(&conn, task_id, &plan).ok()?;
    Some((idx, status.to_string(), tool_call_id))
}
