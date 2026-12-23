//! L0 装配：按预算裁剪历史轮。

use crate::persona::eval::Turn;

use super::budget::{
    estimate, estimate_msg, estimate_turn, Budget, CAP_DIGEST, CAP_PRIOR_TOOLS,
    CAP_RETRIEVED_MEMORY, HISTORY_MAX_TURNS, PRIOR_TOOLS_MAX,
};

// ---------------------------------------------------------------- 装配（L0）

/// 最近 2 轮即使装不下也留（plan §6.3 第 3 步的例外）：陪伴场景里
/// 「上一句说了什么」比预算本身重要，硬压到 0 轮会让对话立刻失忆。
pub const MIN_KEEP_TURNS: usize = 2;

/// 摘要段的标题。措辞刻意写明「系统压缩，非用户原话」——避免模型把
/// 摘要当成用户说过的话去引用，也避免用户以为自己的话被改写了。
pub const DIGEST_HEADER: &str = "# 较早对话摘要（系统压缩，非用户原话）\n";

/// 上一轮工具回放标题（plan-context/v1 §5）。
pub const PRIOR_TOOLS_HEADER: &str = "# 上一轮工具（系统回放，非用户原话）\n";

/// 上一轮一条工具调用的回放素材（来自 `trace_steps`，不是审计表正文）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriorToolCall {
    pub name: String,
    pub summary: String,
}

/// 装配输入。系统段拆成 `env` 与 `body` 两截只是为了与现状拼接顺序一致
/// （`format!("{env}{body}")`，环境段在最前）。
pub struct BuildInput<'a> {
    pub env: &'a str,
    pub body: &'a str,
    /// L1/L2 摘要正文（T6 才写库，暂无时传 `None`）；进 system 末尾。
    pub digest: Option<&'a str>,
    /// 隐式检索记忆块（plan-intelligence-phase2 I2）；`None`/空 = 零注入。
    pub retrieved: Option<&'a str>,
    /// 上一轮工具回放（云端）；空切片 = 不注入。
    pub prior_tools: &'a [PriorToolCall],
    /// 已按 [`HISTORY_MAX_TURNS`] 上限读出的历史，oldest first。
    pub history: Vec<Turn>,
    /// 本轮用户消息：**不截**，只计入估算。
    pub user_text: &'a str,
    /// 是否给工具结果留额度。云端工具循环会往消息序列里插 `tool` 消息，
    /// 必须留；本地模式零工具调用，留了就是白占 2B 的 8192 窗口。
    pub reserve_tool_room: bool,
}

/// 装配结果（plan §6.3）。
#[derive(Debug, Clone)]
pub struct Built {
    /// env + body（+ 摘要段）。
    pub system: String,
    /// 已按预算裁剪，oldest first；内容与顺序未改动。
    pub turns: Vec<Turn>,
    /// 被 L0 丢掉的轮数（0 = 没压），给 trace 与 T7 观测用。
    pub dropped: usize,
    /// 本轮请求的输入估算（system + 历史 + 用户话，不含答复预留）。
    pub est_tokens: usize,
    /// `system` 的估算（与 `est_tokens` 同一套估算器）。
    pub system_tokens: usize,
    /// 历史轮 + 本轮用户话的估算；不含 system，也不含 tools[]。
    pub message_tokens: usize,
}

/// 把上一轮工具步压成 system 段；超 [`CAP_PRIOR_TOOLS`] 或 [`PRIOR_TOOLS_MAX`]
/// 就截断。空输入 → 空串。
pub fn format_prior_tools(tools: &[PriorToolCall]) -> String {
    if tools.is_empty() {
        return String::new();
    }
    let mut out = String::from(PRIOR_TOOLS_HEADER);
    let mut used = estimate(PRIOR_TOOLS_HEADER);
    for (i, t) in tools.iter().take(PRIOR_TOOLS_MAX).enumerate() {
        let name = t.name.trim();
        if name.is_empty() {
            continue;
        }
        let summary = clip_summary(t.summary.trim(), 160);
        let line = format!("- {name}：{summary}\n");
        let cost = estimate(&line);
        if i > 0 && used + cost > CAP_PRIOR_TOOLS {
            break;
        }
        if i == 0 && used + cost > CAP_PRIOR_TOOLS {
            // 第一条也超：硬截到预算内，仍留一行，避免整段空白却有 header。
            let keep = CAP_PRIOR_TOOLS.saturating_sub(used).saturating_mul(2);
            let clipped: String = line.chars().take(keep.max(8)).collect();
            out.push_str(&clipped);
            if !clipped.ends_with('\n') {
                out.push('\n');
            }
            break;
        }
        out.push_str(&line);
        used += cost;
    }
    if out == PRIOR_TOOLS_HEADER {
        return String::new();
    }
    out
}

fn clip_summary(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars).collect();
    out.push('…');
    out
}

