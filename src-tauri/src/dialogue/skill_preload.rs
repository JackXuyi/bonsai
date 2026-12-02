//! `/` pin → 引擎在模型开口前调用 `skill_load`（plan-agent-seams D7）。

use std::cell::{Cell, RefCell};

use crate::memory::MemoryStore;

use super::cloud_util::{ensure_task_open, tool_label};
use super::trace::TraceRecorder;
use super::types::{TaskCard, TaskStep};

pub(crate) fn preload_pinned(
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
) -> rusqlite::Result<()> {
    if kit.pinned_packs.is_empty() {
        return Ok(());
    }
    if !kit.catalog_all().iter().any(|d| d.name == "skill_load") {
        return Ok(());
    }
    let packs = kit.pinned_packs.clone();
    for pack in packs {
        let args = crate::skill::preload_args(&pack);
        let args_text = args.to_string();
        ensure_task_open(store, kit, user_text, session_id, task, task_open, on_task)?;
        let started = std::time::Instant::now();
        match crate::mcp_admin::execute_audited(store, kit, "skill_load", args) {
            Ok(out) => {
                let call_id = format!("pin_{}", pack.id);
                msgs.push(crate::llm::ToolMsg::assistant_tool_calls(vec![
                    crate::llm::ToolCallOut {
                        id: call_id.clone(),
                        name: "skill_load".into(),
                        arguments: args_text.clone(),
                    },
                ]));
                msgs.push(crate::llm::ToolMsg::tool_result(&call_id, &out.summary));
                rec.tool_call("skill_load", &args_text, &out.summary, "ok", None, started.elapsed());
                *executed += 1;
                summaries.push(format!("skill_load：{}", pack.id));
                if label.is_none() {
                    *label = tool_label(kit, "skill_load");
                }
                if task_open.get() {
                    let mut t = task.borrow_mut();
                    let seq = t.steps.len();
                    t.steps.push(TaskStep {
                        seq,
                        tool: "skill_load".into(),
                        status: "ok".into(),
                    });
                }
            }
            Err(e) => {
                rec.tool_call("skill_load", &args_text, "", "error", Some(&e), started.elapsed());
                kit.trace(format!("skill_load:{}", e));
            }
        }
    }
    Ok(())
}
