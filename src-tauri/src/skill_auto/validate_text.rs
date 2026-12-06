//! 成包门槛用的文本闸：专名锚点、复述检测、判断词、工具名复述。
//! 从 validate 拆出，避免单文件超 700 行。

use std::collections::HashSet;

use super::select::TOOL_LEAVES;

pub(crate) fn extract_json(raw: &str) -> &str {
    let t = raw.trim();
    let t = t
        .strip_prefix("```json")
        .or_else(|| t.strip_prefix("```"))
        .unwrap_or(t)
        .trim()
        .trim_end_matches("```")
        .trim();
    if let (Some(i), Some(j)) = (t.find('{'), t.rfind('}')) {
        if j > i {
            return &t[i..=j];
        }
    }
    t
}

pub(crate) fn mentioned_tools(text: &str) -> Vec<String> {
    TOOL_LEAVES
        .iter()
        .filter(|name| text.contains(*name))
        .map(|s| (*s).to_string())
        .collect()
}

pub(crate) fn leaks(text: &str, anchors: &[String]) -> bool {
    let norm = text.to_lowercase();
    anchors.iter().any(|a| {
        let n = a.to_lowercase();
        n.chars().count() >= 2 && norm.contains(&n)
    })
}

pub(crate) fn goal_anchors(goal: &str) -> Vec<String> {
    let mut anchors = Vec::new();
    anchors.extend(quoted_spans(goal));
    anchors.extend(path_spans(goal));
    anchors.extend(digit_runs(goal));
    anchors.extend(latin_words(goal));
    anchors.extend(distinctive_cjk(goal));
    anchors.retain(|a| a.chars().count() >= 2);
    anchors.sort();
    anchors.dedup();
    anchors
}

