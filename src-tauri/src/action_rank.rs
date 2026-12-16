//! Phase 3 Autonomy · A4 — Action Candidate Ranking
//! （docs/zh/plan-autonomy-phase3/v1 §7；Personal Agent S3）。
//!
//! CandidateGen + Rank 与 Decision 分立：本模块不重定义打扰闸、不调工具。
//! Decision 仍只答「能不能开口」；Ranking 答「先做哪个」。

use rusqlite::Connection;
use serde::Serialize;

use crate::calendar::Reminder;
use crate::memory::db;

/// 需要开口的主动动作种类（静默 job 不进此枚举的 Speak 路径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    Remind,
    PredictVerify,
    DigestNudge,
    JobReport,
    AmbientChat,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionCandidate {
    pub id: String,
    pub kind: ActionKind,
    pub value: f32,
    pub interruption_cost: f32,
    pub dedupe_key: String,
    /// 生成层只读说明书；禁止含密钥。
    pub payload: serde_json::Value,
}

const SPOKEN_PREFIX: &str = "action_spoken:";

/// 价值 − 打扰 − 同日重复惩罚。
pub fn score(c: &ActionCandidate, already_spoken_keys: &[String]) -> f32 {
    let mut s = c.value - c.interruption_cost;
    if already_spoken_keys.iter().any(|k| k == &c.dedupe_key) {
        s -= 1.0;
    }
    s
}

