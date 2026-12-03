//! Candidate selection from task snaps.
//!
//! 入选看「换一个对象还成立的流程」，不看成功次数。纯检索、只加载已有技能的轨迹丢弃。
//! 同一归一目标的多次尝试合成一条，证据取最像流程的那次。

use rusqlite::{params, Connection, OptionalExtension};

use super::EXPLICIT_PHRASES;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToolClass {
    Lookup,
    Read,
    Mutate,
    Meta,
    Other,
}

/// 工具叶名。`builtin:fs_read` 与测试里的 `fs:read` 都折成 `fs_read`。
pub(crate) const TOOL_LEAVES: &[&str] = &[
    "web_search",
    "web_fetch",
    "memory_search",
    "perception_search",
    "market_search",
    "market_install",
    "fs_search",
    "fs_list",
    "fs_read",
    "fs_write",
    "fs_edit",
    "fs_delete",
    "fs_copy",
    "fs_move",
    "calendar_agenda",
    "calendar_next",
    "calendar_search",
    "mail_unread",
    "mail_draft",
    "mail_mark_read",
    "skill_load",
];

pub(crate) fn class_of(leaf: &str) -> ToolClass {
    match leaf {
        "web_search" | "web_fetch" | "memory_search" | "perception_search" | "market_search"
        | "fs_search" | "fs_list" | "calendar_agenda" | "calendar_next" | "calendar_search"
        | "mail_unread" => ToolClass::Lookup,
        "fs_read" => ToolClass::Read,
        "market_install" | "fs_write" | "fs_edit" | "fs_delete" | "fs_copy" | "fs_move"
        | "mail_draft" | "mail_mark_read" => ToolClass::Mutate,
        "skill_load" => ToolClass::Meta,
        _ => ToolClass::Other,
    }
}

pub(crate) fn leaf_of(step: &str) -> String {
    let Some((left, right)) = step.split_once(':') else {
        return step.trim().to_string();
    };
    let right = right.trim().trim_end_matches(':');
    if matches!(left, "builtin" | "mcp" | "skill") {
        right.to_string()
    } else if right.is_empty() {
        left.to_string()
    } else {
        format!("{left}_{right}")
    }
}

#[derive(Debug, Clone)]
pub(crate) struct FoldedStep {
    pub leaf: String,
    pub count: usize,
    pub class: ToolClass,
}

/// 连续相同叶名并成一步。签名用叶名，不再铺开重试。
pub(crate) fn fold_chain(chain: &[String]) -> Vec<FoldedStep> {
    let mut out: Vec<FoldedStep> = Vec::new();
    for step in chain {
        let leaf = leaf_of(step);
        if leaf.is_empty() {
            continue;
        }
        if let Some(last) = out.last_mut() {
            if last.leaf == leaf {
                last.count += 1;
                continue;
            }
        }
        out.push(FoldedStep {
            class: class_of(&leaf),
            leaf,
            count: 1,
        });
    }
    out
}

