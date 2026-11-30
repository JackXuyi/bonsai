//! Intent gate: should the kit offer `memory_search` this turn.

// ---------------------------------------------------------------- intent gate

/// Recall-ish markers. Any hit (plus the bare date-number pattern below)
/// makes the kit offer `memory_search` this turn. False positives only cost
/// one extra model round — the model may simply decline the tool — so the
/// list leans inclusive; false negatives are the costly side (the 18th
/// question must never be answerable from air again).
const RECALL_MARKERS: &[&str] = &[
    "总结",
    "回顾",
    "复盘",
    "回忆",
    "还记得",
    "记得吗",
    "印象",
    "上次",
    "历史",
    "说过",
    "说了",
    "说啥",
    "聊过",
    "聊了",
    "聊到",
    "讲过",
    "讲了",
    "讲啥",
    "提过",
    "提到",
    "谈过",
    "谈到",
    "记录",
    "聊天记录",
    // 2026-11-21 turn 13–20 教训：「周四聊天原文」一个词都不沾——用户要的
    // 是回看原文，不是新聊天。「原文/逐字」进了词表，星期词由 has_weekday 兜底。
    "原文",
    "逐字",
    // 2026-11-23（S1，S0 基线暴露）：元指代词一个都不在表里 → 「之前说过的
    // 那个事」根本不上工具，模型凭 6 轮上下文硬答。这类词只指向「过去的
    // 对话」本身，命中就该给工具（多一轮的成本远低于装不记得）。
    "之前",
    "以前",
    "那次",
    "当时",
    "刚才",
    "刚刚",
    "那件事",
    "那个事",
    // 2026-11-23（体感闸门探针，gate_opens_on_colloquial_recall）：17 条真实
    // 语感语料漏 8 条（47%）。口语时间词 parse_window 本来就认识（「昨天
    // 说了啥」能解析窗口），闸门却不放行——窗口解析与闸门必须是同一份认知。
    // 「来着」是「X叫什么来着」的专用语气词，精度极高。「记不记得」是
    // 「还记得/记得吗」都盖不住的第三种说法。「讨论过/商量过」补齐过去式
    // 动词组；「说到哪」补续聊问法（「聊到」已有，「说到」没有）。
    "昨天",
    "前天",
    "大前天",
    "上周",
    "上个周",
    "上个礼拜",
    "上个星期",
    "这周",
    "本周",
    "上个月",
    "来着",
    "记不记得",
    "讨论过",
    "商量过",
    "说到哪",
];

/// Lowercase + strip whitespace. Shared with perception_search (single
/// implementation, AGENTS.md 硬约束 1: 消费同一实现，不复制).
pub fn normalise(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase()
}

/// `18号` / `3日` / `5天前` / `2个月前` — a digit run glued to a date unit.
fn has_numbered_date(t: &str) -> bool {
    let chars: Vec<char> = t.chars().collect();
    for i in 0..chars.len() {
        if !chars[i].is_ascii_digit() {
            continue;
        }
        let unit: String = chars[i + 1..].iter().take(3).collect();
        if unit.starts_with('号')
            || unit.starts_with('日')
            || unit.starts_with("天前")
            || unit.starts_with("周前")
            || unit.starts_with("个月前")
            || unit.starts_with("年前")
        {
            return true;
        }
    }
    false
}

/// `周X` / `星期X` / `礼拜X` — any weekday mention is a recall signal
/// (2026-11-21 turn 18–20:「周四聊天原文」必须能进 agent_pipeline).
/// 数字日期覆盖不了「周四」，这里单独扫。X ∈ 一二三四五六日/天。
fn has_weekday(t: &str) -> bool {
    let chars: Vec<char> = t.chars().collect();
    for i in 1..chars.len() {
        let is_weekday_numeral = matches!(
            chars[i],
            '一' | '二' | '三' | '四' | '五' | '六' | '日' | '天'
        );
        if !is_weekday_numeral {
            continue;
        }
        let prev = chars[i - 1];
        if prev == '周'
            || (i >= 2 && chars[i - 2] == '星' && chars[i - 1] == '期')
            || (i >= 2 && chars[i - 2] == '礼' && chars[i - 1] == '拜')
        {
            return true;
        }
    }
    false
}

/// `should the kit offer memory_search` gate 的日期短语半边：裸数字日期 /
/// 星期词命中（不含 recall 动词表）。perception_search 用它 + 自己的动词表
/// 组装 might_perceive——日期解析只有这一份实现（plan-perception-tool §4）。
pub fn has_date_signal(text: &str) -> bool {
    let t = normalise(text);
    !t.is_empty() && (has_numbered_date(&t) || has_weekday(&t))
}

/// Should the kit offer `memory_search` for this user text?
///
/// R2 (plan-perception-forced-edge v3): literal `memory_search` bypasses the
/// Chinese lexicon — same shape as perception E2.
pub fn might_recall(text: &str) -> bool {
    let t = normalise(text);
    if t.is_empty() {
        return false;
    }
    t.contains("memory_search")
        || RECALL_MARKERS.iter().any(|w| t.contains(w))
        || has_date_signal(&t)
}