/// 按预算装配一轮上下文（plan §6.3 / plan-context/v1）。
///
/// 预算充足时**逐条等价**于现状：system 仍是 `env + body`，历史原样返回，
/// `dropped = 0`——这一条由单测锁定，避免「加预算」顺手改变对话手感。
/// 装不下时从最旧开始丢（不跳着塞，保持连续），最近 [`MIN_KEEP_TURNS`]
/// 轮无条件保留。
pub fn build(input: BuildInput<'_>, budget: Budget) -> Built {
    let mut system = String::with_capacity(
        input.env.len()
            + input.body.len()
            + CAP_DIGEST * 3
            + CAP_RETRIEVED_MEMORY * 3
            + CAP_PRIOR_TOOLS * 3,
    );
    system.push_str(input.env);
    system.push_str(input.body);
    if let Some(retrieved) = input.retrieved.filter(|d| !d.trim().is_empty()) {
        // 检索段在 digest 之前：历史摘要更「会话内」，检索是跨会话长期记忆。
        let trimmed = retrieved.trim_end();
        let cap_chars = CAP_RETRIEVED_MEMORY.saturating_mul(2); // 粗对齐 token cap
        let cut: String = trimmed.chars().take(cap_chars).collect();
        system.push('\n');
        system.push_str(&cut);
        if !cut.ends_with('\n') {
            system.push('\n');
        }
    }

    // 上一轮工具回放：与隐式记忆同级；装不下整段让路（不挤爆 usable）。
    let prior_block = format_prior_tools(input.prior_tools);
    if !prior_block.is_empty() {
        let mut trial = system.clone();
        trial.push_str(&prior_block);
        if estimate_msg(&trial) <= budget.usable {
            system = trial;
        }
    }

    if let Some(digest) = input.digest.filter(|d| !d.trim().is_empty()) {
        system.push_str(DIGEST_HEADER);
        system.push_str(digest.trim_end());
        system.push('\n');
    }

    // 不可压段全部算进 fixed：宪法/边界/环境/画像/skill/摘要都不参与 L0。
    let fixed = estimate_msg(&system);
    let room = if input.reserve_tool_room {
        budget.history_room(fixed)
    } else {
        budget.usable.saturating_sub(fixed)
    };

    let total = input.history.len();
    let mut kept: Vec<Turn> = Vec::with_capacity(total.min(HISTORY_MAX_TURNS));
    let mut used = 0usize;
    for (i, turn) in input
        .history
        .into_iter()
        .rev()
        .take(HISTORY_MAX_TURNS)
        .enumerate()
    {
        let cost = estimate_turn(&turn.user, &turn.assistant);
        if i >= MIN_KEEP_TURNS && used + cost > room {
            break;
        }
        used += cost;
        kept.push(turn);
    }
    let dropped = total - kept.len();
    kept.reverse();
    let user_tokens = estimate_msg(input.user_text);
    let message_tokens = used.saturating_add(user_tokens);

    Built {
        system,
        turns: kept,
        dropped,
        est_tokens: fixed.saturating_add(message_tokens),
        system_tokens: fixed,
        message_tokens,
    }
}

#[cfg(test)]
mod prior_tools_tests {
    use super::*;
    use crate::context::budget::Budget;

    #[test]
    fn format_prior_tools_caps_count_and_skips_empty() {
        assert!(format_prior_tools(&[]).is_empty());
        let tools: Vec<PriorToolCall> = (0..6)
            .map(|i| PriorToolCall {
                name: if i == 1 {
                    String::new()
                } else {
                    format!("tool_{i}")
                },
                summary: format!("摘要{i}"),
            })
            .collect();
        let block = format_prior_tools(&tools);
        assert!(block.starts_with(PRIOR_TOOLS_HEADER));
        assert!(block.contains("tool_0"));
        assert!(!block.contains("tool_1："), "空名跳过");
        let lines = block.lines().filter(|l| l.starts_with('-')).count();
        assert!(lines <= PRIOR_TOOLS_MAX);
        assert!(block.contains("tool_2"));
    }

    #[test]
    fn prior_tools_land_before_digest_and_yield_when_over_budget() {
        let tools = [PriorToolCall {
            name: "fs_read".into(),
            summary: "读了 /tmp/a".into(),
        }];
        let ok = build(
            BuildInput {
                env: "环境。\n",
                body: "宪法。",
                digest: Some("- [12-01] 聊过旧话题"),
                retrieved: None,
                prior_tools: &tools,
                history: vec![],
                user_text: "接着读",
                reserve_tool_room: true,
            },
            Budget::from_model("deepseek-chat", None),
        );
        assert!(ok.system.contains("fs_read"));
        assert!(ok.system.contains("读了 /tmp/a"));
        let p = ok.system.find(PRIOR_TOOLS_HEADER.trim()).unwrap();
        let d = ok.system.find(DIGEST_HEADER.trim()).unwrap();
        assert!(p < d, "回放段必须在 digest 之前");

        let crowded = build(
            BuildInput {
                env: "",
                body: &"宪法".repeat(800),
                digest: None,
                retrieved: None,
                prior_tools: &tools,
                history: vec![],
                user_text: "hi",
                reserve_tool_room: false,
            },
            Budget::new(1000, 1000),
        );
        assert!(
            !crowded.system.contains(PRIOR_TOOLS_HEADER.trim()),
            "装不下必须整段让路"
        );
    }
}
