use std::time::Duration;

use chrono::{DateTime, Local, Utc};
use serde::Serialize;

use crate::memory::db;

// ---------------------------------------------------------------- constants

/// Cache freshness. The reminder loop ticks every 60s but only hits EventKit
/// when this expires.
pub const CACHE_TTL_SECS: i64 = 300;
/// Reminder lead time (plan §3.6: target −10 min, tolerance ±2).
pub const LEAD_MINUTES: i64 = 10;
pub const WINDOW_SLACK_MINUTES: i64 = 2;
/// Hard cap per day: past three, a reminder becomes a notification centre.
pub const DAILY_REMIND_LIMIT: usize = 3;
/// Two meetings back to back must not produce two bubbles in a row.
pub const MIN_GAP_MINUTES: i64 = 10;
/// Quiet hours (persona: 深夜话变少).
pub const QUIET_START_HOUR: u32 = 22;
pub const QUIET_END_HOUR: u32 = 8;
/// How long the permission dialog may sit unanswered before we give the
/// command thread back (a blocked command thread would freeze the app).
pub const REQUEST_TIMEOUT_SECS: u64 = 60;
/// Calendar poll cadence (same shape as the form-line loop).
pub const POLL_SECS: u64 = 60;

pub const SETTING_ENABLED: &str = "tools.calendar.enabled";
pub const SETTING_REMIND: &str = "tools.calendar.remind";
pub const SETTING_MUTED_DATE: &str = "tools.calendar.muted_date";
/// 允许 `calendar_create`（默认关；须同时 enabled）。
pub const SETTING_WRITE: &str = "tools.calendar.write";

// ---------------------------------------------------------------- types

/// The five states macOS 14 reports. `Full` is the only readable one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CalendarAccess {
    NotDetermined,
    Restricted,
    Denied,
    WriteOnly,
    Full,
}

impl CalendarAccess {
    pub fn as_str(&self) -> &'static str {
        match self {
            CalendarAccess::NotDetermined => "not_determined",
            CalendarAccess::Restricted => "restricted",
            CalendarAccess::Denied => "denied",
            CalendarAccess::WriteOnly => "write_only",
            CalendarAccess::Full => "full",
        }
    }

    /// Only full access can read events. `WriteOnly` is NOT enough — this
    /// single line is the difference between working and silently empty.
    pub fn can_read(&self) -> bool {
        matches!(self, CalendarAccess::Full)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum CalendarError {
    Access(CalendarAccess),
    Unavailable(String),
    Timeout,
    /// EventKit / Mock 写入失败（不含权限；权限走 Access）。
    SaveFailed(String),
}

impl CalendarError {
    /// Stable string codes for the frontend (it switches on these).
    pub fn code(&self) -> &'static str {
        match self {
            CalendarError::Access(CalendarAccess::Denied) => "calendar_denied",
            CalendarError::Access(CalendarAccess::Restricted) => "calendar_restricted",
            CalendarError::Access(CalendarAccess::WriteOnly) => "calendar_write_only",
            CalendarError::Access(CalendarAccess::NotDetermined) => "calendar_not_determined",
            CalendarError::Access(CalendarAccess::Full) => "calendar_unavailable",
            CalendarError::Unavailable(_) => "calendar_unavailable",
            CalendarError::Timeout => "calendar_timeout",
            CalendarError::SaveFailed(_) => "calendar_save_failed",
        }
    }
}

/// 创建日程入参（墙钟已换算为 UTC）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewEvent {
    pub title: String,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub all_day: bool,
}

/// One occurrence, as the rest of the app sees it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EventItem {
    pub external_id: String,
    pub start_at: String,
    pub end_at: String,
    pub title: String,
    pub calendar_name: Option<String>,
    pub all_day: bool,
    pub attendee_count: i64,
    pub declined: bool,
    pub canceled: bool,
    pub availability: Option<String>,
    pub reminded: bool,
}

impl EventItem {
    pub fn from_row(r: &db::CalendarRow) -> Self {
        EventItem {
            external_id: r.external_id.clone(),
            start_at: r.start_at.clone(),
            end_at: r.end_at.clone(),
            title: r.title.clone(),
            calendar_name: r.calendar_name.clone(),
            all_day: r.all_day,
            attendee_count: r.attendee_count,
            declined: r.declined,
            canceled: r.canceled,
            availability: r.availability.clone(),
            reminded: r.reminded_at.is_some(),
        }
    }

    pub fn start_local(&self) -> Option<DateTime<Local>> {
        DateTime::parse_from_rfc3339(&self.start_at)
            .ok()
            .map(|t| t.with_timezone(&Local))
    }

    /// A meeting is something with another human in it. Solo blocks
    /// ("专注时间", "写周报") must never silence the companion — that is
    /// exactly when it should be allowed to talk (plan §3.7).
    pub fn is_meeting(&self) -> bool {
        self.attendee_count >= 2 && !self.declined && !self.canceled
    }
}

/// 「下一场」的唯一定义：开始时间可解析且不早于 `now`。
/// `tools::answer` 的中文回复与对话卡片的 `calendar_next` 投影共用这一份。
pub fn next_event<'a>(items: &'a [EventItem], now: DateTime<Local>) -> Option<&'a EventItem> {
    let now_utc = now.with_timezone(&Utc);
    items.iter().find(|e| {
        e.start_local()
            .map(|s| s.with_timezone(&Utc) >= now_utc)
            .unwrap_or(false)
    })
}

/// 日历权威源。读需要 Full；写（create）同样要求 Full（WriteOnly 拒绝，见 S1 D4）。
pub trait CalendarSource: Send + Sync {
    fn access(&self) -> CalendarAccess;
    /// Ask the system (or, in tests, pretend to). Must not block forever.
    fn request_access(&self, timeout: Duration) -> Result<CalendarAccess, CalendarError>;
    fn events_between(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<EventItem>, CalendarError>;
    /// 创建一场事件；成功返回 external_id。默认不可用（非 mac / 未实现）。
    fn create_event(&self, _event: &NewEvent) -> Result<String, CalendarError> {
        Err(CalendarError::Unavailable("calendar create unsupported".into()))
    }
}
