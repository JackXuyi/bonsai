//! colocated 单测（原 `failure.rs` 两处 `mod tests` 合并）。

use super::*;
use crate::llm::LlmError;

fn local(iso: &str) -> chrono::DateTime<chrono::Local> {
    chrono::DateTime::parse_from_rfc3339(iso)
        .unwrap()
        .with_timezone(&chrono::Local)
}

// ---------------------------------------------------------- 分类

#[test]
fn llm_status_maps_to_four_distinct_kinds() {
    // A1：401 不许重试，且 hint 要指向 key/额度。
    let auth = Failure::from_llm(&LlmError::Status(401, "invalid api key".into()));
    assert_eq!(auth.kind, FailureKind::Auth);
    assert!(!auth.retryable);
    assert!(
        auth.hint.contains("Key") || auth.hint.contains("额度"),
        "{}",
        auth.hint
    );

    // A2 / A3：429 与 502 都可以重试，但用户看到的话必须不同。
    let limited = Failure::from_llm(&LlmError::Status(429, "rate limited".into()));
    assert_eq!(limited.kind, FailureKind::RateLimit);
    assert!(limited.retryable);
    let down = Failure::from_llm(&LlmError::Status(502, "bad gateway".into()));
    assert_eq!(down.kind, FailureKind::Server);
    assert!(down.retryable);
    assert_ne!(limited.hint, down.hint);

    // 其它 4xx（如 400 上下文超限）重试没有意义。
    let bad = Failure::from_llm(&LlmError::Status(400, "context too long".into()));
    assert_eq!(bad.kind, FailureKind::BadRequest);
    assert!(!bad.retryable);
}

#[test]
fn llm_transport_timeout_is_not_confused_with_refused() {
    let refused = Failure::from_llm(&LlmError::Transport(
        "Connection refused (os error 61)".into(),
    ));
    assert_eq!(refused.kind, FailureKind::Transport);
    assert!(refused.retryable);

    let slow = Failure::from_llm(&LlmError::Transport("timed out reading response".into()));
    assert_eq!(
        slow.kind,
        FailureKind::Timeout,
        "超时与连不上对用户是两件事"
    );

    let garbled = Failure::from_llm(&LlmError::Decode("expected value at line 1".into()));
    assert_eq!(garbled.kind, FailureKind::Decode);
    assert!(!garbled.retryable);
}

#[test]
fn tool_errors_are_translated_here_and_nowhere_else() {
    assert_eq!(
        Failure::from_tool("bad_args:missing:path").kind,
        FailureKind::BadRequest
    );
    assert_eq!(Failure::from_tool("denied").kind, FailureKind::Denied);
    assert!(!Failure::from_tool("denied").retryable);

    let timeout = Failure::from_tool("mcp_timeout: no response in 30s");
    assert_eq!(timeout.kind, FailureKind::Timeout);
    assert!(timeout.retryable, "超时的 Read 工具允许 1 次重试");

    // 连接层失败 = Transport（与 T4 现状一致：mcp_unreachable 重试 1 次）。
    let unreachable = Failure::from_tool("mcp_unreachable: server exited");
    assert_eq!(unreachable.kind, FailureKind::Transport);
    assert!(unreachable.retryable);

    // Unavailable 只留给「不存在」：重试一百次也一样。
    let missing = Failure::from_tool("tool_not_found: web_x");
    assert_eq!(missing.kind, FailureKind::Unavailable);
    assert!(!missing.retryable);

    // 陌生错误按 Internal：不把未知当抖动。
    let unknown = Failure::from_tool("some new backend exploded");
    assert_eq!(unknown.kind, FailureKind::Internal);
    assert!(!unknown.retryable);
}

#[test]
fn kind_strings_roundtrip_for_trace_and_ui() {
    for k in [
        FailureKind::Transport,
        FailureKind::Timeout,
        FailureKind::RateLimit,
        FailureKind::Server,
        FailureKind::Auth,
        FailureKind::BadRequest,
        FailureKind::Decode,
        FailureKind::Interrupted,
        FailureKind::Denied,
        FailureKind::Unavailable,
        FailureKind::Internal,
    ] {
        assert_eq!(FailureKind::parse(k.as_str()), Some(k));
        assert!(!k.hint().is_empty(), "{k:?} 必须有给用户的话");
    }
    assert_eq!(FailureKind::parse("no_such_kind"), None);
}

#[test]
fn downgrade_keeps_the_kind_but_forbids_retry() {
    let f = Failure::from_llm(&LlmError::Status(503, "maintenance".into())).downgrade();
    assert_eq!(f.kind, FailureKind::Server, "失败事实不许改写");
    assert!(!f.retryable, "调用点可以禁重试");
}

// ---------------------------------------------------------- 退避

