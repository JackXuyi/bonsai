//! Day / week window resolution for summary collection.
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, TimeZone, Utc};

use super::SummaryKind;


/// Closed local-time span, `[start 00:00, now)`. The ISO pair feeds the
/// event tables, the day pair feeds the day-keyed ones (predictions,
/// relationship_progress) — both always describe the same span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub start_iso: String,
    pub end_iso: String,
}

impl Window {
    pub fn days(&self) -> i64 {
        (self.end - self.start).num_days() + 1
    }

    pub fn start_day(&self) -> String {
        self.start.format("%Y-%m-%d").to_string()
    }

    pub fn end_day(&self) -> String {
        self.end.format("%Y-%m-%d").to_string()
    }

    /// "11-17 ~ 11-22" — short on purpose, it lands inside a chat bubble.
    pub fn describe(&self) -> String {
        if self.start == self.end {
            self.end.format("%m-%d").to_string()
        } else {
            format!(
                "{} ~ {}",
                self.start.format("%m-%d"),
                self.end.format("%m-%d")
            )
        }
    }
}

/// Local midnight → RFC3339 UTC, matching how every event row is stamped.
fn midnight_iso(day: NaiveDate) -> String {
    let at = day.and_hms_opt(0, 0, 0).unwrap_or_default();
    Local
        .from_local_datetime(&at)
        .earliest()
        .map(|t| t.with_timezone(&Utc).to_rfc3339())
        // A skipped local midnight (DST spring-forward) must not panic —
        // fall back to the previous instant, which is inside the day anyway.
        .unwrap_or_else(|| (Utc.from_utc_datetime(&at) - Duration::hours(1)).to_rfc3339())
}

/// Daily = today so far; weekly = this ISO week's Monday so far. "This week"
/// rather than "last 7 days": a weekly summary that silently covers 上周三
/// would be wrong about what the user meant by 周.
pub fn window(kind: SummaryKind, now: DateTime<Local>) -> Window {
    let today = now.date_naive();
    let start = match kind {
        SummaryKind::Daily => today,
        SummaryKind::Weekly => {
            today - Duration::days(today.weekday().num_days_from_monday() as i64)
        }
    };
    Window {
        start,
        end: today,
        start_iso: midnight_iso(start),
        end_iso: now.with_timezone(&Utc).to_rfc3339(),
    }
}

/// 具体日期优先（plan-summary-skill 真机反馈：`生成 20 日的日报` 之前被
/// 当成今天开窗，素材全错）。复用 memory_search 的日期解析——那里已经
/// 处理了昨天/前天/周X/N天前/M月D日/裸D日（超当月回上月）/整周短语。
/// 命中即按那个日期开窗；没命中回落到今天/本周默认窗口。
pub fn resolve_window(text: &str, kind: SummaryKind, now: DateTime<Local>) -> Window {
    let today = now.date_naive();
    if let Some((start, end_excl, _phrase)) = crate::memory_search::parse_window(text, today) {
        let end = end_excl.pred_opt().unwrap_or(start);
        // 上限语义：窗口碰到今天 → 截到 now（与默认窗口一致）；纯过去窗口
        // → 当天末尾（次日零点），不偷跑后面几天的事件。
        let end_iso = if end >= today {
            now.with_timezone(&Utc).to_rfc3339()
        } else {
            midnight_iso(end.succ_opt().unwrap_or(end))
        };
        return Window {
            start,
            end,
            start_iso: midnight_iso(start),
            end_iso,
        };
    }
    window(kind, now)
}