pub(crate) fn signature(steps: &[FoldedStep]) -> String {
    steps
        .iter()
        .map(|s| {
            if s.count > 1 {
                format!("{}×{}", s.leaf, s.count)
            } else {
                s.leaf.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(">")
}

/// 去掉引号和首尾标点，用来把同一句话的多次尝试并到一组。
pub(crate) fn normalize_goal(goal: &str) -> String {
    let mut out = String::new();
    let mut prev_space = false;
    for ch in goal.chars() {
        if "「」\"'“”‘’《》【】()（）".contains(ch) {
            continue;
        }
        if ch.is_whitespace() {
            if !prev_space && !out.is_empty() {
                out.push(' ');
                prev_space = true;
            }
            continue;
        }
        prev_space = false;
        out.push(ch);
    }
    out.trim()
        .trim_end_matches(|c: char| "。！？!?…，,、；;".contains(c))
        .to_string()
}

#[derive(Debug, Clone)]
pub struct TaskSnap {
    pub id: String,
    pub status: String,
    pub goal: String,
    pub final_reply: Option<String>,
    pub session_id: Option<String>,
    /// 非失败的 tool 调用数。
    pub ok_tools: usize,
    /// 成功调用的有序 `tool:action`。失败重试不进入签名。
    pub chain: Vec<String>,
    pub user_texts: Vec<String>,
    pub crisis: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmitReason {
    Explicit,
    Repeated(usize),
    Composed,
}

impl AdmitReason {
    pub fn label(self) -> String {
        match self {
            AdmitReason::Explicit => "显式固化".into(),
            AdmitReason::Repeated(n) => format!("重复 {n} 次"),
            AdmitReason::Composed => "读后成文".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// 第一条是证据来源（最像流程的那次），其余同目标尝试一并消费。
    pub task_ids: Vec<String>,
    pub chain_key: String,
    pub explicit: bool,
    pub reason: AdmitReason,
}

pub(crate) fn has_explicit(texts: &[String]) -> bool {
    texts
        .iter()
        .any(|t| EXPLICIT_PHRASES.iter().any(|p| t.contains(p)))
}

/// 显式短语只认本任务的目标，以及「包含这段目标」的那句用户话。
/// 会话里另一轮的「做成技能」不会把本任务抬进来。
fn explicit_for(snap: &TaskSnap) -> bool {
    if has_explicit(std::slice::from_ref(&snap.goal)) {
        return true;
    }
    let goal = snap.goal.trim();
    if goal.is_empty() {
        return false;
    }
    snap.user_texts
        .iter()
        .any(|u| u.contains(goal) && has_explicit(std::slice::from_ref(u)))
}

fn procedure_score(steps: &[FoldedStep]) -> i32 {
    let mut score = 0;
    for s in steps {
        score += match s.class {
            ToolClass::Read => 100,
            ToolClass::Mutate if s.leaf == "market_install" => 5,
            ToolClass::Mutate => 40,
            ToolClass::Other => 15,
            ToolClass::Lookup => 1,
            ToolClass::Meta => -20,
        };
    }
    score
}

fn reply_ok(snap: &TaskSnap) -> bool {
    snap.final_reply
        .as_ref()
        .is_some_and(|r| !r.trim().is_empty())
}

/// 纯函数：从快照筛候选。
pub fn select_candidates(snaps: &[TaskSnap], consumed: &std::collections::HashSet<String>) -> Vec<Candidate> {
    let mut groups: Vec<Vec<&TaskSnap>> = Vec::new();
    for s in snaps {
        if consumed.contains(&s.id) || s.crisis || s.status != "done" || !reply_ok(s) {
            continue;
        }
        let key = normalize_goal(&s.goal);
        let key = if key.is_empty() {
            format!("id:{}", s.id)
        } else {
            key
        };
        if let Some(group) = groups.iter_mut().find(|g| {
            g.first().is_some_and(|h| {
                let hk = normalize_goal(&h.goal);
                if hk.is_empty() {
                    format!("id:{}", h.id) == key
                } else {
                    hk == key
                }
            })
        }) {
            group.push(s);
        } else {
            groups.push(vec![s]);
        }
    }

    let mut out = Vec::new();
    for group in groups {
        let winner = group.iter().copied().reduce(|best, s| {
            let sb = procedure_score(&fold_chain(&s.chain));
            let bb = procedure_score(&fold_chain(&best.chain));
            if sb > bb { s } else { best }
        });
        let Some(winner) = winner else { continue };
        let steps = fold_chain(&winner.chain);
        let only_meta = !steps.is_empty() && steps.iter().all(|s| s.class == ToolClass::Meta);
        if only_meta {
            continue;
        }
        let explicit = group.iter().any(|s| explicit_for(s));
        let lookup_only = !steps.is_empty() && steps.iter().all(|s| s.class == ToolClass::Lookup);
        let has_procedure = steps
            .iter()
            .any(|s| matches!(s.class, ToolClass::Read | ToolClass::Mutate));
        let reason = if explicit {
            AdmitReason::Explicit
        } else if has_procedure {
            AdmitReason::Composed
        } else if group.len() >= 2 && !lookup_only && !steps.is_empty() {
            AdmitReason::Repeated(group.len())
        } else {
            continue;
        };
        let mut task_ids = vec![winner.id.clone()];
        for s in &group {
            if s.id != winner.id {
                task_ids.push(s.id.clone());
            }
        }
        out.push(Candidate {
            task_ids,
            chain_key: signature(&steps),
            explicit,
            reason,
        });
    }
    out
}

pub fn load_task_snap(conn: &Connection, task_id: &str) -> rusqlite::Result<Option<TaskSnap>> {
    let row: Option<(String, String, String, Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT id, status, goal, final_reply, session_id FROM tasks WHERE id = ?1",
            params![task_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .optional()?;
    let Some((id, status, goal, final_reply, session_id)) = row else {
        return Ok(None);
    };

    let mut stmt = conn.prepare(
        "SELECT tool, action, COALESCE(result_status, outcome, '') FROM tool_calls
         WHERE task_id = ?1 ORDER BY id ASC",
    )?;
    let mut ok_tools = 0usize;
    let mut chain = Vec::new();
    let rows = stmt.query_map(params![task_id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })?;
    for row in rows {
        let (tool, action, status) = row?;
        let fail = status.contains("fail")
            || status.contains("error")
            || status == "denied"
            || status == "timeout";
        if fail {
            continue;
        }
        ok_tools += 1;
        chain.push(format!("{tool}:{action}"));
    }

    let mut user_texts = Vec::new();
    let mut crisis = false;
    if let Some(ref sid) = session_id {
        let mut tstmt = conn.prepare(
            "SELECT user_text, kind FROM turn_trace
             WHERE session_id = ?1 AND user_text IS NOT NULL
             ORDER BY id DESC LIMIT 8",
        )?;
        let trows = tstmt.query_map(params![sid], |r| {
            Ok((r.get::<_, Option<String>>(0)?, r.get::<_, String>(1)?))
        })?;
        for tr in trows {
            let (ut, kind) = tr?;
            if kind == "crisis" {
                crisis = true;
            }
            if let Some(u) = ut {
                user_texts.push(u);
            }
        }
    }

    Ok(Some(TaskSnap {
        id,
        status,
        goal,
        final_reply,
        session_id,
        ok_tools,
        chain,
        user_texts,
        crisis,
    }))
}