#[test]
fn backoff_grows_then_saturates_and_stays_in_bounds() {
    for b in [MODEL, STREAM, TOOL, JOB] {
        let base = b.base_ms;
        let cap = b.cap_ms;
        for attempt in 1..=8u32 {
            let d = b.delay(attempt).as_millis() as u64;
            let ideal = (base << (attempt.min(20) - 1)).min(cap);
            let span = ideal * b.jitter_pct / 100;
            assert!(
                d + 1 >= ideal.saturating_sub(span) && d <= ideal + span.max(1),
                "attempt {attempt}: {d}ms 落在 {ideal}±{span} 之外"
            );
            assert!(d >= 1, "退避不许是零：会在同一毫秒连发");
        }
        assert!(
            b.delay(50).as_millis() as u64 <= cap,
            "再多尝试也不许超过上限"
        );
    }
}

#[test]
fn backoff_is_deterministic_so_tests_can_lock_it() {
    assert_eq!(MODEL.delay(2), MODEL.delay(2));
    assert_eq!(TOOL.delay(1), TOOL.delay(1));
    // attempt 0 与 1 等价（调用点从 1 数，但别因为 0 立刻打脸）。
    assert_eq!(MODEL.delay(0), MODEL.delay(1));
    // 不同层用不同种子：抖动不该在两层之间完全同相。
    let same_shape = MODEL.delay(3);
    let other_seed = Backoff::seeded(500, 4_000, 25, 0x99).delay(3);
    assert_ne!(same_shape, other_seed);
}

#[test]
fn job_backoff_waits_a_minute_then_gives_up_for_the_day() {
    let now = local("2026-11-23T22:50:00+08:00");
    let first = JobState::after_fail(0, now);
    assert_eq!(first.fails, 1);
    assert!(
        !first.allows(now),
        "刚失败完不许立刻再跑（现状是每 60s 重跑）"
    );
    assert!(first.allows(now + chrono::Duration::seconds(61)));

    let fifth = JobState::after_fail(4, now);
    assert_eq!(fifth.fails, JOB_DAILY_FAIL_CAP);
    assert!(
        !fifth.allows(now + chrono::Duration::hours(1)),
        "第 5 次之后当天不再跑"
    );
    let next = chrono::DateTime::parse_from_rfc3339(&fifth.next_at).unwrap();
    assert_eq!(
        next.with_timezone(&chrono::Local).date_naive(),
        now.date_naive() + chrono::Duration::days(1)
    );
    assert_eq!(
        next.with_timezone(&chrono::Local)
            .format("%H:%M")
            .to_string(),
        "03:00"
    );
}

#[test]
fn job_state_roundtrips_and_tolerates_garbage() {
    let state = JobState::after_fail(2, local("2026-11-23T22:50:00+08:00"));
    assert_eq!(JobState::parse(&state.encode()), Some(state.clone()));
    assert_eq!(JobState::parse("not json"), None);

    // 脏数据当「没退避」：宁可多跑一次，也别把作业永久卡死。
    let broken = JobState {
        fails: 3,
        next_at: "昨天下午".into(),
    };
    assert!(broken.allows(local("2026-11-23T22:50:00+08:00")));
}

// ---------------------------------------------------------- DB 分类

fn sqlite_failure(code: rusqlite::ErrorCode) -> rusqlite::Error {
    rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error {
            code,
            extended_code: 0,
        },
        Some("test".into()),
    )
}

#[test]
fn only_corruption_qualifies_for_self_healing() {
    let corrupt = sqlite_failure(rusqlite::ErrorCode::DatabaseCorrupt);
    assert!(is_corrupt_db(&corrupt));
    assert_eq!(Failure::from_db(&corrupt).kind, FailureKind::Internal);

    // 文件锁不是坏库：误判会把好好的记忆搬走（§11）。
    let busy = sqlite_failure(rusqlite::ErrorCode::DatabaseBusy);
    assert!(is_busy_db(&busy));
    assert!(!is_corrupt_db(&busy), "BUSY 只重试，绝不搬库");

    assert!(!is_corrupt_db(&rusqlite::Error::QueryReturnedNoRows));
}

#[test]
fn panic_counts_and_a_success_resets_the_streak() {
    let mut g = PanicGuard::new("test-loop");
    assert!(g.tick(|| 1).is_some());
    assert_eq!(g.consecutive(), 0, "成功清零");
    assert!(g.tick(|| panic!("boom")).is_none());
    assert_eq!(g.consecutive(), 1);
    assert!(g.tick(|| panic!("boom")).is_none());
    assert_eq!(g.consecutive(), 2, "连续计数只增不清");
    assert!(g.tick(|| 2).is_some());
    assert_eq!(g.consecutive(), 0, "恢复即清零");
}

#[test]
fn five_consecutive_panics_stop_the_loop() {
    let mut g = PanicGuard::new("test-loop");
    for _ in 0..PanicGuard::CAP {
        assert!(g.tick(|| panic!("boom")).is_none());
    }
    assert!(g.stopped(), "连续 5 次 panic 后必须停");
    assert!(g.tick(|| 1).is_none(), "停了就不许再跑");
    // 恢复不了的循环就该退出——这是调用点的契约。
}

