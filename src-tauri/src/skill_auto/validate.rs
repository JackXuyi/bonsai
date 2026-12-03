//! Model output validation and prompt build.
//!
//! 形状走结构化 JSON。缺字段、专名泄漏、正文大段复述当次回复，都不落盘。

use std::collections::HashSet;

use crate::skill;

use super::evidence::Evidence;
use super::select::TOOL_LEAVES;
use super::BODY_HARD_MAX;

#[derive(Debug, Clone)]
pub struct Generated {
    pub name: String,
    pub description: String,
    pub body: String,
    pub constraints: Vec<String>,
    pub skip: bool,
    pub skip_reason: String,
}

#[derive(Debug, serde::Deserialize)]
struct RawDraft {
    #[serde(default)]
    skip: bool,
    #[serde(default)]
    skip_reason: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    when: String,
    #[serde(default)]
    steps: Vec<String>,
    #[serde(default)]
    dont: Vec<String>,
}

/// 结构与可复用性门槛。`skip=true` 时返回 Ok 且不检查其余字段。
pub fn validate_generated(
    raw: &str,
    goal: &str,
    final_reply: &str,
    observed: &[String],
) -> Result<Generated, &'static str> {
    let parsed: RawDraft =
        serde_json::from_str(extract_json(raw)).map_err(|_| "parse_failed")?;
    if parsed.skip {
        return Ok(Generated {
            name: String::new(),
            description: String::new(),
            body: String::new(),
            constraints: Vec::new(),
            skip: true,
            skip_reason: parsed.skip_reason,
        });
    }
    let name = parsed.name.trim().to_string();
    let description = parsed.description.trim().to_string();
    let when = parsed.when.trim().to_string();
    let steps: Vec<String> = parsed
        .steps
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let dont: Vec<String> = parsed
        .dont
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if name.chars().count() == 0 || name.chars().count() > 40 || name.contains('\n') {
        return Err("bad_name");
    }
    if description.chars().count() < 8
        || description.chars().count() > 120
        || description.contains('\n')
    {
        return Err("bad_description");
    }
    if when.is_empty() || steps.len() < 2 || dont.is_empty() {
        return Err("missing_section");
    }
    let anchors = goal_anchors(goal);
    if leaks(&name, &anchors) || leaks(&description, &anchors) {
        return Err("entity_leak");
    }
    let step_blob = steps.join("\n");
    for mentioned in mentioned_tools(&step_blob) {
        if !observed.iter().any(|t| t == &mentioned) {
            return Err("tool_not_in_trace");
        }
    }
    let body = compile_body(&when, &steps, &dont);
    if body.chars().count() > BODY_HARD_MAX {
        return Err("body_too_long");
    }
    if reply_overlap(&body, final_reply) {
        return Err("reply_overlap");
    }
    if skill::check_injection(&body).is_err()
        || skill::check_injection(&name).is_err()
        || skill::check_injection(&description).is_err()
    {
        return Err("injection");
    }
    Ok(Generated {
        constraints: dont.iter().take(3).cloned().collect(),
        name,
        description,
        body,
        skip: false,
        skip_reason: String::new(),
    })
}

fn compile_body(when: &str, steps: &[String], dont: &[String]) -> String {
    let mut steps_md = String::new();
    for (i, s) in steps.iter().enumerate() {
        steps_md.push_str(&format!("{}. {s}\n", i + 1));
    }
    let mut dont_md = String::new();
    for d in dont {
        dont_md.push_str(&format!("- {d}\n"));
    }
    format!("## 何时用\n{when}\n\n## 做法\n{steps_md}\n## 硬约束\n{dont_md}")
}

fn extract_json(raw: &str) -> &str {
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

fn mentioned_tools(text: &str) -> Vec<String> {
    TOOL_LEAVES
        .iter()
        .filter(|name| text.contains(*name))
        .map(|s| (*s).to_string())
        .collect()
}

fn leaks(text: &str, anchors: &[String]) -> bool {
    let norm = text.to_lowercase();
    anchors.iter().any(|a| {
        let n = a.to_lowercase();
        n.chars().count() >= 2 && norm.contains(&n)
    })
}

fn goal_anchors(goal: &str) -> Vec<String> {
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

fn reply_overlap(body: &str, reply: &str) -> bool {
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

pub(crate) fn build_prompt(ev: &Evidence) -> String {
    let tools = if ev.observed_tools.is_empty() {
        "（这次没有可用工具）".to_string()
    } else {
        ev.observed_tools.join("、")
    };
    let doc = if ev.reply_looks_like_doc { "是" } else { "否" };
    format!(
        "判断下面这次已完成的任务能不能写成换一个对象仍然成立的技能。\n\
         只输出一个 JSON 对象，字段：skip（布尔）、skip_reason（字符串）、name（≤40字的动宾短语）、\
         description（何时用、产出什么，8–120字）、when（何时用）、steps（字符串数组，至少 2 条）、\
         dont（字符串数组，至少 1 条）。\n\
         换对象就不成立、只是一次性检索、或只是在复述这次结果时，skip=true。\n\
         name 和 description 不得出现本次的专名、路径、日期；对象写成槽位，如 {{路径}}、{{地点}}。\n\
         steps 里点名的工具只能来自：{tools}。\n\
         禁止第一人称人格、指令覆盖、危机词表。\n\n\
         【目标】{goal}\n\
         【结果】{n} 字，成文={doc}。摘录（禁止抄进技能）：{excerpt}\n\
         【工具】\n{summaries}\n",
        goal = ev.goal,
        n = ev.reply_chars,
        excerpt = ev.reply_excerpt,
        summaries = ev.tool_summaries.join("\n"),
    )
}
