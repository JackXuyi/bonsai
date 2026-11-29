//! Keyword / LIKE-leg extraction for memory recall.

use super::gate::normalise;

// ---------------------------------------------------------------- keywords

const SCAFFOLDING: &[&str] = &[
    "总结一下",
    "总结",
    "整理一下",
    "整理",
    "回顾一下",
    "回顾",
    "复盘",
    "帮我",
    "说说",
    "讲讲",
    "翻翻",
    "翻一下",
    "查查",
    "查一下",
    "找找",
    "找一下",
    "看看",
    "看一下",
    "什么",
    "哪些",
    "咋样",
    "怎么样",
    "那天",
    "当天",
    "时候",
    // 2026-11-21：「周四聊天原文」去掉日期后剩下的「聊天原文」做不出有效
    // LIKE 腿——回看原文类请求要的是整窗扫描，这些词一律剥掉。
    "原文",
    "逐字",
    "聊天",
    "内容",
    // 2026-11-23（S1）：S0 基线暴露的元指代词——它们指向「对话行为」本身，
    // 不是可检索的内容。留着只会切出「之前」「上次」这种全库噪声腿，
    // 反而让真正的整窗兜底跑不起来。
    "上次",
    "之前",
    "以前",
    "那次",
    "当时",
    "刚才",
    "刚刚",
    "那件事",
    "那个事",
    "这件事",
    "那个",
    "这个",
    "还记得",
    "记得吗",
];

/// Single-char particles and dialogue verbs that never make a keyword.
const STOP_CHARS: &[char] = &[
    '的', '了', '吗', '呢', '吧', '啊', '啥', '我', '你', '他', '她', '它', '们', '这', '那', '跟',
    '和', '与', '就', '也', '都', '还', '说', '聊', '讲', '谈', '提', '问', '记', '得', '过', '有',
    '个',
];

/// What is left after the date phrase and the scaffolding fall off — the
/// LIKE legs of the search. Empty = window-only scan (honest, still useful).
/// `extra_scaffolding` lets other consumers (perception_search) strip their
/// own domain words with the SAME implementation (AGENTS.md 硬约束 1).
/// Extra words are stripped BEFORE the generic list: domain phrases are
/// longer and must win ("在用什么" must not be chopped to "在用" by the
/// generic "什么").
pub fn keywords_with(text: &str, date_phrase: &str, extra_scaffolding: &[&str]) -> Vec<String> {
    let t = stripped(text, date_phrase, extra_scaffolding);
    let segments = t
        .chars()
        .map(|c| {
            if STOP_CHARS.contains(&c) || c.is_ascii_punctuation() {
                ' '
            } else {
                c
            }
        })
        .collect::<String>();
    let mut out: Vec<String> = segments
        .split_whitespace()
        .filter(|s| s.chars().count() >= 2)
        .map(|s| s.to_string())
        .collect();
    out.sort_by_key(|s| std::cmp::Reverse(s.chars().count()));
    out.truncate(2);
    out
}

/// 去掉日期短语与脚手架词后的裸文本。切词（`keywords_with`）与腿展开
/// （`legs`）共用这一份剥离逻辑——两处各写一遍必然漂移。
fn stripped(text: &str, date_phrase: &str, extra_scaffolding: &[&str]) -> String {
    let mut t = normalise(text);
    if !date_phrase.is_empty() {
        t = t.replace(&normalise(date_phrase), "");
    }
    for s in extra_scaffolding.iter().chain(SCAFFOLDING.iter()) {
        t = t.replace(s, "");
    }
    t
}

/// memory_search 自身的调用点（无额外脚手架词）。`pub(crate)` 只为 S0 检索
/// 基线（`memory::eval_recall`）复用同一份切词实现——基线若另写一份切词，
/// 量出来的就不是线上链路（AGENTS.md 硬约束 1）。
pub(crate) fn keywords(text: &str, date_phrase: &str) -> Vec<String> {
    keywords_with(text, date_phrase, &[])
}

/// 单条 SQL 里最多挂多少条 LIKE 腿。原腿 + 同义展开共享此上限
///（S3：24，给近义簇留位；再多噪声腿收益递减）。
pub(crate) const MAX_LIKE_LEGS: usize = 24;

/// 能进腿的字符：停用字、ASCII 标点、空白一律不参与（它们是分词边界）。
fn is_leg_char(c: char) -> bool {
    !STOP_CHARS.contains(&c) && !c.is_ascii_punctuation() && !c.is_whitespace()
}

/// 裸文本里所有含实字的相邻切片。停用字允许出现在窗口里（否则「所有权」
/// 这种「实字夹停用字」的词一条腿都产不出来——S0 基线里精确片段唯一的
/// 失手就是它），但不能两个字都是停用字（「的说 / 提过」是纯噪声）。
fn bigrams_of(t: &str) -> Vec<String> {
    let chars: Vec<char> = t.chars().collect();
    let mut out = Vec::new();
    for pair in chars.windows(2) {
        let real = pair.iter().filter(|c| is_leg_char(**c)).count();
        let boundary = pair
            .iter()
            .any(|c| c.is_ascii_punctuation() || c.is_whitespace());
        if real >= 1 && !boundary {
            push_leg(&mut out, pair.iter().collect());
        }
    }
    out
}

/// 切词段 → LIKE 腿（S1，2026-11-23）。
///
/// S0 基线量出的事故：`keywords` 只按停用字/标点切段，而中文没有空格，
/// 于是「报销流程怎么走」整段成一条腿，`LIKE '%报销流程怎么走%'` 永远
/// 匹配不到「我在走报销流程…」——字面自然句的端到端命中率只有 8%。
///
/// 补法是段内展开 2-gram：整段仍保留（长腿精确），再加裸文本里所有相邻
/// 二字切片（短腿兜底）。代价是噪声腿变多（OR 关系，只会多召回不会漏），
/// 收益是「词被句法裹住」不再等于没命中。
fn legs_from_segments(segments: &[String], text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for bg in bigrams_of(text) {
        push_leg(&mut out, bg);
        if out.len() >= MAX_LIKE_LEGS {
            break;
        }
    }
    for seg in segments {
        push_leg(&mut out, seg.clone());
        if out.len() >= MAX_LIKE_LEGS {
            break;
        }
    }
    out.truncate(MAX_LIKE_LEGS);
    out
}

fn push_leg(out: &mut Vec<String>, leg: String) {
    if !out.contains(&leg) {
        out.push(leg);
    }
}

/// memory_search 真正下发给 SQL 的腿。基线（eval_recall）也走这一份，
/// 量的才是线上行为。
///
/// S3（近义召回）：原腿之后追加同义簇展开，OR 进 LIKE——只多召回不漏。
pub(crate) fn legs(text: &str, date_phrase: &str) -> Vec<String> {
    let bare = stripped(text, date_phrase, &[]);
    let base = legs_from_segments(&keywords(text, date_phrase), &bare);
    let mut out = crate::memory::synonym::expand_legs(&bare, &base);
    out.truncate(MAX_LIKE_LEGS);
    out
}
