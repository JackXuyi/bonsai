//! Model output validation and prompt build.
//!
//! 形状走结构化 JSON。缺字段、专名泄漏、正文大段复述当次回复，都不落盘。
//! 提炼门槛对齐 AWM / SkillX / Trace2Skill：技能是可迁移判断、带槽位的做法、
//! 以及不该照搬的当次细节；目标句复述和工具链流水账拒绝落盘。
//! M4：模型先标 kind；仅 `methodology` 可建包，`episodic_note` / `thin_tool` 强制 skip。
//! M5：`action` = add|modify|keep；modify 须带可解析的 target_id（或由落盘侧按描述相近合并）。
//! M6：仅 `layer=planning` 落盘；`functional`/`atomic` 数组写入规划章节，单独 functional/atomic 强制 skip。

use crate::skill;

use super::validate_text::{
    bare_tool_step, echoes, extract_json, goal_anchors, has_judgment, leaks, mentioned_tools,
    reply_overlap,
};
use super::BODY_HARD_MAX;

pub use super::validate_text::make_auto_id;
pub(crate) use super::validate_text::descriptions_similar;

#[derive(Debug, Clone)]
pub struct Generated {
    pub name: String,
    pub description: String,
    pub body: String,
    pub constraints: Vec<String>,
    pub skip: bool,
    pub skip_reason: String,
    /// methodology | episodic_note | thin_tool（空=未标）。
    pub kind: String,
    /// add | modify | keep。
    pub action: String,
    /// modify 时指向已有 auto 包 id。
    pub target_id: String,
    /// planning | functional | atomic。
    pub layer: String,
}

#[derive(Debug, serde::Deserialize)]
struct RawDraft {
    #[serde(default)]
    skip: bool,
    #[serde(default)]
    skip_reason: String,
    /// methodology=可迁移方法论；episodic_note=当次见闻/笔记；thin_tool=薄工具包装。
    #[serde(default)]
    kind: String,
    /// add=新建；modify=改已有；keep=不动库。
    #[serde(default)]
    action: String,
    #[serde(default)]
    target_id: String,
    /// planning=可落盘；functional/atomic=不单独建包。
    #[serde(default)]
    layer: String,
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
    /// 规划包内的功能子流程（可选）。
    #[serde(default)]
    functional: Vec<String>,
    /// 规划包内的原子坑点（可选）。
    #[serde(default)]
    atomic: Vec<String>,
}

fn normalize_kind(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "methodology" | "method" => "methodology".into(),
        "episodic_note" | "episodic" | "note" => "episodic_note".into(),
        "thin_tool" | "thin" | "tool" => "thin_tool".into(),
        other => other.to_string(),
    }
}

fn normalize_action(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "add" | "create" => "add".into(),
        "modify" | "update" | "merge" => "modify".into(),
        "keep" | "noop" => "keep".into(),
        other => other.to_string(),
    }
}

fn normalize_layer(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "planning" | "plan" => "planning".into(),
        "functional" | "function" => "functional".into(),
        "atomic" | "atom" => "atomic".into(),
        other => other.to_string(),
    }
}

fn trim_lines(items: &[String], max: usize) -> Vec<String> {
    items
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .take(max)
        .collect()
}

