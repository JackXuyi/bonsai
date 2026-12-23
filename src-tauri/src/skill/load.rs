//! skill 目录与按需 `skill_load`（plan-agent-seams D7）。
//!
//! 系统提示只放摘要。正文经工具结果进入，每轮最多 [`SIMULTANEOUS_SKILLS`] 份。

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use rusqlite::Connection;

use crate::agent_tools::{ToolAccess, ToolCall, ToolDescriptor, ToolKind, ToolOutput};
use crate::memory::db;
use crate::skill_pin::packs_for_turn;

use super::{is_engine_pack, SkillPack, SIMULTANEOUS_SKILLS};

pub const CATALOG_MAX: usize = 24;
pub const TOOL_NAME: &str = "skill_load";

pub struct PreparedSkills {
    pub catalog: Vec<SkillPack>,
    pub pinned: Vec<SkillPack>,
}

pub fn prepare_turn(conn: &Connection, root: &Path, pinned_ids: &[String]) -> PreparedSkills {
    let enabled = crate::skill::enabled_ids(db::get_setting(conn, "skill_enabled").ok().flatten());
    // 目录最多 24 条摘要；`/` pin 不收窄目录，只决定引擎预调 `skill_load` 的包。
    let mut catalog = packs_for_turn(root, &enabled, &[]);
    let pinned = if pinned_ids.is_empty() {
        Vec::new()
    } else {
        packs_for_turn(root, &enabled, pinned_ids)
    };
    for pack in &pinned {
        if !catalog.iter().any(|p| p.id == pack.id) {
            catalog.push(pack.clone());
        }
    }
    catalog.retain(|p| !is_engine_pack(&p.id));
    catalog.truncate(CATALOG_MAX);
    PreparedSkills { catalog, pinned }
}

pub fn descriptors(packs: &[SkillPack]) -> Vec<ToolDescriptor> {
    let mut out: Vec<ToolDescriptor> = packs
        .iter()
        .take(CATALOG_MAX)
        .map(|p| ToolDescriptor {
            name: p.name.clone(),
            summary: p.description.clone(),
            detail: p.description.clone(),
            kind: ToolKind::Skill,
            remote: false,
            access: ToolAccess::Read,
        })
        .collect();
    if !out.is_empty() {
        out.push(ToolDescriptor {
            name: TOOL_NAME.into(),
            summary: "按名称加载技能正文（只读；技能名不是可执行工具；每轮最多 2 份）".into(),
            detail: r#"{"type":"object","properties":{"name":{"type":"string","description":"技能名称或 id"},"offset":{"type":"integer","description":"可选，长正文按字符续读"},"max_chars":{"type":"integer","description":"可选，本段最多字符（默认 2000，上限 2400）"}},"required":["name"]}"#.into(),
            kind: ToolKind::Builtin,
            remote: false,
            access: ToolAccess::Read,
        });
    }
    out
}

pub fn execute(
    packs: &[SkillPack],
    loads: &AtomicUsize,
    call: &ToolCall,
) -> Result<ToolOutput, String> {
    if call.name != TOOL_NAME {
        return Err("unsupported".into());
    }
    let name = call
        .args
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if name.is_empty() {
        return Err("skill_bad_name".into());
    }
    let pack = packs.iter().find(|p| p.id == name || p.name == name);
    let Some(pack) = pack else {
        return Err("skill_not_found".into());
    };
    if is_engine_pack(&pack.id) {
        return Err("skill_reserved".into());
    }
    let prev = loads.fetch_add(1, Ordering::SeqCst);
    if prev >= SIMULTANEOUS_SKILLS {
        loads.fetch_sub(1, Ordering::SeqCst);
        return Err("skill_budget".into());
    }
    let mut body = pack.body.clone();
    for (file, content) in &pack.refs {
        body.push_str("\n\n---\n");
        body.push_str(file);
        body.push('\n');
        body.push_str(content);
    }
    Ok(ToolOutput {
        display: Vec::new(),
        summary: body.clone(),
        full: body,
        images: Vec::new(),
    })
}

pub fn preload_args(pack: &SkillPack) -> serde_json::Value {
    serde_json::json!({ "name": pack.id })
}
