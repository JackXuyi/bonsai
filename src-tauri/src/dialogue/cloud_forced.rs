//! Cloud forced recall / perception legs (plan-cloud-forced-recall v2).
//!
//! Engine executes `memory_search` / `perception_search` before the FC loop,
//! injects protocol-shaped tool messages, then continues `tool_choice: auto`.

use std::cell::{Cell, RefCell};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::memory::MemoryStore;

use super::cloud_util::{ensure_task_open, tool_label};
use super::local_legs::memory_search_args;
use super::trace::TraceRecorder;
use super::types::{TaskCard, TaskStep};

const FORCED_TOOLS: &[&str] = &["memory_search", "perception_search"];

const FORCED_NOTE: &str = "（系统：上方已是 memory_search / perception_search 的工具结果。请依据结果回答；若还需日历或其他工具可继续调用。）";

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
    let mut ok_count = 0usize;
    let mut seq = 0u32;
    for name in FORCED_TOOLS {
        if !kit.catalog_all().iter().any(|d| d.name == *name) {
            continue;
        }
        let args = memory_search_args(user_text);
        let args_text = args.to_string();
        kit.trace(format!("cloud:forced-{name}"));
        // 开卡在执行前，保证 audit 行带 task_id（同 FC 循环）。
        ensure_task_open(store, kit, user_text, session_id, task, task_open, on_task)?;
        let t_tool = std::time::Instant::now();
        match crate::mcp_admin::execute_audited(store, kit, name, args) {
            Err(e) => {
                rec.tool_call(name, &args_text, "", "error", Some(&e), t_tool.elapsed());
                kit.trace(format!("cloud:forced-{name}:error"));
            }
            Ok(out) => {
                seq += 1;
                let call_id = forced_call_id(name, seq);
                msgs.push(crate::llm::ToolMsg::assistant_tool_calls(vec![
                    crate::llm::ToolCallOut {
                        id: call_id.clone(),
                        name: (*name).to_string(),
                        arguments: args_text.clone(),
                    },
                ]));
                let fed = crate::context::compact_tool_result(&out.summary);
                msgs.push(crate::llm::ToolMsg::tool_result(
                    &call_id,
                    fed.as_deref().unwrap_or(&out.summary),
                ));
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
                        tool: (*name).to_string(),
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
                ok_count += 1;
            }
        }
    }
    if ok_count > 0 {
        msgs.push(crate::llm::ToolMsg::user(FORCED_NOTE));
    }
    Ok(ok_count)
}

fn forced_call_id(name: &str, seq: u32) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("forced_{name}_{seq}_{nanos}")
}

#[cfg(test)]
mod note_tests {
    #[test]
    fn forced_note_mentions_results() {
        assert!(super::FORCED_NOTE.contains("工具结果"));
        assert!(super::FORCED_NOTE.contains("memory_search"));
    }
}
