//! 本地模式零工具诚实闸（L3 B2）。
//!
//! 日历 / 邮件规则腿已退役，本地也不挂这些工具。2B 模型仍会编造日程或
//! 邮件内容，所以本地路径在进模型前拦截明确的日程/邮件问句，只提示开
//! 云端，不查日历、不读邮件、不代答内容。

use crate::generation;
use crate::memory::MemoryStore;
use crate::persona::Persona;

use super::persist::persist_model_turn;
use super::trace::TraceRecorder;
use super::types::DialogueOutcome;

/// 稳定文案：测试与 L3 B2 都按这句断言「提示需开云端」。
pub(crate) const LOCAL_CLOUD_TOOLS_HINT: &str =
    "本地模式不能查日程或邮件，也不能代发信，我也不会假装已经做过。要办这些，请先开启云端模式，并打开对应的工具开关。";

/// 前端 CTA：`DialogueOutcome.cta` 取值。
pub(crate) const CTA_SWITCH_CLOUD_DO: &str = "switch_cloud_do";

/// 创建/预约类措辞（不只是查日程）。
const CREATE_HINTS: &[&str] = &[
    "帮我约",
    "约个",
    "约一",
    "创建日程",
    "加个日程",
    "安排个会",
    "建个会",
    "订个会",
    "帮我订",
];

/// 本地路径上，这句是否在要日历或邮件结果。
///
/// 总结意图仍走总结引擎。记忆 / 感知强制召回腿保持原样，除非问句本身
/// 已是日程或邮件查询。
pub(crate) fn local_needs_cloud_tools(user_text: &str) -> bool {
    if crate::summary::intent(user_text).is_some() {
        return false;
    }
    let calendar = crate::tools::route(user_text) != crate::tools::ToolIntent::None;
    let create = looks_like_calendar_create(user_text);
    let mail = crate::mail::might_ask_mail(user_text);
    calendar || create || mail
}

fn looks_like_calendar_create(text: &str) -> bool {
    let t = crate::intent_router::normalise(text);
    CREATE_HINTS.iter().any(|h| t.contains(h))
}

/// 本地诚实回复：落库、可流式推出，不调用模型。
#[allow(clippy::too_many_arguments)]
pub(crate) fn local_honesty_turn(
    store: &MemoryStore,
    rec: &mut TraceRecorder,
    session_id: &str,
    user_text: &str,
    card: &Persona,
    on_delta: Option<&mut dyn FnMut(&str)>,
) -> rusqlite::Result<DialogueOutcome> {
    rec.simple(
        "local_honesty",
        "本地零工具诚实提示",
        "hit",
        Some(user_text),
    );
    let reply = LOCAL_CLOUD_TOOLS_HINT.to_string();
    if let Some(cb) = on_delta {
        cb(&reply);
    }
    let filter = generation::filter(&reply);
    // model_used=true：助手正文要进历史，且 UI 不得把这句标成「本地模型未就绪」。
    let turn_id = persist_model_turn(
        store,
        rec,
        session_id,
        user_text,
        &reply,
        true,
        None,
        Some(&filter),
        card.disagreement_policy.per_turns,
    )?;
    Ok(DialogueOutcome {
        reply,
        filter,
        model_used: true,
        crisis: false,
        tool: None,
        task: None,
        turn_id: Some(turn_id),
        failure: None,
        cta: Some(CTA_SWITCH_CLOUD_DO.to_string()),
        delivery: None,
        blocks: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b2_phrase_needs_cloud_tools() {
        assert!(local_needs_cloud_tools("今天有什么会或邮件？"));
        assert!(local_needs_cloud_tools("今天有什么会"));
        assert!(local_needs_cloud_tools("今天有什么邮件"));
        assert!(local_needs_cloud_tools("今天的日程"));
        assert!(local_needs_cloud_tools("帮我约明天下午开会"));
    }

    #[test]
    fn ordinary_chat_and_recall_stay_open() {
        assert!(!local_needs_cloud_tools("我今天好累"));
        assert!(!local_needs_cloud_tools("在忙什么？"));
        assert!(!local_needs_cloud_tools("昨天说了什么"));
        assert!(!local_needs_cloud_tools("帮我总结一下今天的会议纪要"));
        assert!(!local_needs_cloud_tools("今天吃什么"));
    }
}
