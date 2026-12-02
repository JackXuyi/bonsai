//! 轮内压缩、工具目录裁剪、C1 摘要（digest）。
//!
//! 压缩阶梯权威：`docs/zh/plan-memory-layers/v1`（C0/C1/C2）。

use super::budget::{estimate, estimate_msg, is_cjk, CAP_TOOL_RESULT, TOOL_DESC_MAX_CHARS};

// ---------------------------------------------------------------- 摘要（C1，T6）
//
// C1 触发 = 预算丢轮 ∨ 轮数超过 Y（plan-memory-layers D4）。丢掉 / 滑出
// 保留窗的轮抽成短句合并进 `sessions.digest`，同轮二次 build 喂回 system。
//
// 三条自我约束：
// - **只记事实不记语气**：摘要是给模型当背景的，人格由 system 段保证。
// - **抽取式，零模型**：热路径不调模型。C2 才是模型摘要，默认关、夜间跑。
// - **幂等靠水位线**：合并哪些轮由调用方按 `digest_upto_event_id` 过滤。

/// 摘要单行上限（**字**，含 `- [MM-DD] ` 前缀）。
pub const DIGEST_LINE_MAX_CHARS: usize = 60;
/// 摘要总长上限（字）。与 plan-context/v1 `CAP_DIGEST=1200` 对齐（M4）；
/// 超限时优先丢最旧 **C1 短行**；C2 人话块受 D5 保护。
pub const DIGEST_MAX_CHARS: usize = 1200;
/// 单侧原文截断长度：60 字减去 `- [11-23] `（约 10）与 ` → `（3）后对半分。
const DIGEST_SIDE_CHARS: usize = 22;
/// 主动搭话那轮的合成前缀（没有用户原话，别让摘要看起来像用户说的）。
pub(crate) const DIGEST_PROACTIVE: &str = "（主动说）";

/// 被 L0 丢掉的一轮：摘要的原料。
pub struct DigestTurn<'a> {
    pub day: &'a str,
    pub user: &'a str,
    pub assistant: &'a str,
    /// 该轮的收尾事件 id：调用方据此推进 `digest_upto_event_id`。
    pub upto_id: i64,
}

/// 按字符截断，超出补 `…`。摘要（L1/L2）共用的唯一实现。
pub fn clip_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// 取「第一句 + 前 N 字」：压掉换行与连续空白，遇到句末标点就停。
///
/// 摘要行必须单行——多行会把总额度算错，也会把列表结构冲散。
fn first_clause(text: &str, max_chars: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    let mut clipped = false;
    for c in flat.chars() {
        if matches!(c, '。' | '！' | '？' | '!' | '?' | '；' | ';') {
            break;
        }
        if out.chars().count() >= max_chars {
            clipped = true;
            break;
        }
        out.push(c);
    }
    let mut out = out.trim().to_string();
    // 全符号 / 全空白视为抽取失败（§6.4 末条）：这种「一轮」没有信息量。
    if !out.chars().any(|c| c.is_alphanumeric()) {
        return String::new();
    }
    // 截过就留标记：读者（模型和排查的人）都要知道这不是原话全文。
    if clipped {
        out.push('…');
    }
    out
}

/// 单行摘要：`- [MM-DD] 用户诉求 → 助手首句`。两侧都抽不出来 → `None`。
pub fn digest_line(day: &str, user: &str, assistant: &str) -> Option<String> {
    let u = first_clause(user, DIGEST_SIDE_CHARS);
    let a = first_clause(assistant, DIGEST_SIDE_CHARS);
    if u.is_empty() && a.is_empty() {
        return None;
    }
    let mut line = String::from("- ");
    if !day.is_empty() {
        line.push('[');
        line.push_str(day);
        line.push_str("] ");
    }
    if !u.is_empty() && !a.is_empty() {
        line.push_str(&u);
        line.push_str(" → ");
        line.push_str(&a);
    } else if !u.is_empty() {
        line.push_str(&u);
    } else {
        line.push_str(DIGEST_PROACTIVE);
        line.push_str(&a);
    }
    Some(clip_chars(&line, DIGEST_LINE_MAX_CHARS))
}

