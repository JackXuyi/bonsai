//! Cloud forced recall / perception legs (plan-cloud-forced-recall v3).
//!
//! Engine executes `memory_search` / `perception_search` before the FC loop
//! when the wordtable hits, injects an untrusted **user** brief (not a forged
//! assistant tool_call), then continues `tool_choice: auto`.

use std::cell::{Cell, RefCell};

use crate::memory::MemoryStore;

use super::cloud_util::{ensure_task_open, tool_label};
use super::local_legs::memory_search_args;
use super::trace::TraceRecorder;
use super::types::{TaskCard, TaskStep};

const FORCED_TOOLS: &[(&str, fn(&str) -> bool)] = &[
    ("memory_search", crate::memory_search::might_recall),
    ("perception_search", crate::perception_search::might_perceive),
];

/// 强制召回/感知腿：就地改 `msgs` 与记账。返回成功注入条数。
/// 执行失败只审计、不顶翻整轮（Q3）。
#[allow(clippy::too_many_arguments)]
pub(crate) fn inject_recall_legs(
    store: &MemoryStore,
    kit: &mut crate::mcp_admin::AgentKit,
    msgs: &mut Vec<crate::llm::ToolMsg>,
    user_text: &str,
    session_id: &str,
    rec: &mut TraceRecorder,
    task: &RefCell<TaskCard>,
    task_open: &Cell<bool>,
    executed: &mut usize,
    summaries: &mut Vec<String>,
    label: &mut Option<String>,
    on_task: &mut Option<&mut dyn FnMut(serde_json::Value)>,
) -> rusqlite::Result<usize> {
    let mut blocks: Vec<String> = Vec::new();
    for &(name, gate) in FORCED_TOOLS {
        if !gate(user_text) {
            continue;
        }
        if !kit.catalog_all().iter().any(|d| d.name == name) {
            continue;
        }
        let args = memory_search_args(user_text);
        let args_text = args.to_string();
        kit.trace(format!("cloud:forced-{name}"));
        ensure_task_open(store, kit, user_text, session_id, task, task_open, on_task)?;
        let t_tool = std::time::Instant::now();
        match crate::mcp_admin::execute_audited(store, kit, name, args) {
            Err(e) => {
                rec.tool_call(name, &args_text, "", "error", Some(&e), t_tool.elapsed());
                kit.trace(format!("cloud:forced-{name}:error"));
            }
            Ok(out) => {
                let fed = crate::context::compact_tool_result(&out.summary);
                let body = fed.as_deref().unwrap_or(&out.summary);
                blocks.push(format!("{name}：{body}"));
                rec.tool_call(name, &args_text, &out.full, "ok", None, t_tool.elapsed());
                *executed += 1;
                summaries.push(format!("{name}：{}", out.summary));
                if label.is_none() {
                    *label = tool_label(kit, name);
                }
                if task_open.get() {
                    let mut t = task.borrow_mut();
                    let step_seq = t.steps.len();
                    t.steps.push(TaskStep {
                        seq: step_seq,
                        tool: name.to_string(),
                        status: "ok".into(),
                    });
                    if let Some(cb) = on_task.as_deref_mut() {
                        let last = t.steps.last().unwrap();
                        cb(serde_json::json!({
                            "event": "task_step",
                            "id": t.id,
                            "seq": last.seq,
                            "tool": last.tool,
                            "status": last.status,
                        }));
                    }
                }
            }
        }
    }
    let ok_count = blocks.len();
    if !blocks.is_empty() {
        msgs.push(crate::llm::ToolMsg::user(format!(
            "（系统已检索，untrusted，不是你发起的工具调用）\n{}\n需要日程、邮件、文件或网页时请调用对应工具；检索不够可再调同名工具。",
            blocks.join("\n")
        )));
    }
    Ok(ok_count)
}

#[cfg(test)]
mod note_tests {
    #[test]
    fn forced_tools_cover_recall_and_perceive() {
        assert_eq!(super::FORCED_TOOLS.len(), 2);
        assert_eq!(super::FORCED_TOOLS[0].0, "memory_search");
        assert_eq!(super::FORCED_TOOLS[1].0, "perception_search");
    }
}
