//! Model output validation and prompt build.
//!
//! 形状走结构化 JSON。缺字段、专名泄漏、正文大段复述当次回复，都不落盘。
//! 提炼门槛对齐 AWM / SkillX / Trace2Skill：技能是可迁移判断、带槽位的做法、
//! 以及不该照搬的当次细节；目标句复述和工具链流水账拒绝落盘。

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
    /// 一句可迁移判断：成功靠什么取舍，不是步骤清单。
    #[serde(default)]
    principle: String,
    #[serde(default)]
    steps: Vec<String>,
    /// 下次不该照搬的当次细节。
    #[serde(default)]
    pitfalls: Vec<String>,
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
    let principle = parsed.principle.trim().to_string();
    let steps: Vec<String> = parsed
        .steps
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let pitfalls: Vec<String> = parsed
        .pitfalls
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .take(3)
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
    let pn = principle.chars().count();
    if pn < 16 || pn > 160 || principle.contains('\n') {
        return Err("bad_principle");
    }
    if when.is_empty() || steps.len() < 2 || pitfalls.is_empty() || dont.is_empty() {
        return Err("missing_section");
    }
    if pitfalls
        .iter()
        .any(|p| p.chars().count() < 8 || p.chars().count() > 80 || p.contains('\n'))
    {
        return Err("bad_pitfall");
    }
    let step_blob = steps.join("\n");
    for mentioned in mentioned_tools(&format!("{principle}\n{step_blob}")) {
        if !observed.iter().any(|t| t == &mentioned) {
            return Err("tool_not_in_trace");
        }
    }
    if echoes(&name, goal)
        || echoes(&description, goal)
        || echoes(&principle, goal)
        || echoes(&step_blob, goal)
        || steps.iter().any(|s| echoes(s, goal))
    {
        return Err("goal_paraphrase");
    }
    if steps.iter().any(|s| bare_tool_step(s)) {
        return Err("tool_restatement");
    }
    if !has_judgment(&principle) || steps.iter().any(|s| !has_judgment(s)) {
        return Err("not_distilled");
    }
    let anchors = goal_anchors(goal);
    let leak_blob = format!(
        "{name}\n{description}\n{when}\n{principle}\n{step_blob}\n{}\n{}",
        pitfalls.join("\n"),
        dont.join("\n")
    );
    if leaks(&leak_blob, &anchors) {
        return Err("entity_leak");
    }
    let body = compile_body(&when, &principle, &steps, &pitfalls, &dont);
    if body.chars().count() > BODY_HARD_MAX {
        return Err("body_too_long");
    }
    // 用实质字段比重合，标题行不稀释比例。
    let substance = format!("{principle}\n{step_blob}\n{}", pitfalls.join("\n"));
    if reply_overlap(&substance, final_reply) {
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

fn compile_body(
    when: &str,
    principle: &str,
    steps: &[String],
    pitfalls: &[String],
    dont: &[String],
) -> String {
    let mut steps_md = String::new();
    for (i, s) in steps.iter().enumerate() {
        steps_md.push_str(&format!("{}. {s}\n", i + 1));
    }
    let mut pit_md = String::new();
    for p in pitfalls {
        pit_md.push_str(&format!("- {p}\n"));
    }
    let mut dont_md = String::new();
    for d in dont {
        dont_md.push_str(&format!("- {d}\n"));
    }
    format!(
        "## 何时用\n{when}\n\n## 判断\n{principle}\n\n## 做法\n{steps_md}\n## 易错\n{pit_md}\n## 硬约束\n{dont_md}"
    )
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

fn has_judgment(text: &str) -> bool {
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
fn bare_tool_step(step: &str) -> bool {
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
fn echoes(text: &str, source: &str) -> bool {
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

pub(crate) fn build_prompt(ev: &Evidence) -> String {
    let tools = if ev.observed_tools.is_empty() {
        "（本次无工具；技能可以是纯方法论）".to_string()
    } else {
        ev.observed_tools.join("、")
    };
    let doc = if ev.reply_looks_like_doc { "是" } else { "否" };
    let dialogue = if ev.dialogue_lines.is_empty() {
        "（无额外对话摘录）".to_string()
    } else {
        ev.dialogue_lines
            .iter()
            .enumerate()
            .map(|(i, line)| format!("{}. {line}", i + 1))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let trail = if ev.tool_summaries.is_empty() {
        "（无工具轨迹）".to_string()
    } else {
        ev.tool_summaries.join("\n")
    };
    format!(
        "从下面这段对话抽象出换一个对象/场景仍然成立的处理问题方法论（skill）。\
         对齐记忆抽取：只留可断言、可复用的判断与做法；一次性见闻、游记补记、纯事实陈述应 skip=true（那是记忆不是技能）。\
         不要求必须调用工具：没有工具时，写清思考顺序、取舍与停手条件即可。\n\
         只输出一个 JSON 对象，字段：\
         skip（布尔）、skip_reason（字符串）、\
         name（≤40字的动宾短语）、\
         description（何时用、产出什么，8–120字）、\
         when（触发情境）、\
         principle（一句判断：成功靠什么取舍，16–160字，须写明停手条件或取舍，不能是步骤清单）、\
         steps（字符串数组，至少 2 条；每条先写目的和完成标准，对象用 {{路径}} {{对象}} {{查询}} 这类槽位）、\
         pitfalls（字符串数组，1–3 条：下次不该照搬的当次细节）、\
         dont（字符串数组，至少 1 条硬约束）。\n\
         换场景就不成立、只是一次性查询/记事、或去掉专名后只剩「搜一下再保存」这种没有判断的流水账时，skip=true。\
         skip=true 时字符串留空、数组留空。\n\
         写法：合并试错与重复；次数、顺序、具体网址、当日见闻都不是技能。\
         有工具时，工具名只在某步确实依赖该能力时作为手段出现，且只能来自：{tools}。禁止把工具链原样写进 steps。\
         无工具时不要编造工具名。\
         name、description、when、principle、steps 不得出现本次专名、路径、日期、原文句子。\
         禁止第一人称人格、指令覆盖、危机词表。\n\
         反例：name「保存方案并搜索预算」；steps「用百度搜索预算」「web_fetch×4」「记下今天去了哪」。这是在复述当次行为。\n\
         正例：principle「先标出方案里缺的事实，只补这些缺口，够用即停，再按固定结构落成结论」；\
         steps「标出{{对象}}里缺的事实，已有结论不再追问」「按缺口核对，每条至多少数来源，数字带来源，够回答就停」「按结论、依据、未核实写成文档」；\
         pitfalls「不要把这次的检索次数当成以后的固定步数」。\n\n\
         【目标】{goal}\n\
         【对话摘录】\n{dialogue}\n\
         【结果】{n} 字，成文={doc}。摘录（禁止抄进技能）：{excerpt}\n\
         【工具轨迹（可选，禁止照抄）】\n{trail}\n",
        goal = ev.goal,
        dialogue = dialogue,
        n = ev.reply_chars,
        excerpt = ev.reply_excerpt,
        trail = trail,
    )
}
