//! 内置 skill 落盘种子（总结引擎包 + 任务交付个人包）。
//!
//! 只种一次：用户改过/删掉后尊重现状，不再复活。

use std::path::Path;

use rusqlite::Connection;

use crate::memory::db;

/// 总结引擎包（plan-summary-skill）：不进通用 skill 段。
pub const ENGINE_PACK_IDS: &[&str] = &["daily-summary", "weekly-summary"];

/// 任务交付预置包（plan-task-delivery M4）：普通 skill，可 `/` pin / 启停。
pub const DELIVERY_PACK_IDS: &[&str] = &["personal-notes", "file-triage", "weekly-review"];

const ENGINE_BODIES: &[(&str, &str)] = &[
    (
        "daily-summary",
        include_str!("../../resources/skills/daily-summary/SKILL.md"),
    ),
    (
        "weekly-summary",
        include_str!("../../resources/skills/weekly-summary/SKILL.md"),
    ),
];

const DELIVERY_BODIES: &[(&str, &str)] = &[
    (
        "personal-notes",
        include_str!("../../resources/skills/personal-notes/SKILL.md"),
    ),
    (
        "file-triage",
        include_str!("../../resources/skills/file-triage/SKILL.md"),
    ),
    (
        "weekly-review",
        include_str!("../../resources/skills/weekly-review/SKILL.md"),
    ),
];

pub fn is_engine_pack(id: &str) -> bool {
    ENGINE_PACK_IDS.contains(&id)
}

/// 编译进二进制的引擎包正文（去 frontmatter），盘上缺失时回落用。
pub fn builtin_body(id: &str) -> Option<String> {
    ENGINE_BODIES
        .iter()
        .find(|(pid, _)| *pid == id)
        .and_then(|(_, text)| super::parse_frontmatter(text).ok())
        .map(|(_, _, _, body)| body.trim().to_string())
}

fn seed_packs(root: &Path, packs: &[(&str, &str)]) -> std::io::Result<Vec<String>> {
    let mut created = Vec::new();
    for (id, body) in packs {
        let dir = root.join(id);
        let path = dir.join("SKILL.md");
        if path.is_file() {
            continue;
        }
        std::fs::create_dir_all(&dir)?;
        std::fs::write(&path, body)?;
        created.push((*id).to_string());
    }
    Ok(created)
}

/// 写入引擎包（若不存在）。
pub fn seed_builtin_packs(root: &Path) -> std::io::Result<Vec<String>> {
    seed_packs(root, ENGINE_BODIES)
}

/// 写入任务交付个人包（若不存在）。
pub fn seed_delivery_packs(root: &Path) -> std::io::Result<Vec<String>> {
    seed_packs(root, DELIVERY_BODIES)
}

/// 首次交付种子时，把预置 id 并入 `skill_enabled`（已有项保留，不覆盖用户关掉的语义——
/// 仅在本 flag 未置位时调用一次，之后用户可自由关）。
fn enable_delivery_defaults(conn: &Connection) -> Result<(), String> {
    let mut ids = super::enabled_ids(db::get_setting(conn, "skill_enabled").ok().flatten());
    let mut changed = false;
    for id in DELIVERY_PACK_IDS {
        if !ids.iter().any(|x| x == id) {
            ids.push((*id).to_string());
            changed = true;
        }
    }
    if !changed {
        return Ok(());
    }
    let json = serde_json::to_string(&ids).map_err(|e| e.to_string())?;
    db::set_setting(conn, "skill_enabled", &json).map_err(|e| e.to_string())
}

/// 启动时幂等种子：总结包 + 交付包各用独立 settings 旗标，只种一次。
pub fn seed_on_startup(conn: &Connection, skills_dir: &Path) {
    if db::get_setting(conn, "summary_skills_seeded")
        .ok()
        .flatten()
        .is_none()
    {
        match seed_builtin_packs(skills_dir) {
            Ok(created) => {
                log::info!("summary skills seeded: {created:?}");
                let _ = db::set_setting(conn, "summary_skills_seeded", "1");
            }
            Err(e) => log::warn!("summary skills seed failed: {e}"),
        }
    }

    if db::get_setting(conn, "task_delivery_skills_seeded")
        .ok()
        .flatten()
        .is_none()
    {
        match seed_delivery_packs(skills_dir) {
            Ok(created) => {
                log::info!("task-delivery skills seeded: {created:?}");
                if let Err(e) = enable_delivery_defaults(conn) {
                    log::warn!("task-delivery skill_enabled merge failed: {e}");
                }
                let _ = db::set_setting(conn, "task_delivery_skills_seeded", "1");
            }
            Err(e) => log::warn!("task-delivery skills seed failed: {e}"),
        }
    }
}

/// 单测用：编译进二进制的引擎正文表。
#[cfg(test)]
pub(super) fn engine_bodies_for_test() -> &'static [(&'static str, &'static str)] {
    ENGINE_BODIES
}

/// 单测用：交付正文表。
#[cfg(test)]
pub(super) fn delivery_bodies_for_test() -> &'static [(&'static str, &'static str)] {
    DELIVERY_BODIES
}
