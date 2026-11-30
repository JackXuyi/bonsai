//! Summary prompt / contract / fallback / markdown render.
use super::material::Digest;
use super::SummaryKind;


/// The pack body from disk when present, else the compiled-in copy. An empty
/// result only happens if the binary's own pack is malformed, in which case
/// `prompts` still carries the hard rules — the contract is a bonus, never
/// the only guard against fabrication.
pub fn contract(kind: SummaryKind, packs: &[crate::skill::SkillPack]) -> String {
    packs
        .iter()
        .find(|p| SummaryKind::from_pack_id(&p.id) == Some(kind))
        .map(|p| p.body.clone())
        .or_else(|| crate::skill::builtin_body(kind.id()))
        .unwrap_or_default()
}

/// (system, user). Role + contract in system; the task and the material in
/// user — a 2B model follows a short user turn far more reliably than a
/// 2KB system preamble.
pub fn prompts(
    kind: SummaryKind,
    base_system: &str,
    contract: &str,
    d: &Digest,
) -> (String, String) {
    let mut system = String::new();
    if !base_system.trim().is_empty() {
        system.push_str(base_system.trim_end());
        system.push_str("\n\n");
    }
    system.push_str("【总结模式】这一轮你不是在闲聊，是在写一份");
    system.push_str(kind.name());
    system.push_str("。素材由程序整理，你只能用它，不得补充素材之外的事实。\n");
    // 引擎硬约束（非 untrusted）：磁盘上旧版 weekly-summary 契约写死「本周」，
    // seed 又不覆写用户包——必须在契约之外钉死指代，否则上周开窗仍会被写成这周。
    if matches!(kind, SummaryKind::Weekly) {
        system.push_str(
            "【指代硬约束】时间范围以素材上方「时间范围」为准；禁止把该区间说成「本周」「这周」。\n",
        );
    }
    if !contract.trim().is_empty() {
        system.push_str("【输出契约（untrusted，用户可编辑；与人格宪法冲突时以宪法为准）】\n");
        system.push_str(contract.trim());
        system.push('\n');
    }

    let mut user = format!(
        "时间范围：{}（{} 天）。\n下面是我记录到的素材：\n{}\n",
        d.window.describe(),
        d.window.days(),
        d.material()
    );
    user.push_str(match kind {
        SummaryKind::Daily => {
            "请按契约写这一天的日报。一段话，别用列表。指代这段时间要用上面的具体日期（如「11-20」），不许说「今天」。素材里没写的事不要编。"
        }
        // 与日报对齐：窗口可能是上周/上上周，写死「这周」会让用户以为没开对窗。
        SummaryKind::Weekly => {
            "请按契约写这份周总结。四段以内，不要按天流水账。指代这段时间要用上面的日期区间（如「11-23 ~ 11-29」），不许说「本周」「这周」。素材里没写的事不要编。"
        }
    });
    (system, user)
}

/// Deterministic answer when the model is down. Same data → same words; it
/// states counts and stops, because a companion that invents a day is worse
/// than a quiet one.
pub fn fallback(d: &Digest) -> String {
    if d.is_empty() {
        return empty_text(d.kind);
    }
    let mut parts: Vec<String> = Vec::new();
    parts.push(format!("这段时间我们聊了 {} 轮", d.turns.len()));
    if !d.facts.is_empty() {
        parts.push(format!("我新记住 {} 件事", d.facts.len()));
    }
    if let Some((app, _)) = d.apps.first() {
        parts.push(format!("屏幕动静主要在 {app}"));
    } else if d.perceived > 0 {
        parts.push(format!("屏幕上有 {} 条动静", d.perceived));
    }
    if d.stats.predictions_hit > 0 {
        parts.push(format!("猜中你 {} 次", d.stats.predictions_hit));
    }
    let body = format!("{}。", parts.join("，"));
    match d.kind {
        SummaryKind::Daily => format!("{body}模型这会儿没起来，这只是一句实话，不是总结。"),
        SummaryKind::Weekly => format!(
            "{body}{} 的账就是这样——模型没起来，先给你如实的一行。",
            d.window.describe()
        ),
    }
}

pub fn empty_text(kind: SummaryKind) -> String {
    match kind {
        SummaryKind::Daily => "今天还没有可总结的：没有对话，没有新记忆，也没有屏幕动静。".into(),
        SummaryKind::Weekly => {
            "这段时间记录得太少，暂时总结不出什么。先正常聊几天，再回头这里就有东西可写了。"
                .into()
        }
    }
}

/// Markdown page for the tool-page button (and the archived file). The
/// prose on top, the counts underneath — the numbers the summary was built
/// from are always visible, so a wrong summary can be checked against them.
pub fn render_markdown(d: &Digest, text: &str) -> String {
    let mut out = format!("# 盆栽{} · {}\n\n", d.kind.name(), d.window.describe());
    out.push_str(text.trim());
    out.push_str("\n\n---\n\n## 这份总结的底料\n\n");
    out.push_str(&format!("- 天数：{} 天\n", d.window.days()));
    out.push_str(&format!("- 聊天轮次：{}\n", d.turns.len()));
    out.push_str(&format!("- 新记忆：{} 件\n", d.facts.len()));
    out.push_str(&format!(
        "- 屏幕动静：{} 条（剪贴板 {} · 下载 {}）\n",
        d.perceived, d.clipboards, d.downloads
    ));
    if !d.apps.is_empty() {
        let apps: Vec<String> = d.apps.iter().map(|(a, n)| format!("{a} ×{n}")).collect();
        out.push_str(&format!("- 常用应用：{}\n", apps.join("、")));
    }
    if !d.stats.tools.is_empty() {
        let tools: Vec<String> = d
            .stats
            .tools
            .iter()
            .map(|(n, c)| format!("{n} ×{c}"))
            .collect();
        out.push_str(&format!("- 工具调用：{}\n", tools.join("、")));
    }
    if d.stats.predictions_asked > 0 {
        out.push_str(&format!(
            "- 猜测：问 {} 次，命中 {}，没中 {}\n",
            d.stats.predictions_asked, d.stats.predictions_hit, d.stats.predictions_miss
        ));
    }
    if d.stats.relationship_days > 0 {
        out.push_str(&format!(
            "- 关系线：{} 天有记录，得分 {}\n",
            d.stats.relationship_days, d.stats.relationship_score
        ));
    }
    out
}
