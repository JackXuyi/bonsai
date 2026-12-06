//! 蒸馏提示词（M4 分轨 + M5 库内合并 + M6 分层）。

use super::evidence::Evidence;

/// 已有自动包摘要，注入提示词供模型选择 modify/keep。
#[derive(Debug, Clone)]
pub struct LibraryEntry {
    pub id: String,
    pub name: String,
    pub description: String,
}

pub(crate) fn build_prompt(ev: &Evidence, library: &[LibraryEntry]) -> String {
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
    let lib = if library.is_empty() {
        "（暂无自动技能）".to_string()
    } else {
        library
            .iter()
            .take(24)
            .map(|e| format!("- id={}｜{}｜{}", e.id, e.name, e.description))
            .collect::<Vec<_>>()
            .join("\n")
    };
    format!(
        "先判断 kind，再标 layer，再决定是否成包。\
         kind：methodology / episodic_note / thin_tool。仅 methodology 可建或改库。\
         layer：planning（跨步骤取舍的规划方法论，唯一可单独落盘）、\
         functional（多步工具子程序）、atomic（单点坑点）。\
         functional/atomic 不得单独建包：要么 skip，要么作为 planning 的 functional/atomic 数组成员写入同一包。\n\
         action：add / modify（填 target_id）/ keep；主题相近优先 modify。\n\
         只输出 JSON，字段：skip、skip_reason、kind、layer、action、target_id、\
         name、description、when、principle、steps、pitfalls、dont、\
         functional（0–3 条可选功能子流程）、atomic（0–3 条可选原子坑点）。\
         skip=true、action=keep、或 layer≠planning 时其余可留空。\n\
         工具名只能来自：{tools}；禁止照抄工具链与专名/日期/原文。\n\
         反例 layer=atomic 单独建包；反例 kind=episodic_note 记某湖见闻。\n\
         正例 layer=planning：name「规划一小时车程周边一日游」；\
         steps 写约束筛点→门票时效→回写笔记；\
         functional「核对{{门票手段}}生效窗口，未生效先外围安排」；\
         atomic「证件生效窗口未到不要入园检票」；\
         pitfalls「不要把某次实走的专名景点写进技能名」。\n\n\
         【已有自动技能】\n{lib}\n\
         【目标】{goal}\n\
         【对话摘录】\n{dialogue}\n\
         【结果】{n} 字，成文={doc}。摘录（禁止抄进技能）：{excerpt}\n\
         【工具轨迹（可选，禁止照抄）】\n{trail}\n",
        lib = lib,
        goal = ev.goal,
        dialogue = dialogue,
        n = ev.reply_chars,
        excerpt = ev.reply_excerpt,
        trail = trail,
    )
}
