use std::sync::Mutex;
use std::time::Duration;

use chrono::{DateTime, Utc};

use super::types::{CalendarAccess, CalendarError, CalendarSource, EventItem};

// ---------------------------------------------------------------- mock

/// Test / non-macOS / unsupported fallback source. Uses the same code path
/// as the real one so the permission ladder is exercised in CI.
pub struct MockCalendar {
    pub access: Mutex<CalendarAccess>,
    pub items: Mutex<Vec<EventItem>>,
    /// What `request_access` returns (None = keep current access).
    pub grant: Mutex<Option<CalendarAccess>>,
}

impl MockCalendar {
    pub fn new(access: CalendarAccess) -> Self {
        MockCalendar {
            access: Mutex::new(access),
            items: Mutex::new(Vec::new()),
            grant: Mutex::new(None),
        }
    }

    pub fn with_items(access: CalendarAccess, items: Vec<EventItem>) -> Self {
        let m = MockCalendar::new(access);
        *m.items.lock().unwrap() = items;
        m
    }

    pub fn set_grant(&self, access: CalendarAccess) {
        *self.grant.lock().unwrap() = Some(access);
    }
}

impl CalendarSource for MockCalendar {
    fn access(&self) -> CalendarAccess {
        *self.access.lock().unwrap()
    }

    fn request_access(&self, _timeout: Duration) -> Result<CalendarAccess, CalendarError> {
        if let Some(g) = *self.grant.lock().unwrap() {
            *self.access.lock().unwrap() = g;
        }
        Ok(self.access())
    }

    fn events_between(
        &self,
        _start: DateTime<Utc>,
        _end: DateTime<Utc>,
    ) -> Result<Vec<EventItem>, CalendarError> {
        let access = self.access();
        if !access.can_read() {
            return Err(CalendarError::Access(access));
        }
        Ok(self.items.lock().unwrap().clone())
    }
}

// ---------------------------------------------------------------- macOS bridge

#[cfg(target_os = "macos")]
mod ek {
    use super::{CalendarAccess, CalendarError, CalendarSource, EventItem};
    use chrono::{DateTime, Utc};
    use std::time::Duration;

    use block2::RcBlock;
    use objc2::runtime::Bool;
    use objc2_event_kit::{
        EKAuthorizationStatus, EKCalendar, EKEntityType, EKEvent, EKEventStatus, EKEventStore,
        EKParticipantStatus,
    };
    use objc2_foundation::{NSArray, NSDate, NSError};

    fn map_status(s: EKAuthorizationStatus) -> CalendarAccess {
        if s == EKAuthorizationStatus::FullAccess {
            CalendarAccess::Full
        } else if s == EKAuthorizationStatus::WriteOnly {
            CalendarAccess::WriteOnly
        } else if s == EKAuthorizationStatus::Denied {
            CalendarAccess::Denied
        } else if s == EKAuthorizationStatus::Restricted {
            CalendarAccess::Restricted
        } else {
            CalendarAccess::NotDetermined
        }
    }

    pub fn current_access() -> CalendarAccess {
        // Class method, thread-safe, no store needed.
        let s = unsafe { EKEventStore::authorizationStatusForEntityType(EKEntityType::Event) };
        map_status(s)
    }

    /// Holds the app handle so the permission prompt can be dispatched to the
    /// main thread — Tauri command handlers run on a worker thread, and
    /// `requestFullAccessToEvents` only shows UI when called on the main one.
    pub struct EkCalendarSource {
        pub app: tauri::AppHandle,
    }

    impl CalendarSource for EkCalendarSource {
        fn access(&self) -> CalendarAccess {
            current_access()
        }

        fn request_access(&self, timeout: Duration) -> Result<CalendarAccess, CalendarError> {
            let (tx, rx) = std::sync::mpsc::channel::<()>();
            let dispatched = self.app.run_on_main_thread(move || unsafe {
                let store = EKEventStore::new();
                let tx = tx.clone();
                let block = RcBlock::new(move |_granted: Bool, _err: *mut NSError| {
                    let _ = tx.send(());
                });
                // Apple copies the handler, so dropping our RcBlock right
                // after the call is correct.
                store.requestFullAccessToEventsWithCompletion(&block as *const _ as *mut _);
            });
            if dispatched.is_err() {
                return Err(CalendarError::Unavailable("main thread unavailable".into()));
            }
            match rx.recv_timeout(timeout) {
                Ok(()) => Ok(current_access()),
                Err(_) => Err(CalendarError::Timeout),
            }
        }

        fn events_between(
            &self,
            start: DateTime<Utc>,
            end: DateTime<Utc>,
        ) -> Result<Vec<EventItem>, CalendarError> {
            let access = current_access();
            if !access.can_read() {
                return Err(CalendarError::Access(access));
            }
            // A fresh store per query is cheap and documented behaviour:
            // later instantiations reuse the existing permission.
            unsafe {
                let store = EKEventStore::new();
                let from = NSDate::dateWithTimeIntervalSince1970(start.timestamp() as f64);
                let to = NSDate::dateWithTimeIntervalSince1970(end.timestamp() as f64);
                let predicate =
                    store.predicateForEventsWithStartDate_endDate_calendars(&from, &to, None);
                let events = store.eventsMatchingPredicate(&predicate);
                Ok(collect(&events))
            }
        }
    }

    unsafe fn collect(events: &NSArray<EKEvent>) -> Vec<EventItem> {
        let mut out = Vec::new();
        for ev in events.iter() {
            let external_id = match ev.eventIdentifier() {
                Some(id) => id.to_string(),
                None => continue,
            };
            let start = NSDate::timeIntervalSince1970(&ev.startDate());
            let end = NSDate::timeIntervalSince1970(&ev.endDate());
            let start_at = DateTime::<Utc>::from_timestamp(start as i64, 0)
                .map(|t| t.to_rfc3339())
                .unwrap_or_default();
            let end_at = DateTime::<Utc>::from_timestamp(end as i64, 0)
                .map(|t| t.to_rfc3339())
                .unwrap_or_default();

            let (attendee_count, declined) = match ev.attendees() {
                Some(list) => {
                    let mut declined = false;
                    for p in list.iter() {
                        if p.isCurrentUser()
                            && p.participantStatus() == EKParticipantStatus::Declined
                        {
                            declined = true;
                        }
                    }
                    (list.count() as i64, declined)
                }
                None => (0, false),
            };

            let availability = {
                let a = ev.availability();
                if a == objc2_event_kit::EKEventAvailability::Free {
                    Some("free".to_string())
                } else if a == objc2_event_kit::EKEventAvailability::Tentative {
                    Some("tentative".to_string())
                } else if a == objc2_event_kit::EKEventAvailability::Unavailable {
                    Some("unavailable".to_string())
                } else {
                    Some("busy".to_string())
                }
            };

            let calendar_name = ev
                .calendar()
                .map(|c: objc2::rc::Retained<EKCalendar>| c.title().to_string());

            out.push(EventItem {
                external_id,
                start_at,
                end_at,
                title: ev.title().to_string(),
                calendar_name,
                all_day: ev.isAllDay(),
                attendee_count,
                declined,
                canceled: ev.status() == EKEventStatus::Canceled,
                availability,
                reminded: false,
            });
        }
        out
    }
}

#[cfg(target_os = "macos")]
pub use ek::{current_access, EkCalendarSource};

#[cfg(not(target_os = "macos"))]
pub fn current_access() -> CalendarAccess {
    CalendarAccess::NotDetermined
}
