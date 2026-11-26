//! Per-turn skill pin (plan-skill-slash): Composer `/` → `pinned_skill_ids`.
//!
//! Authority lives here — frontend chips are UX only. When `pinned` is
//! non-empty the turn loads **only** those packs (exclusive), capped at
//! `SIMULTANEOUS_SKILLS`, order preserved. Empty pin keeps the enabled-list
//! path used by `build_agent_kit`.

use std::path::Path;

use crate::skill::{
    check_skill_id, is_engine_pack, load_skill, scan_skills, SkillPack, SIMULTANEOUS_SKILLS,
};

/// Resolve skill packs for one dialogue turn.
///
/// - `pinned` non-empty → exclusive one-shot load (need not be in `enabled`).
/// - otherwise → enabled ∩ scan, excluding engine packs (legacy behaviour).
pub fn packs_for_turn(root: &Path, enabled: &[String], pinned: &[String]) -> Vec<SkillPack> {
    if !pinned.is_empty() {
        return packs_from_pins(root, pinned);
    }
    if enabled.is_empty() {
        return Vec::new();
    }
    scan_skills(root)
        .into_iter()
        .filter_map(|r| r.ok())
        .filter(|p| enabled.iter().any(|id| id == &p.id))
        .filter(|p| !is_engine_pack(&p.id))
        .collect()
}

fn packs_from_pins(root: &Path, pinned: &[String]) -> Vec<SkillPack> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for raw in pinned {
        if out.len() >= SIMULTANEOUS_SKILLS {
            break;
        }
        let id = raw.trim();
        if id.is_empty() || !seen.insert(id.to_string()) {
            continue;
        }
        if check_skill_id(id).is_err() || is_engine_pack(id) {
            continue;
        }
        match load_skill(&root.join(id)) {
            Ok(pack) => out.push(pack),
            Err(_) => continue,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn tmp_root(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("bonsai-skill-pin-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_pack(root: &Path, id: &str, name: &str) {
        let dir = root.join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("SKILL.md"),
            format!("---\nname: {name}\ndescription: d\n---\n{name} 的正文\n"),
        )
        .unwrap();
    }

    #[test]
    fn pinned_exclusive_preserves_order_and_caps() {
        let root = tmp_root("pin-order");
        write_pack(&root, "alpha", "技能A");
        write_pack(&root, "bravo", "技能B");
        write_pack(&root, "charlie", "技能C");
        let enabled = vec!["alpha".into(), "charlie".into()];
        let pinned = vec!["bravo".into(), "charlie".into(), "alpha".into()];
        let packs = packs_for_turn(&root, &enabled, &pinned);
        let ids: Vec<_> = packs.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, vec!["bravo", "charlie"], "cap 2, pin order, no alpha");
    }

    #[test]
    fn pinned_skips_engine_invalid_and_missing() {
        let root = tmp_root("pin-skip");
        write_pack(&root, "ok-pack", "可用");
        // engine id even if on disk must not enter generic section
        write_pack(
            &root,
            "daily-summary",
            "日总结",
        );
        let pinned = vec![
            "daily-summary".into(),
            "../escape".into(),
            "no-such".into(),
            "ok-pack".into(),
            "ok-pack".into(), // dedupe
        ];
        let packs = packs_for_turn(&root, &[], &pinned);
        assert_eq!(packs.len(), 1);
        assert_eq!(packs[0].id, "ok-pack");
    }

    #[test]
    fn empty_pin_uses_enabled_scan() {
        let root = tmp_root("pin-enabled");
        write_pack(&root, "alpha", "A");
        write_pack(&root, "bravo", "B");
        let enabled = vec!["bravo".into()];
        let packs = packs_for_turn(&root, &enabled, &[]);
        assert_eq!(packs.len(), 1);
        assert_eq!(packs[0].id, "bravo");
    }

    #[test]
    fn none_like_empty_pin_with_no_enabled() {
        let root = tmp_root("pin-none");
        write_pack(&root, "alpha", "A");
        assert!(packs_for_turn(&root, &[], &[]).is_empty());
    }
}
