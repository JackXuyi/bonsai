//! Phase 3 Autonomy · A3 — Planner / Executor 解耦之 IntentGate
//! （docs/zh/plan-autonomy-phase3/v1 §6；收窄见 plan-context/v1）。
//!
//! 只裁决「要不要进计划外壳」，**不**执行工具、不改业务表。
//! 分类器扩展位默认关闭（D3）；规则腿从 `cloud_loop::plan_intent` 迁入此处。

use crate::mcp_admin::AgentKit;

/// 规划意图判定：纯规则、零模型、零成本。
///
/// **只在云端分支调用**——本地路径永不规划（本地零工具调用硬约束）。
/// 保守判定：宁可漏规划，不可误规划。
/// plan-context/v1：只保留强规划短语 + 成对顺序词；去掉「两动作 / 两领域」
/// （会把「查邮件并整理」送进只含 submit_plan 的独占轮）。
pub fn plan_intent(user_text: &str, kit: &AgentKit) -> bool {
    let _ = kit; // 保留签名；工具数不再参与判定
    use crate::intent_router::{normalise, Match};

    let t = normalise(user_text);
    const STRONG: &[&str] = &[
        "规划一下",
        "帮我规划",
        "列个步骤",
        "列出步骤",
        "列步骤",
        "分几步",
        "分步骤",
        "一步步",
        "一起做",
        "按顺序",
    ];
    if Match::Any(STRONG).hits(&t) {
        return true;
    }
    const SEQ: &[&str] = &["先", "再", "然后", "接着", "随后", "之后"];
    (Match::AtLeast {
        lexicon: SEQ,
        min: 2,
    })
    .hits(&t)
}

/// 可选分类器扩展位（D3：默认不上）。永远不执工具。
#[allow(dead_code)]
pub fn classifier_wants_plan(_user_text: &str, _enabled: bool) -> Option<bool> {
    None
}

/// IntentGate 总入口：规则 ∪ 可选分类器（分类器仅在显式启用时参与）。
pub fn wants_plan(user_text: &str, kit: &AgentKit, classifier_enabled: bool) -> bool {
    if plan_intent(user_text, kit) {
        return true;
    }
    classifier_wants_plan(user_text, classifier_enabled).unwrap_or(false)
}
