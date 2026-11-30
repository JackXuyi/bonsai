//! L5 — Generation layer: anti-sycophancy filter (report §5.3 — "having a
//! personality" cannot rely on model conscience; it must be enforced by
//! product mechanics).
//!
//! Mechanical filters detect stance; UI surfaces marks (W1). Disagreement
//! Budget is counted honestly in settings (`disagreement_turns_without`).
//! Silent full-text rewrite is intentionally NOT done here (roadmap D1).

use rusqlite::Connection;
use serde::Serialize;

use crate::memory::db;

/// Settings key: consecutive model turns without substantive (explicit) push-back.
pub const SETTING_TURNS_WITHOUT_DISAGREEMENT: &str = "disagreement_turns_without";

/// Openers detected as unconditional affirmation — intercepted and rewritten.
pub const UNCONDITIONAL_AFFIRMATIONS: &[&str] = &[
    "太棒了",
    "绝妙的想法",
    "太完美了",
    "说得真好",
    "Great!",
    "Great idea!",
    "Brilliant!",
    "Brilliant idea",
    "Perfect!",
    "What a fantastic idea!",
];

/// Hedged-disagreement forms — banned: they are performance, not disagreement.
pub const HEDGED_DISAGREEMENTS: &[&str] = &[
    "虽然很有道理，但",
    "虽然你说得对，不过",
    "你说的也有道理，但是",
    "That's a fair point, but",
    "While that's true, maybe consider",
];

/// Explicit disagreement openers (plan-relationship.md §3.6). Used ONLY as
/// relationship evidence — never as an interceptor: the vocabulary of
/// "I don't buy it" is far too wide to police, and a false positive would
/// penalize a perfectly good reply.
pub const EXPLICIT_DISAGREEMENTS: &[&str] = &[
    "我不同意",
    "我不这么看",
    "我反对",
    "这么说有问题",
    "这个判断不对",
    "我不同意这个说法",
    "I disagree",
    "I don't think so",
];

#[derive(Debug, Serialize)]
pub struct FilterReport {
    /// Opened with unconditional affirmation → must be rewritten.
    pub unconditional_affirmation: bool,
    /// Disagreement exists but is hedged → must be made specific.
    pub hedged_disagreement: bool,
    /// An explicit, unhedged disagreement — the relationship line's only
    /// qualitative evidence (plan-relationship.md §3.2).
    pub explicit_disagreement: bool,
}

impl Default for FilterReport {
    fn default() -> Self {
        Self {
            unconditional_affirmation: false,
            hedged_disagreement: false,
            explicit_disagreement: false,
        }
    }
}

pub fn filter(text: &str) -> FilterReport {
    let lower = text.to_lowercase();
    FilterReport {
        unconditional_affirmation: UNCONDITIONAL_AFFIRMATIONS
            .iter()
            .any(|p| lower.contains(&p.to_lowercase())),
        hedged_disagreement: HEDGED_DISAGREEMENTS
            .iter()
            .any(|p| lower.contains(&p.to_lowercase())),
        explicit_disagreement: EXPLICIT_DISAGREEMENTS
            .iter()
            .any(|p| lower.contains(&p.to_lowercase())),
    }
}

/// Read-only disagreement budget status for persona snapshot / settings.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DisagreementBudgetStatus {
    /// Consecutive model turns without `explicit_disagreement`.
    pub turns_without: u32,
    /// Policy window from persona.json (`per_turns`).
    pub per_turns: u32,
    /// `turns_without >= per_turns`.
    pub overdue: bool,
}

/// Load current budget counters (defaults to 0 / given `per_turns`).
pub fn disagreement_budget_status(
    conn: &Connection,
    per_turns: u32,
) -> rusqlite::Result<DisagreementBudgetStatus> {
    let turns_without = db::get_setting(conn, SETTING_TURNS_WITHOUT_DISAGREEMENT)?
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    let per = per_turns.max(1);
    Ok(DisagreementBudgetStatus {
        turns_without,
        per_turns: per,
        overdue: turns_without >= per,
    })
}

/// After a model turn: reset on explicit push-back, else increment.
/// Hedged / affirmation do **not** count as substantive disagreement.
pub fn record_disagreement_budget(
    conn: &Connection,
    filter: &FilterReport,
    per_turns: u32,
) -> rusqlite::Result<DisagreementBudgetStatus> {
    let next = if filter.explicit_disagreement {
        0u32
    } else {
        let prev = db::get_setting(conn, SETTING_TURNS_WITHOUT_DISAGREEMENT)?
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        prev.saturating_add(1)
    };
    db::set_setting(conn, SETTING_TURNS_WITHOUT_DISAGREEMENT, &next.to_string())?;
    let per = per_turns.max(1);
    Ok(DisagreementBudgetStatus {
        turns_without: next,
        per_turns: per,
        overdue: next >= per,
    })
}

#[tauri::command]
pub fn scaffold_reply(user_text: String) -> FilterReport {
    // Scaffold: runs the mechanical filter over user text to demonstrate the
    // pipeline shape. Real generation injects the persona card and calls the
    // local LLM, then this filter applies to the draft before it ships.
    filter(&user_text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_unconditional_affirmation() {
        assert!(filter("太棒了，就这么干！").unconditional_affirmation);
        assert!(filter("Brilliant idea, let's do it").unconditional_affirmation);
        assert!(
            !filter("I disagree with your second point, because the data shows X.")
                .unconditional_affirmation
        );
    }

    #[test]
    fn flags_hedged_disagreement() {
        assert!(filter("虽然很有道理，但也可以考虑……").hedged_disagreement);
        assert!(!filter("我不同意第二点，理由是数据里 X 与 Y 矛盾。").hedged_disagreement);
    }

    #[test]
    fn flags_explicit_disagreement() {
        assert!(filter("我不同意第二点，理由是数据矛盾。").explicit_disagreement);
        assert!(filter("I disagree with that framing.").explicit_disagreement);
        assert!(!filter("虽然很有道理，但也可以考虑……").explicit_disagreement);
    }

    #[test]
    fn disagreement_budget_resets_on_explicit_only() {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        crate::memory::db::init_schema_for_test(&conn).unwrap();
        let hedged = FilterReport {
            hedged_disagreement: true,
            ..FilterReport::default()
        };
        let s = record_disagreement_budget(&conn, &hedged, 5).unwrap();
        assert_eq!(s.turns_without, 1);
        assert!(!s.overdue);

        let plain = FilterReport::default();
        let s = record_disagreement_budget(&conn, &plain, 5).unwrap();
        assert_eq!(s.turns_without, 2);

        let explicit = FilterReport {
            explicit_disagreement: true,
            ..FilterReport::default()
        };
        let s = record_disagreement_budget(&conn, &explicit, 5).unwrap();
        assert_eq!(s.turns_without, 0);
        assert!(!s.overdue);

        for _ in 0..5 {
            record_disagreement_budget(&conn, &plain, 5).unwrap();
        }
        let s = disagreement_budget_status(&conn, 5).unwrap();
        assert_eq!(s.turns_without, 5);
        assert!(s.overdue);
    }
}
