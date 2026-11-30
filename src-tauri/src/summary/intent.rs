//! Summary intent routing (verb ∩ time-window table).
use super::SummaryKind;


/// Verbs that mean "summarise". A verb alone never routes — a time word must
/// accompany it, otherwise "总结一下这段代码" would hijack a normal turn.
const SUMMARY_VERBS: &[&str] = &[
    "总结",
    "回顾",
    "复盘",
    "汇总",
    "梳理",
    "干了啥",
    "干了什么",
    "做了啥",
    "做了什么",
    "干啥了",
    "做了什么",
    "进展",
    "日报",
    "周报",
];

const WEEK_WORDS: &[&str] = &[
    "本周",
    "这周",
    "这一周",
    "这礼拜",
    "上周",
    "上上周",
    "上个周",
    "上个礼拜",
    "上个星期",
    "近7天",
    "最近7天",
    "最近七天",
    "近七天",
    "一周",
    "周报",
];

const DAY_WORDS: &[&str] = &["今天", "今日", "今儿", "日报", "这一天"];

/// Objects that turn "总结" into a different task (a document, a meeting
/// minute, a how-to question). Checked before anything else.
const EXCLUDE_OBJECTS: &[&str] = &[
    "纪要",
    "记录",
    "模板",
    "怎么写",
    "如何写",
    "写一个",
    "这段代码",
    "这篇文章",
    "这篇论文",
    "这个方案",
    "这个文档",
    "这本书",
    "这段视频",
    "会议内容",
];

/// Rule-based intent, deliberately model-free: a wrong hijack is the most
/// damaging failure this feature can have, and a dead model must not change
/// whether "总结一下今天" works.
///
/// 表驱动（intent_router）：排除物 → 动词∩周窗 → 动词∩日窗。周优先于日
/// （「今天和这周」取宽窗）。
const SUMMARY_RULES: &[crate::intent_router::Rule<'static, SummaryKind>] = &[
    crate::intent_router::Rule {
        when: crate::intent_router::Match::All(&[SUMMARY_VERBS, WEEK_WORDS]),
        label: SummaryKind::Weekly,
    },
    crate::intent_router::Rule {
        when: crate::intent_router::Match::All(&[SUMMARY_VERBS, DAY_WORDS]),
        label: SummaryKind::Daily,
    },
];

const SUMMARY_TABLE: crate::intent_router::Table<'static, SummaryKind> =
    crate::intent_router::Table {
        exclusions: EXCLUDE_OBJECTS,
        rules: SUMMARY_RULES,
    };

pub fn intent(text: &str) -> Option<SummaryKind> {
    SUMMARY_TABLE.first(text)
}