#[test]
fn job_guard_backoff_and_recovery() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    conn.execute_batch(crate::memory::db::SCHEMA).unwrap();
    let g = JobGuard {
        name: "consolidate",
    };
    let now = chrono::Local::now();

    // 没记录 → 能跑。
    assert!(g.should_run(&conn, now));

    // 失败 1 次：60s 内不能跑，过了 next_at 能跑。
    let st = g.record_fail(&conn, now);
    assert_eq!(st.fails, 1);
    assert!(!g.should_run(&conn, now), "刚失败，立刻再跑必须被挡");
    assert!(
        !g.should_run(&conn, now + chrono::Duration::seconds(30)),
        "退避 base 60s：30s 后仍挡"
    );
    let next = chrono::DateTime::parse_from_rfc3339(&st.next_at).unwrap();
    assert!(
        g.should_run(&conn, next.with_timezone(&chrono::Local)),
        "到 next_at 就放行"
    );

    // 成功 → 清零。
    g.record_ok(&conn);
    assert_eq!(g.fails(&conn), 0);
    assert!(g.should_run(&conn, now));
}

#[test]
fn fifth_failure_pushes_to_tomorrow_three() {
    use chrono::Timelike;
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    conn.execute_batch(crate::memory::db::SCHEMA).unwrap();
    let g = JobGuard {
        name: "consolidate",
    };
    let now = chrono::Local::now();
    for _ in 0..5 {
        g.record_fail(&conn, now);
    }
    let st = g.read(&conn).unwrap();
    assert_eq!(st.fails, 5);
    let next = chrono::DateTime::parse_from_rfc3339(&st.next_at)
        .unwrap()
        .with_timezone(&chrono::Local);
    assert_eq!(next.hour(), 3, "第 5 次失败推到明天 03:00");
    assert_eq!(
        next.date_naive(),
        now.date_naive() + chrono::Duration::days(1)
    );
    assert!(!g.should_run(&conn, now + chrono::Duration::hours(1)));
}

#[test]
fn registry_register_heartbeat_and_stop_snapshot() {
    let reg = LoopRegistry::default();
    assert_eq!(reg.snapshot().len(), LOOP_NAMES.len(), "八行齐套");
    reg.register("face");
    reg.heartbeat("face");
    let snap = reg.snapshot();
    let face = snap.iter().find(|r| r.name == "face").unwrap();
    assert_eq!(face.state, "running");
    assert!(face.last_beat.is_some());

    let r = reg.mark_stopped("face", "consecutive panic cap");
    assert_eq!(r, 0);
    let face = reg
        .snapshot()
        .into_iter()
        .find(|x| x.name == "face")
        .unwrap();
    assert_eq!(face.state, "stopped");
    assert_eq!(face.detail.as_deref(), Some("consecutive panic cap"));
    assert!(face.stopped_at.is_some());
}

#[test]
fn registry_restart_hard_cap_one_per_process() {
    let reg = LoopRegistry::default();
    reg.register("calendar");
    reg.mark_stopped("calendar", "cap");
    assert!(reg.try_consume_restart("calendar"), "第一次复活放行");
    assert!(!reg.try_consume_restart("calendar"), "硬顶：第二次拒绝");
    // 复活后再登记不应清零 restarts。
    reg.register("calendar");
    let cal = reg
        .snapshot()
        .into_iter()
        .find(|x| x.name == "calendar")
        .unwrap();
    assert_eq!(cal.state, "running");
    assert_eq!(cal.restarts, 1);
    assert!(!reg.try_consume_restart("calendar"));
}

#[test]
fn recent_failures_merge_turn_and_consolidate_newest_first() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    conn.execute_batch(crate::memory::db::SCHEMA).unwrap();

    // 有 assistant 的失败轮不进诊断（已收尾 / 本地拼装）。
    conn.execute(
        "INSERT INTO turn_trace (session_id, assistant_event_id, kind, error_kind, ts)
         VALUES ('s', 1, 'model', 'server', '2026-11-24T10:00:00+08:00')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO turn_trace (session_id, kind, error_kind, ts)
         VALUES ('s', 'model', 'timeout', '2026-11-24T12:00:00+08:00')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO turn_trace (session_id, kind, error_kind, ts)
         VALUES ('s', 'model', 'auth', '2026-11-24T11:00:00+08:00')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO consolidate_runs
           (started_at, finished_at, trigger, window_start, window_end, status, error)
         VALUES ('2026-11-24T11:30:00+08:00', '2026-11-24T11:30:01+08:00',
                 'nightly', 'a', 'b', 'error', 'connection refused')",
        [],
    )
    .unwrap();

    let list = list_recent_failures(&conn, 10).unwrap();
    assert_eq!(list.len(), 3, "有 assistant 的那条被过滤");
    assert_eq!(list[0].source, "turn");
    assert_eq!(list[0].kind, "timeout");
    assert_eq!(list[0].hint, FailureKind::Timeout.hint());
    assert_eq!(list[1].source, "consolidate");
    assert_eq!(list[1].kind, "transport");
    assert_eq!(list[2].kind, "auth");

    let capped = list_recent_failures(&conn, 2).unwrap();
    assert_eq!(capped.len(), 2);
    assert_eq!(capped[0].kind, "timeout");
    assert_eq!(capped[1].kind, "transport");
}