fn skipped(kind: String, action: &str, layer: &str, reason: impl Into<String>) -> Generated {
    Generated {
        name: String::new(),
        description: String::new(),
        body: String::new(),
        constraints: Vec::new(),
        skip: true,
        skip_reason: reason.into(),
        kind,
        action: action.to_string(),
        target_id: String::new(),
        layer: layer.to_string(),
    }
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
    let kind = normalize_kind(&parsed.kind);
    let action = normalize_action(&parsed.action);
    let layer = normalize_layer(&parsed.layer);
    let target_id = parsed.target_id.trim().to_string();
    if parsed.skip {
        return Ok(skipped(kind, &action, &layer, parsed.skip_reason));
    }
    // 分轨：只有方法论可建包；见闻/薄工具包装强制 skip（对齐 memory：宁漏勿误）。
    match kind.as_str() {
        "methodology" => {}
        "episodic_note" => {
            return Ok(skipped(
                kind,
                &action,
                &layer,
                "分轨：当次见闻/笔记，应进 memory 或 notes，不是技能",
            ));
        }
        "thin_tool" => {
            return Ok(skipped(
                kind,
                &action,
                &layer,
                "分轨：薄工具包装或单次读写，不是可迁移方法论",
            ));
        }
        "" => return Err("bad_kind"),
        _ => {
            return Ok(skipped(
                kind.clone(),
                &action,
                &layer,
                format!("分轨：未知 kind={kind}，不建包"),
            ));
        }
    }
    match action.as_str() {
        "add" | "modify" => {}
        "keep" => {
            return Ok(skipped(kind, "keep", &layer, "库内保留，不新建也不改"));
        }
        _ => return Err("bad_action"),
    }
    // 分层：只落盘 planning；功能/原子单独抽离则 skip。
    match layer.as_str() {
        "planning" => {}
        "functional" | "atomic" => {
            return Ok(skipped(
                kind,
                &action,
                &layer,
                "分层：功能/原子层不单独建包，应写入规划技能章节",
            ));
        }
        _ => return Err("bad_layer"),
    }
    let name = parsed.name.trim().to_string();
    let description = parsed.description.trim().to_string();
    let when = parsed.when.trim().to_string();
    let principle = parsed.principle.trim().to_string();
    let steps = trim_lines(&parsed.steps, 12);
    let pitfalls = trim_lines(&parsed.pitfalls, 3);
    let dont = trim_lines(&parsed.dont, 6);
    let functional = trim_lines(&parsed.functional, 3);
    let atomic = trim_lines(&parsed.atomic, 3);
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
    if functional
        .iter()
        .chain(atomic.iter())
        .any(|p| p.chars().count() < 8 || p.chars().count() > 100 || p.contains('\n'))
    {
        return Err("bad_layer_line");
    }
    let step_blob = steps.join("\n");
    let layer_blob = format!("{}\n{}", functional.join("\n"), atomic.join("\n"));
    for mentioned in mentioned_tools(&format!("{principle}\n{step_blob}\n{layer_blob}")) {
        if !observed.iter().any(|t| t == &mentioned) {
            return Err("tool_not_in_trace");
        }
    }
    if echoes(&name, goal)
        || echoes(&description, goal)
        || echoes(&principle, goal)
        || echoes(&step_blob, goal)
        || steps.iter().any(|s| echoes(s, goal))
        || functional.iter().any(|s| echoes(s, goal))
        || atomic.iter().any(|s| echoes(s, goal))
    {
        return Err("goal_paraphrase");
    }
    if steps.iter().any(|s| bare_tool_step(s))
        || functional.iter().any(|s| bare_tool_step(s))
    {
        return Err("tool_restatement");
    }
    if !has_judgment(&principle) || steps.iter().any(|s| !has_judgment(s)) {
        return Err("not_distilled");
    }
    let anchors = goal_anchors(goal);
    let leak_blob = format!(
        "{name}\n{description}\n{when}\n{principle}\n{step_blob}\n{layer_blob}\n{}\n{}",
        pitfalls.join("\n"),
        dont.join("\n")
    );
    if leaks(&leak_blob, &anchors) {
        return Err("entity_leak");
    }
    let body = compile_body(
        &when,
        &principle,
        &steps,
        &pitfalls,
        &dont,
        &functional,
        &atomic,
    );
    if body.chars().count() > BODY_HARD_MAX {
        return Err("body_too_long");
    }
    // 用实质字段比重合，标题行不稀释比例。
    let substance = format!("{principle}\n{step_blob}\n{layer_blob}\n{}", pitfalls.join("\n"));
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
        kind,
        action,
        target_id,
        layer,
    })
}

fn compile_body(
    when: &str,
    principle: &str,
    steps: &[String],
    pitfalls: &[String],
    dont: &[String],
    functional: &[String],
    atomic: &[String],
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
    let mut extra = String::new();
    if !functional.is_empty() {
        extra.push_str("\n## 功能子流程\n");
        for (i, s) in functional.iter().enumerate() {
            extra.push_str(&format!("{}. {s}\n", i + 1));
        }
    }
    if !atomic.is_empty() {
        extra.push_str("\n## 原子坑点\n");
        for s in atomic {
            extra.push_str(&format!("- {s}\n"));
        }
    }
    format!(
        "## 何时用\n{when}\n\n## 判断\n{principle}\n\n## 做法\n{steps_md}{extra}\n## 易错\n{pit_md}\n## 硬约束\n{dont_md}"
    )
}