/// 排序；低于阈值的丢弃。阈值默认 0。
pub fn rank(
    mut candidates: Vec<ActionCandidate>,
    already_spoken_keys: &[String],
) -> Vec<ActionCandidate> {
    candidates.retain(|c| score(c, already_spoken_keys) > 0.0);
    candidates.sort_by(|a, b| {
        score(b, already_spoken_keys)
            .partial_cmp(&score(a, already_spoken_keys))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    // 同 dedupe_key 只留最高分
    let mut seen = std::collections::HashSet::new();
    candidates.retain(|c| seen.insert(c.dedupe_key.clone()));
    candidates
}

/// 会前提醒候选（权威仍在 `calendar::peek` / `tick`；此处只产说明书）。
pub fn generate_remind(r: &Reminder) -> ActionCandidate {
    let key = format!("remind:{}:{}", r.external_id, r.start_at);
    ActionCandidate {
        id: key.clone(),
        kind: ActionKind::Remind,
        value: 0.95,
        interruption_cost: 0.15,
        dedupe_key: key,
        payload: serde_json::json!({
            "title": r.title,
            "minutesLeft": r.minutes_left,
            "startAt": r.start_at,
            "externalId": r.external_id,
            "calendarName": r.calendar_name,
        }),
    }
}

/// 日报催办：settings 里已有 `daily_digest:日`，或明日议程非空。
pub fn generate_digest(conn: &Connection, local_date: &str) -> Vec<ActionCandidate> {
    let mut out = Vec::new();
    let digest_key = format!("daily_digest:{local_date}");
    if let Ok(Some(md)) = db::get_setting(conn, &digest_key) {
        let trimmed = md.trim();
        if !trimmed.is_empty() && !trimmed.contains("没有记录到任何活动") {
            let preview: String = trimmed.chars().take(100).collect();
            let key = format!("digest:{local_date}");
            out.push(ActionCandidate {
                id: key.clone(),
                kind: ActionKind::DigestNudge,
                value: 0.8,
                interruption_cost: 0.25,
                dedupe_key: key,
                payload: serde_json::json!({
                    "date": local_date,
                    "preview": preview,
                    "source": "daily_digest",
                }),
            });
        }
    }

    if crate::calendar::is_enabled(conn) {
        if let Ok(day) = chrono::NaiveDate::parse_from_str(local_date, "%Y-%m-%d") {
            let tomorrow = day + chrono::Duration::days(1);
            if let Ok(items) = crate::calendar::agenda_for_day(conn, tomorrow) {
                if !items.is_empty() {
                    let key = format!("digest:tomorrow:{}", tomorrow.format("%Y-%m-%d"));
                    let titles: Vec<String> = items
                        .iter()
                        .take(3)
                        .map(|e| e.title.clone())
                        .collect();
                    out.push(ActionCandidate {
                        id: key.clone(),
                        kind: ActionKind::DigestNudge,
                        value: 0.72,
                        interruption_cost: 0.22,
                        dedupe_key: key,
                        payload: serde_json::json!({
                            "date": tomorrow.format("%Y-%m-%d").to_string(),
                            "count": items.len(),
                            "titles": titles,
                            "source": "tomorrow_agenda",
                        }),
                    });
                }
            }
        }
    }
    out
}

/// 今日观察驱动的轻量候选（AmbientChat）。S3：价值低于 Remind / Digest。
pub fn generate_ambient(observations: &str, local_date: &str) -> Vec<ActionCandidate> {
    if observations.is_empty() || observations.contains("还没有记录") {
        return Vec::new();
    }
    vec![ActionCandidate {
        id: format!("ambient:{local_date}"),
        kind: ActionKind::AmbientChat,
        value: 0.4,
        interruption_cost: 0.22,
        dedupe_key: format!("ambient:{local_date}"),
        payload: serde_json::json!({ "observations": observations }),
    }]
}

/// 本 tick 全部候选（Remind ∪ Digest ∪ Ambient）。
pub fn collect_candidates(
    conn: &Connection,
    now: chrono::DateTime<chrono::Local>,
    observations: &str,
) -> Vec<ActionCandidate> {
    let day = now.format("%Y-%m-%d").to_string();
    let mut cands = Vec::new();
    if let Some(r) = crate::calendar::peek_reminder(conn, now) {
        cands.push(generate_remind(&r));
    }
    cands.extend(generate_digest(conn, &day));
    cands.extend(generate_ambient(observations, &day));
    cands
}

/// 选出本 tick 唯一候选（D6：第一名被 Silent 时本 tick 不降级强行说）。
pub fn pick_top(
    candidates: Vec<ActionCandidate>,
    already_spoken_keys: &[String],
) -> Option<ActionCandidate> {
    rank(candidates, already_spoken_keys).into_iter().next()
}

pub fn spoken_setting_key(dedupe_key: &str) -> String {
    format!("{SPOKEN_PREFIX}{dedupe_key}")
}

pub fn is_spoken(conn: &Connection, dedupe_key: &str) -> bool {
    matches!(
        db::get_setting(conn, &spoken_setting_key(dedupe_key)),
        Ok(Some(v)) if v == "1"
    )
}

pub fn mark_spoken(conn: &Connection, dedupe_key: &str) -> rusqlite::Result<()> {
    db::set_setting(conn, &spoken_setting_key(dedupe_key), "1")
}

/// 从候选集抽出已开口 key（供 rank 惩罚）。
pub fn spoken_keys_for(conn: &Connection, candidates: &[ActionCandidate]) -> Vec<String> {
    candidates
        .iter()
        .filter(|c| is_spoken(conn, &c.dedupe_key))
        .map(|c| c.dedupe_key.clone())
        .collect()
}

/// Digest 催办人话（无 LLM）。
pub fn digest_speak_line(payload: &serde_json::Value) -> String {
    let source = payload
        .get("source")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    match source {
        "daily_digest" => {
            let preview = payload
                .get("preview")
                .and_then(|v| v.as_str())
                .unwrap_or("今天的日报好了");
            let short: String = preview.chars().take(60).collect();
            format!("今天的日报好了：{short}")
        }
        "tomorrow_agenda" => {
            let count = payload.get("count").and_then(|v| v.as_u64()).unwrap_or(0);
            let titles = payload
                .get("titles")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|t| t.as_str())
                        .take(2)
                        .collect::<Vec<_>>()
                        .join("、")
                })
                .unwrap_or_default();
            if titles.is_empty() {
                format!("明天有 {count} 场安排，要不要一起过一遍？")
            } else {
                format!("明天有 {count} 场（{titles}…），要不要一起过一遍？")
            }
        }
        _ => "有点事想跟你对一下。".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(id: &str, value: f32, cost: f32, key: &str) -> ActionCandidate {
        ActionCandidate {
            id: id.into(),
            kind: ActionKind::AmbientChat,
            value,
            interruption_cost: cost,
            dedupe_key: key.into(),
            payload: serde_json::json!({}),
        }
    }

    #[test]
    fn rank_orders_by_net_value() {
        let ranked = rank(vec![c("a", 0.9, 0.8, "a"), c("b", 0.7, 0.1, "b")], &[]);
        assert_eq!(ranked[0].id, "b");
    }

    #[test]
    fn below_threshold_dropped() {
        assert!(rank(vec![c("x", 0.2, 0.3, "x")], &[]).is_empty());
    }

    #[test]
    fn dedupe_penalty_and_unique_key() {
        let ranked = rank(
            vec![c("a1", 0.9, 0.1, "same"), c("a2", 0.8, 0.1, "same")],
            &[],
        );
        assert_eq!(ranked.len(), 1);
        let penalized = rank(vec![c("a", 0.6, 0.1, "k")], &["k".into()]);
        assert!(penalized.is_empty());
    }

    #[test]
    fn ambient_empty_when_no_obs() {
        assert!(generate_ambient("今天还没有记录到什么动静", "2026-11-24").is_empty());
        assert!(!generate_ambient("剪贴板出现 2 条新内容", "2026-11-24").is_empty());
    }

    #[test]
    fn remind_beats_ambient() {
        let remind = ActionCandidate {
            id: "r".into(),
            kind: ActionKind::Remind,
            value: 0.95,
            interruption_cost: 0.15,
            dedupe_key: "remind:x".into(),
            payload: serde_json::json!({}),
        };
        let ambient = generate_ambient("剪贴板出现 2 条新内容", "2026-12-16").remove(0);
        let top = pick_top(vec![ambient, remind], &[]).unwrap();
        assert_eq!(top.kind, ActionKind::Remind);
    }

    #[test]
    fn digest_line_from_agenda() {
        let line = digest_speak_line(&serde_json::json!({
            "source": "tomorrow_agenda",
            "count": 2,
            "titles": ["评审", "同步"],
        }));
        assert!(line.contains("2"));
        assert!(line.contains("评审"));
    }
}
