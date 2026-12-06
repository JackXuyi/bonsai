//! Evidence projection (no trace_steps.prompt, no tool result bodies).

use rusqlite::{params, Connection};

use crate::agent_tools::mask_secrets;

use super::select::{fold_chain, load_task_snap};

#[derive(Debug, Clone)]
pub struct Evidence {
    pub goal: String,
    pub reply_chars: usize,
    pub reply_looks_like_doc: bool,
    /// ≤200 字，提示词里标明禁止抄入技能。
    pub reply_excerpt: String,
    /// 全文只用于落盘前的重合校验，不进入提示词。
    pub reply_full: String,
    /// 同会话近期用户话（去重、截断），给模型当对话上下文；无工具时尤其重要。
    pub dialogue_lines: Vec<String>,
    pub tool_summaries: Vec<String>,
    pub observed_tools: Vec<String>,
}

fn looks_like_pii(s: &str) -> bool {
    let mut run = 0;
    for c in s.chars() {
        if c.is_ascii_digit() {
            run += 1;
            if run >= 11 {
                return true;
            }
        } else {
            run = 0;
        }
    }
    let lower = s.to_lowercase();
    lower.contains("sk-") || lower.contains("bearer ")
}

fn scrub(s: &str) -> Option<String> {
    let masked = mask_secrets(s);
    if looks_like_pii(&masked) {
        return None;
    }
    Some(masked)
}

fn shape_params(raw: &str) -> String {
    let mut lines = Vec::new();
    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let shaped = if t.contains("路径") || t.contains('/') || t.contains('\\') {
            "路径：{路径}".to_string()
        } else if t.contains("关键词") || t.contains("查询") || t.contains("query") {
            "查询：{查询}".to_string()
        } else {
            redact_digits(t)
        };
        if !lines.contains(&shaped) {
            lines.push(shaped);
        }
    }
    let joined = lines.join(" ");
    joined.chars().take(180).collect()
}

fn redact_digits(s: &str) -> String {
    let mut out = String::new();
    let mut run = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() {
            run.push(c);
            continue;
        }
        flush_digits(&mut out, &mut run);
        out.push(c);
    }
    flush_digits(&mut out, &mut run);
    out
}

fn flush_digits(out: &mut String, run: &mut String) {
    if run.len() >= 4 {
        out.push_str("{数字}");
    } else {
        out.push_str(run);
    }
    run.clear();
}

/// 白名单投影。只取 `task_ids` 的第一条（聚类胜者）。**绝不**读 `trace_steps.prompt` 或工具结果正文。
pub fn project_evidence(conn: &Connection, task_ids: &[String]) -> rusqlite::Result<Evidence> {
    let Some(tid) = task_ids.first() else {
        return Ok(empty());
    };
    let Some(snap) = load_task_snap(conn, tid)? else {
        return Ok(empty());
    };
    let goal = scrub(&snap.goal).unwrap_or_default();
    let reply_full = snap
        .final_reply
        .as_deref()
        .and_then(scrub)
        .unwrap_or_default();
    let reply_chars = reply_full.chars().count();
    let reply_looks_like_doc = reply_full.contains("##")
        || reply_full.contains("\n- ")
        || reply_chars > 280;
    let reply_excerpt: String = reply_full.chars().take(200).collect();

    let mut stmt = conn.prepare(
        "SELECT tool, action, COALESCE(params_summary,''), COALESCE(result_status, outcome, '')
         FROM tool_calls WHERE task_id = ?1 ORDER BY id ASC",
    )?;
    let rows = stmt.query_map(params![tid], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
        ))
    })?;
    let mut chain = Vec::new();
    let mut params_of: Vec<(String, String)> = Vec::new();
    for row in rows {
        let (tool, action, params_s, status) = row?;
        let fail = status.contains("fail")
            || status.contains("error")
            || status == "denied"
            || status == "timeout";
        if fail {
            continue;
        }
        let step = format!("{tool}:{action}");
        let leaf = super::select::leaf_of(&step);
        chain.push(step);
        params_of.push((leaf, params_s));
    }
    let folded = fold_chain(&chain);
    let mut tool_summaries = Vec::new();
    let mut observed_tools = Vec::new();
    let mut cursor = 0usize;
    for step in &folded {
        let params = params_of
            .get(cursor)
            .map(|(_, p)| p.as_str())
            .unwrap_or("");
        cursor += step.count;
        if !observed_tools.contains(&step.leaf) {
            observed_tools.push(step.leaf.clone());
        }
        let shaped = shape_params(params);
        let times = if step.count > 1 {
            format!("×{}", step.count)
        } else {
            String::new()
        };
        let line = if shaped.is_empty() {
            format!("{}{times}", step.leaf)
        } else {
            format!("{}{times} {shaped}", step.leaf)
        };
        if let Some(x) = scrub(&line) {
            tool_summaries.push(x);
        }
    }

    let mut dialogue_lines = Vec::new();
    for u in &snap.user_texts {
        let Some(clean) = scrub(u) else { continue };
        let line: String = clean.chars().take(120).collect();
        if line.trim().is_empty() {
            continue;
        }
        if line == goal {
            continue;
        }
        if !dialogue_lines.iter().any(|x| x == &line) {
            dialogue_lines.push(line);
        }
        if dialogue_lines.len() >= 4 {
            break;
        }
    }

    Ok(Evidence {
        goal,
        reply_chars,
        reply_looks_like_doc,
        reply_excerpt,
        reply_full,
        dialogue_lines,
        tool_summaries,
        observed_tools,
    })
}

fn empty() -> Evidence {
    Evidence {
        goal: String::new(),
        reply_chars: 0,
        reply_looks_like_doc: false,
        reply_excerpt: String::new(),
        reply_full: String::new(),
        dialogue_lines: Vec::new(),
        tool_summaries: Vec::new(),
        observed_tools: Vec::new(),
    }
}