fn quoted_spans(s: &str) -> Vec<String> {
    let pairs = [('「', '」'), ('“', '”'), ('"', '"'), ('\'', '\'')];
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if let Some((_, close)) = pairs.iter().find(|(o, _)| *o == chars[i]) {
            if let Some(rel) = chars[i + 1..].iter().position(|c| c == close) {
                let span: String = chars[i + 1..i + 1 + rel].iter().collect();
                let span = span.trim().to_string();
                if span.chars().count() >= 2 {
                    out.push(span);
                }
                i += rel + 2;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn path_spans(s: &str) -> Vec<String> {
    s.split_whitespace()
        .filter(|t| t.contains('/') || t.contains('\\') || t.starts_with('~'))
        .map(|t| t.trim_matches(|c: char| "，。、".contains(c)).to_string())
        .filter(|t| t.chars().count() >= 2)
        .collect()
}

fn digit_runs(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() {
            cur.push(c);
        } else {
            if cur.len() >= 4 {
                out.push(cur.clone());
            }
            cur.clear();
        }
    }
    if cur.len() >= 4 {
        out.push(cur);
    }
    out
}

fn latin_words(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in s.chars() {
        if c.is_ascii_alphabetic() {
            cur.push(c);
        } else {
            push_latin(&mut out, &cur);
            cur.clear();
        }
    }
    push_latin(&mut out, &cur);
    out
}

fn push_latin(out: &mut Vec<String>, cur: &str) {
    if cur.chars().count() >= 3 && !TOOL_LEAVES.contains(&cur) {
        out.push(cur.to_string());
    }
}

const GENERIC: &[&str] = &[
    "帮忙看看",
    "帮我",
    "帮忙",
    "看看",
    "看一下",
    "一下",
    "一个",
    "一份",
    "近七天",
    "七天",
    "天气",
    "预报",
    "逐时",
    "点位",
    "山上",
    "风景区",
    "生成",
    "详细",
    "相关",
    "题目",
    "面试",
    "文档",
    "阅读",
    "桌面上",
    "桌面",
    "目录下",
    "目录",
    "文件",
    "简历",
    "整理",
    "对话",
    "笔记",
    "手头",
    "应用",
    "以及",
    "并且",
    "可以",
    "请你",
    "请",
    "再拉",
    "上述",
    "下载",
    "查询",
    "汇总",
    "安排",
    "根据",
];

fn is_cjk(c: char) -> bool {
    ('\u{4e00}'..='\u{9fff}').contains(&c)
}

fn distinctive_cjk(goal: &str) -> Vec<String> {
    let mut anchors = Vec::new();
    let mut buf = String::new();
    let mut rest = goal;
    while let Some(ch) = rest.chars().next() {
        if let Some(w) = generic_at(rest) {
            push_cjk(&mut anchors, &buf);
            buf.clear();
            rest = &rest[w.len()..];
            continue;
        }
        if is_cjk(ch) {
            buf.push(ch);
        } else {
            push_cjk(&mut anchors, &buf);
            buf.clear();
        }
        rest = &rest[ch.len_utf8()..];
    }
    push_cjk(&mut anchors, &buf);
    anchors
}

fn generic_at(s: &str) -> Option<&'static str> {
    GENERIC
        .iter()
        .copied()
        .filter(|w| s.starts_with(w))
        .max_by_key(|w| w.len())
}

fn push_cjk(out: &mut Vec<String>, buf: &str) {
    let t = buf.trim_matches(|c| matches!(c, '的' | '了' | '与' | '和' | '及'));
    if t.chars().filter(|c| is_cjk(*c)).count() >= 2 {
        out.push(t.to_string());
    }
}

pub(crate) fn reply_overlap(body: &str, reply: &str) -> bool {
    let body_g = shingles(body, 8);
    let reply_g = shingles(reply, 8);
    if body_g.len() < 4 || reply_g.is_empty() {
        return false;
    }
    let hit = body_g.intersection(&reply_g).count();
    hit >= 6 && hit * 100 / body_g.len() >= 30
}

fn shingles(s: &str, n: usize) -> HashSet<String> {
    let chars: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    if chars.len() < n {
        return HashSet::new();
    }
    (0..=chars.len() - n)
        .map(|i| chars[i..i + n].iter().collect())
        .collect()
}

/// 描述接近时不再开第二包。短句不比，避免泛词误伤。
pub(crate) fn descriptions_similar(a: &str, b: &str) -> bool {
    let ga = shingles(a, 2);
    let gb = shingles(b, 2);
    if ga.len() < 4 || gb.len() < 4 {
        return false;
    }
    let inter = ga.intersection(&gb).count();
    let union = ga.union(&gb).count().max(1);
    let shorter = ga.len().min(gb.len());
    inter * 100 / union >= 55 || inter * 100 / shorter >= 80
}

fn fnv64(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn make_auto_id(name: &str) -> String {
    let norm: String = name
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(|c| c.to_lowercase())
        .collect();
    format!("auto-{:06x}", fnv64(norm.as_bytes()) & 0x00ff_ffff)
}

/// 取舍 / 停手条件。没有这些词的句子只是在罗列动作。
const JUDGMENT: &[&str] = &[
    "而不是", "而非", "不要", "不把", "不再", "别把", "避免", "除非", "否则", "直到", "为止",
    "如果", "够用", "来源", "缺口", "核对", "合并", "丢掉", "未核", "默认", "判断", "取舍",
    "优先", "至多", "至少", "确认后", "先标", "结构", "停下", "只", "若",
];

const GLUE: &[&str] = &[
    "然后", "之后", "并且", "以及", "调用", "执行", "进行", "使用", "用来", "先", "再", "并",
    "用", "把", "将", "对", "后", "的", "了", "到", "去",
];

pub(crate) fn has_judgment(text: &str) -> bool {
    let strong = JUDGMENT
        .iter()
        .any(|w| w.chars().count() >= 2 && text.contains(w));
    if strong {
        return true;
    }
    // 「只 / 若」单独出现太容易贴在「只用某工具」这种复述上，必须同时把对象收成槽位。
    (text.contains('只') || text.contains('若')) && text.contains('{')
}

/// 去掉槽位后几乎只剩工具名：这是功能复述，不是做法。
pub(crate) fn bare_tool_step(step: &str) -> bool {
    let tools = mentioned_tools(step);
    if tools.is_empty() {
        return false;
    }
    let mut rest = strip_slots(step);
    for t in &tools {
        rest = rest.replace(t, " ");
    }
    let kept: String = rest.chars().filter(|c| is_cjk(*c)).collect();
    peel_glue(&kept).chars().count() < 8
}

fn strip_slots(s: &str) -> String {
    let mut out = String::new();
    let mut depth = 0i32;
    for c in s.chars() {
        if c == '{' {
            depth += 1;
            continue;
        }
        if c == '}' {
            if depth > 0 {
                depth -= 1;
            }
            continue;
        }
        if depth == 0 {
            out.push(c);
        }
    }
    out
}

fn peel_glue(s: &str) -> String {
    let mut rest = s.to_string();
    loop {
        let mut best: Option<(usize, usize)> = None;
        for w in GLUE {
            if let Some(i) = rest.find(w) {
                let len = w.len();
                let better = match best {
                    None => true,
                    Some((bi, bl)) => i < bi || (i == bi && len > bl),
                };
                if better {
                    best = Some((i, len));
                }
            }
        }
        let Some((i, len)) = best else {
            break;
        };
        rest.replace_range(i..i + len, "");
    }
    rest
}

fn compact(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace() && !is_punct(*c))
        .collect()
}

fn is_punct(c: char) -> bool {
    matches!(
        c,
        '，' | '。' | '、' | '；' | '：' | '！' | '？' | '（' | '）' | '(' | ')' | ',' | '.' | ';'
            | ':' | '!' | '?' | '「' | '」' | '"' | '\'' | '“' | '”' | '—' | '-' | '·'
    )
}

/// 整句被目标包含，或四字窗重合过高：还在复述原任务。
pub(crate) fn echoes(text: &str, source: &str) -> bool {
    let t = compact(text);
    let s = compact(source);
    let tn = t.chars().count();
    let sn = s.chars().count();
    if tn >= 8 && sn >= 8 && (s.contains(&t) || t.contains(&s)) {
        return true;
    }
    let a = shingles(&t, 4);
    let b = shingles(&s, 4);
    if a.len() < 4 || b.len() < 4 {
        return false;
    }
    let hit = a.intersection(&b).count();
    hit >= 4 && hit * 100 / a.len().min(b.len()) >= 50
}