/// C1 抽取式短行（以 `- ` 开头）。其余行视为 C2 人话块（D5 保护）。
pub fn is_c1_digest_line(line: &str) -> bool {
    line.trim_start().starts_with("- ")
}

/// 把新丢掉的轮合并进现有摘要（plan-memory-layers C1 / D5）。
///
/// - 新行追加在末尾（时间序），完全重复的行不再加一次；
/// - 非列表行（C2 人话）**保留**；
/// - 超 [`DIGEST_MAX_CHARS`]：先丢最旧 C1 短行；不得先丢 C2 块；
///   若只剩 C2 仍超限 → 截断 C2 尾部保开头。
pub fn digest_merge(existing: Option<&str>, dropped: &[DigestTurn<'_>]) -> String {
    let mut lines: Vec<String> = existing
        .unwrap_or("")
        .lines()
        .map(|l| l.trim_end().to_string())
        .filter(|l| !l.trim().is_empty())
        .collect();

    for turn in dropped {
        if let Some(line) = digest_line(turn.day, turn.user, turn.assistant) {
            if !lines.iter().any(|l| l == &line) {
                lines.push(line);
            }
        }
    }

    trim_digest_lines(&mut lines);
    lines.join("\n")
}

fn line_cost(line: &str) -> usize {
    line.chars().count() + 1
}

fn trim_digest_lines(lines: &mut Vec<String>) {
    let mut total: usize = lines.iter().map(|l| line_cost(l)).sum();
    while total > DIGEST_MAX_CHARS && !lines.is_empty() {
        if let Some(i) = lines.iter().position(|l| is_c1_digest_line(l)) {
            // 还有更晚的行可留时才丢；只剩一行则走截断。
            if lines.len() == 1 {
                break;
            }
            total = total.saturating_sub(line_cost(&lines[i]));
            lines.remove(i);
            continue;
        }
        // 只剩 C2 块：截断首块尾部。
        let first = &lines[0];
        let keep = DIGEST_MAX_CHARS.saturating_sub(1);
        if first.chars().count() <= keep {
            break;
        }
        let clipped = clip_chars(first, keep);
        total = total.saturating_sub(line_cost(first)).saturating_add(line_cost(&clipped));
        lines[0] = clipped;
        // 其余非 C1 行若仍超，整行丢掉（极端）。
        while total > DIGEST_MAX_CHARS && lines.len() > 1 {
            let last = lines.len() - 1;
            total = total.saturating_sub(line_cost(&lines[last]));
            lines.pop();
        }
        break;
    }
}

// ---------------------------------------------------------------- 轮内压缩（T3）
//
// 只做两件事（plan §6.6）：单条 `tool` 结果超长就降级、工具目录超长就裁。
// **铁律：只换内容，不删消息**——Chat Completion 协议要求 `tool_call_id`
// 与 `assistant(tool_calls)` 一一对应，删一条就 400。所以这里的产物始终
// 「同一条消息、更短的 content」，调用方负责原地替换。

/// 单字符的估算成本（与 [`estimate`] 相同的分桶，但不做整体向上取整，
/// 便于在压缩时按 token 预算精确切片）。
fn char_cost(c: char) -> f64 {
    if is_cjk(c) {
        1.0
    } else if c.is_ascii_alphanumeric() || c.is_ascii_whitespace() {
        0.25
    } else {
        0.75
    }
}

/// 从头取，最多装 `budget` tokens，返回字符数。
fn head_chars_for(text: &str, budget: f64) -> usize {
    let mut used = 0.0;
    let mut n = 0usize;
    for c in text.chars() {
        let next = used + char_cost(c);
        if next > budget {
            break;
        }
        used = next;
        n += 1;
    }
    n
}

/// 从尾取，最多装 `budget` tokens，返回字符数。
fn tail_chars_for(text: &str, budget: f64) -> usize {
    let mut used = 0.0;
    let mut n = 0usize;
    for c in text.chars().rev() {
        let next = used + char_cost(c);
        if next > budget {
            break;
        }
        used = next;
        n += 1;
    }
    n
}

/// 省略标记。格式固定（同输入同输出），单测与「是否已压缩」的判断都靠它。
pub fn omission_marker(omitted: usize) -> String {
    format!("\n…（已省略 {omitted} 字）\n")
}

/// 单条工具结果降级（plan §6.6 第 1 条）。
///
/// 超过 [`CAP_TOOL_RESULT`] 就压成「head 70% + tail 20%（都按上限算）+ 省略
/// 标记」。返回 `None` 表示无需压缩，调用方原样下发。
///
/// 为什么按上限而不是按原文比例：按原文留 90% 等于没压，8k 字的结果照样
/// 占 8k tokens，预算永远算不准。
pub fn compact_tool_result(text: &str) -> Option<String> {
    let total = estimate(text);
    if total <= CAP_TOOL_RESULT {
        return None;
    }
    let mut head_n = head_chars_for(text, CAP_TOOL_RESULT as f64 * 0.7);
    let mut tail_n = tail_chars_for(text, CAP_TOOL_RESULT as f64 * 0.2);
    // 优先贴齐换行，少切半截路径/列表行（plan-context/v1）。
    head_n = snap_before_newline(text, head_n, 40);
    tail_n = snap_after_newline_from_end(text, tail_n, 40);
    let chars = text.chars().count();
    if head_n + tail_n >= chars {
        return None;
    }
    let omitted = chars.saturating_sub(head_n + tail_n);
    let head: String = text.chars().take(head_n).collect();
    let tail: String = text.chars().skip(chars - tail_n).collect();
    Some(format!("{head}{}{tail}", omission_marker(omitted)))
}

fn snap_before_newline(text: &str, n: usize, slack: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let chars: Vec<char> = text.chars().collect();
    let end = n.min(chars.len());
    let start = end.saturating_sub(slack);
    if let Some(rel) = chars[start..end].iter().rposition(|c| *c == '\n') {
        return start + rel + 1;
    }
    end
}

fn snap_after_newline_from_end(text: &str, n: usize, slack: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    let start = len.saturating_sub(n);
    let probe_end = (start + slack).min(len);
    if let Some(rel) = chars[start..probe_end].iter().position(|c| *c == '\n') {
        return len - (start + rel + 1);
    }
    n
}

/// 按 token 预算裁工具目录（plan-context/v1）。
///
/// - `retain == true`（Builtin）：只截 description，**永不丢弃**。
/// - 其余（MCP 等）：description 截到 [`TOOL_DESC_MAX_CHARS`]，再按顺序装入
///   `cap_tokens`；装不下从该条起整条丢弃（不跳着塞）。
///
/// 返回（保留的 specs, 被丢弃的工具名）。若仅有非 retain 且第一条就超预算，
/// 仍保留第一条——空目录比轻微超预算更糟。
pub fn trim_tool_catalog(
    mut specs: Vec<crate::llm::ToolSpec>,
    cap_tokens: usize,
) -> (Vec<crate::llm::ToolSpec>, Vec<String>) {
    for s in specs.iter_mut() {
        if s.description.chars().count() > TOOL_DESC_MAX_CHARS {
            let mut d: String = s.description.chars().take(TOOL_DESC_MAX_CHARS).collect();
            d.push('…');
            s.description = d;
        }
    }
    let cost = |s: &crate::llm::ToolSpec| -> usize {
        // parameters 是 JSON Schema，不能截（截了参数就填错），只能整条丢。
        let params = s
            .parameters
            .as_ref()
            .map(|p| p.to_string())
            .unwrap_or_default();
        estimate_msg(&s.name) + estimate(&s.description) + estimate(&params)
    };

    let mut retained = Vec::new();
    let mut mcp = Vec::new();
    for s in specs {
        if s.retain {
            retained.push(s);
        } else {
            mcp.push(s);
        }
    }

    let mut kept_mcp: Vec<crate::llm::ToolSpec> = Vec::with_capacity(mcp.len());
    let mut dropped: Vec<String> = Vec::new();
    let mut used = 0usize;
    let mut over = false;
    for (i, s) in mcp.into_iter().enumerate() {
        let c = cost(&s);
        if !over && (i == 0 || used + c <= cap_tokens) {
            used += c;
            kept_mcp.push(s);
        } else {
            over = true;
            dropped.push(s.name);
        }
    }
    retained.extend(kept_mcp);
    (retained, dropped)
}
