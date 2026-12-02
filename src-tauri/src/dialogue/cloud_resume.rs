//! Mount a prepared session resume into the cloud tool loop (plan-autonomy M2).

use std::cell::{Cell, RefCell};

use crate::memory::MemoryStore;

use super::trace::TraceRecorder;
use super::types::TaskCard;

/// 若本会话有已 `prepare_resume` 的 running 任务，挂到 kit/task 并注入 system 注记。
/// 返回是否挂载成功（成功则调用方应跳过计划轮，并把 `executed` 对齐 cursor）。
pub(crate) fn try_mount_session_resume(
    store: &MemoryStore,
    kit: &mut crate::mcp_admin::AgentKit,
    session_id: &str,
    msgs: &mut [crate::llm::ToolMsg],
    task: &RefCell<TaskCard>,
    task_open: &Cell<bool>,
    executed: &mut usize,
    rec: &mut TraceRecorder,
    on_task: &mut Option<&mut dyn FnMut(serde_json::Value)>,
) -> bool {
    let Ok(conn) = store.write_guard() else {
        return false;
    };
    let Ok(Some(m)) = crate::task_recovery::session_ready_resume(&conn, session_id) else {
        return false;
    };
    drop(conn);

    task.borrow_mut().id = m.task_id.clone();
    if let Ok(mut g) = kit.task_id.lock() {
        *g = Some(m.task_id.clone());
    }
    kit.canceled = crate::mcp_admin::register_cancel(&m.task_id);
    task_open.set(true);
    *executed = m.resume_cursor.max(0) as usize;

    let pending = if m.pending_intents.is_empty() {
        String::new()
    } else {
        format!("；待做：{}", m.pending_intents.join(" → "))
    };
    let note = format!(
        "\n\n（系统：续跑任务 {}，目标「{}」。已完成步勿重做；从步骤 {} 继续{}。）",
        m.task_id,
        crate::agent_tools::clip_chars(&m.goal, 60),
        m.resume_cursor + 1,
        pending
    );
    if let Some(sys) = msgs.first_mut() {
        if sys.role == "system" {
            if let Some(c) = sys.content.as_mut() {
                c.push_str(&note);
            }
        }
    }
    if let Some(cb) = on_task.as_deref_mut() {
        cb(serde_json::json!({
            "event": "task_start",
            "id": m.task_id,
            "goal": m.goal,
            "planned": true,
            "resumed": true,
            "resumeCursor": m.resume_cursor,
        }));
    }
    rec.simple(
        "task_resume",
        "续跑挂载",
        "ready",
        Some(&format!("cursor={}", m.resume_cursor)),
    );
    true
}
