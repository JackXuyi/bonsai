//! Session-scoped fold over `turn_trace` / `trace_steps`
//! (docs/zh/plan-session-stats/v1). P0: turns / steps / llm_ms / tool_ms /
//! context_pct. TTFT 分母是 `ttft_steps`（v23）；旧行空分母按 1 计。

use rusqlite::{params, Connection, OptionalExtension};

/// Whole-session conversation figures for the Composer stats strip.
#[derive(Debug, Clone, serde::Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionStats {
    pub turns: i64,
    pub steps: i64,
    pub llm_ms: i64,
    pub tool_ms: i64,
    /// Σ TTFT ms over steps that recorded one (P1).
    pub ttft_ms: i64,
    pub ttft_steps: i64,
    pub decode_ms: i64,
    pub decode_tokens: i64,
    pub prompt_tokens: Option<i64>,
    pub completion_tokens: Option<i64>,
    pub cache_read: Option<i64>,
    pub cache_write: Option<i64>,
    /// 0–1 when cache buckets exist; otherwise None → UI hides the pill.
    pub cache_hit_rate: Option<f64>,
    /// 0–100 from latest `context_budget` est/usable; None if absent.
    pub context_pct: Option<f64>,
    /// Latest `context_budget` est (system + tools + messages); None if absent.
    pub context_est: Option<i64>,
    pub context_usable: Option<i64>,
    pub context_window: Option<i64>,
    /// 拆段估算（v2 新增字段；旧 trace 里没有 → None → UI 隐藏图例）。
    pub context_system: Option<i64>,
    pub context_tools: Option<i64>,
    pub context_messages: Option<i64>,
    /// decode_tokens / decode_ms * 1000 when decode window is healthy.
    pub tps: Option<f64>,
}

impl SessionStats {
    pub fn empty() -> Self {
        Self {
            turns: 0,
            steps: 0,
            llm_ms: 0,
            tool_ms: 0,
            ttft_ms: 0,
            ttft_steps: 0,
            decode_ms: 0,
            decode_tokens: 0,
            prompt_tokens: None,
            completion_tokens: None,
            cache_read: None,
            cache_write: None,
            cache_hit_rate: None,
            context_pct: None,
            context_est: None,
            context_usable: None,
            context_window: None,
            context_system: None,
            context_tools: None,
            context_messages: None,
            tps: None,
        }
    }
}

/// Reject empty / oversized / path-like ids before touching SQL.
pub fn validate_session_id(session_id: &str) -> Result<(), String> {
    let id = session_id.trim();
    if id.is_empty() {
        return Err("session_id empty".into());
    }
    if id.len() > 128 {
        return Err("session_id too long".into());
    }
    if id.contains('/') || id.contains('\\') || id.contains('\0') {
        return Err("session_id invalid".into());
    }
    Ok(())
}

/// Parse `context_budget` step output (`est=… usable=… …`) → 0–100.
pub fn parse_context_pct(output: &str) -> Option<f64> {
    let est = field_i64(output, "est")?;
    let usable = field_i64(output, "usable")?;
    if usable <= 0 {
        return None;
    }
    let pct = (est as f64) / (usable as f64) * 100.0;
    Some(pct.clamp(0.0, 100.0))
}

fn field_i64(haystack: &str, key: &str) -> Option<i64> {
    let needle = format!("{key}=");
    let rest = haystack.split(&needle).nth(1)?;
    let token = rest.split_whitespace().next()?;
    token.parse().ok()
}

/// Durable fold for one session. Missing turns → all-zero / None fields.
pub fn session_stats_get(conn: &Connection, session_id: &str) -> rusqlite::Result<SessionStats> {
    let mut stats = SessionStats::empty();

    // 步级合计一次扫完：轮（有闭合步）、步、模型/工具墙钟。
    let (turns, steps, llm_ms, tool_ms): (i64, i64, i64, i64) = conn.query_row(
        "SELECT
            COUNT(DISTINCT t.id),
            COUNT(s.id),
            COALESCE(SUM(CASE WHEN s.step_kind IN ('llm_round','plan_submit','router_domains')
                         THEN s.duration_ms END), 0),
            COALESCE(SUM(CASE WHEN s.step_kind = 'tool_call' THEN s.duration_ms END), 0)
         FROM turn_trace t
         INNER JOIN trace_steps s ON s.turn_id = t.id
         WHERE t.session_id = ?1",
        params![session_id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    )?;
    stats.turns = turns;
    stats.steps = steps;
    stats.llm_ms = llm_ms;
    stats.tool_ms = tool_ms;

    let budget_out: Option<String> = conn
        .query_row(
            "SELECT s.output FROM trace_steps s
             INNER JOIN turn_trace t ON t.id = s.turn_id
             WHERE t.session_id = ?1 AND s.step_kind = 'context_budget'
               AND s.output IS NOT NULL
             ORDER BY t.id DESC, s.seq DESC LIMIT 1",
            params![session_id],
            |r| r.get(0),
        )
        .optional()?;
    if let Some(out) = budget_out.as_deref() {
        stats.context_pct = parse_context_pct(out);
        stats.context_est = field_i64(out, "est");
        stats.context_usable = field_i64(out, "usable");
        stats.context_window = field_i64(out, "window");
        stats.context_system = field_i64(out, "system");
        stats.context_tools = field_i64(out, "tools");
        stats.context_messages = field_i64(out, "messages");
    }

    // P1：回合级 usage / TTFT / decode 列（仅 Σ 已落库回合）。
    let (prompt, completion, cache_read, cache_write, ttft_ms, ttft_steps, decode_ms, decode_tokens): (
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<i64>,
        i64,
        Option<i64>,
        Option<i64>,
    ) = conn.query_row(
        "SELECT
            SUM(prompt_tokens_actual),
            SUM(completion_tokens),
            SUM(cache_read_tokens),
            SUM(cache_write_tokens),
            SUM(ttft_ms),
            SUM(COALESCE(ttft_steps, CASE WHEN ttft_ms IS NOT NULL THEN 1 ELSE 0 END)),
            SUM(decode_ms),
            SUM(decode_tokens)
         FROM turn_trace WHERE session_id = ?1",
        params![session_id],
        |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get::<_, Option<i64>>(5)?.unwrap_or(0),
                r.get(6)?,
                r.get(7)?,
            ))
        },
    )?;

    stats.prompt_tokens = prompt.filter(|v| *v > 0);
    stats.completion_tokens = completion.filter(|v| *v > 0);
    stats.cache_read = cache_read.filter(|v| *v >= 0);
    stats.cache_write = cache_write.filter(|v| *v >= 0);
    stats.ttft_ms = ttft_ms.unwrap_or(0);
    stats.ttft_steps = ttft_steps;
    stats.decode_ms = decode_ms.unwrap_or(0);
    stats.decode_tokens = decode_tokens.unwrap_or(0);

    if stats.cache_read.is_some() || stats.cache_write.is_some() {
        let read = stats.cache_read.unwrap_or(0);
        let write = stats.cache_write.unwrap_or(0);
        let uncached = stats
            .prompt_tokens
            .map(|p| (p - read).max(0))
            .unwrap_or(0);
        let denom = uncached + read + write;
        if denom > 0 {
            stats.cache_hit_rate = Some((read as f64) / (denom as f64));
        }
    }

    // TPS：仅合格解码窗（写入时已 ≥200ms）；再守卫一次。
    if stats.decode_ms >= crate::llm::DECODE_MIN_MS && stats.decode_tokens > 0 {
        stats.tps = Some((stats.decode_tokens as f64) / (stats.decode_ms as f64) * 1000.0);
    }

    Ok(stats)
}

/// `ui:session_stats`：缺省与非关值都显示 Composer 统计条。
pub const SETTING_SESSION_STATS_UI: &str = "ui:session_stats";

pub fn session_stats_ui_enabled(raw: Option<&str>) -> bool {
    !matches!(
        raw.map(str::trim),
        Some("0" | "off" | "false" | "no")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::db::{trace_turn_persist, TraceStepDraft, TraceTurnDraft, SCHEMA};
    use rusqlite::Connection;

    fn mem() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(SCHEMA).unwrap();
        conn
    }

    fn draft(session: &str, steps: Vec<TraceStepDraft>) -> TraceTurnDraft {
        TraceTurnDraft {
            session_id: session.into(),
            kind: "model".into(),
            model_used: true,
            tool_label: None,
            filter_report: None,
            duration_ms: Some(5000),
            user_text: Some("hi".into()),
            reply_text: Some("yo".into()),
            error_kind: None,
            attempts: None,
            prompt_tokens_est: None,
            prompt_tokens_actual: None,
            dropped_turns: None,
            completion_tokens: None,
            cache_read_tokens: None,
            cache_write_tokens: None,
            ttft_ms: None,
            ttft_steps: None,
            decode_ms: None,
            decode_tokens: None,
            blocks_json: None,
            steps,
        }
    }

    fn step(kind: &str, duration_ms: Option<i64>, output: Option<&str>) -> TraceStepDraft {
        TraceStepDraft {
            step_kind: kind.into(),
            title: kind.into(),
            prompt: None,
            output: output.map(|s| s.into()),
            args_json: None,
            summary: None,
            outcome: Some("ok".into()),
            duration_ms,
            user_text: None,
        }
    }

    #[test]
    fn empty_session_is_zero() {
        let conn = mem();
        let s = session_stats_get(&conn, "s1").unwrap();
        assert_eq!(s, SessionStats::empty());
    }

    #[test]
    fn folds_turns_steps_llm_tool_and_context() {
        let conn = mem();
        trace_turn_persist(
            &conn,
            &draft(
                "s1",
                vec![
                    step(
                        "context_budget",
                        None,
                        Some("est=1300 usable=10000 window=128000 dropped=0 digest=false"),
                    ),
                    step("llm_round", Some(2000), Some("hello")),
                    step("tool_call", Some(500), Some("ok")),
                    step("llm_round", Some(1500), Some("done")),
                ],
            ),
            None,
            None,
        )
        .unwrap();
        // Second turn, no budget step — context_pct still from latest budget.
        trace_turn_persist(
            &conn,
            &draft(
                "s1",
                vec![
                    step(
                        "context_budget",
                        None,
                        Some("est=2500 usable=10000 window=128000 dropped=0 digest=false"),
                    ),
                    step("llm_round", Some(800), Some("again")),
                ],
            ),
            None,
            None,
        )
        .unwrap();
        // Other session must not leak.
        trace_turn_persist(
            &conn,
            &draft("other", vec![step("llm_round", Some(99999), None)]),
            None,
            None,
        )
        .unwrap();

        let s = session_stats_get(&conn, "s1").unwrap();
        assert_eq!(s.turns, 2);
        assert_eq!(s.steps, 6);
        assert_eq!(s.llm_ms, 2000 + 1500 + 800);
        assert_eq!(s.tool_ms, 500);
        assert_eq!(s.context_pct, Some(25.0));
        assert!(s.tps.is_none());
        assert!(s.cache_hit_rate.is_none());
    }

    #[test]
    fn folds_latest_context_breakdown() {
        let conn = mem();
        trace_turn_persist(
            &conn,
            &draft(
                "s1",
                vec![step(
                    "context_budget",
                    None,
                    Some(
                        "est=400 usable=1000 window=8192 dropped=0 digest=false \
                         system=100 tools=50 messages=250",
                    ),
                )],
            ),
            None,
            None,
        )
        .unwrap();
        trace_turn_persist(
            &conn,
            &draft(
                "s1",
                vec![step(
                    "context_budget",
                    None,
                    Some(
                        "est=600 usable=1000 window=8192 dropped=0 digest=false \
                         system=200 tools=100 messages=300",
                    ),
                )],
            ),
            None,
            None,
        )
        .unwrap();

        let s = session_stats_get(&conn, "s1").unwrap();
        assert_eq!(s.context_pct, Some(60.0));
        assert_eq!(s.context_est, Some(600));
        assert_eq!(s.context_usable, Some(1000));
        assert_eq!(s.context_window, Some(8192));
        assert_eq!(s.context_system, Some(200));
        assert_eq!(s.context_tools, Some(100));
        assert_eq!(s.context_messages, Some(300));
    }

    #[test]
    fn legacy_budget_output_has_breakdown_missing() {
        let conn = mem();
        trace_turn_persist(
            &conn,
            &draft(
                "s1",
                vec![step(
                    "context_budget",
                    None,
                    Some("est=250 usable=1000 window=8192 dropped=0 digest=false"),
                )],
            ),
            None,
            None,
        )
        .unwrap();

        let s = session_stats_get(&conn, "s1").unwrap();
        assert_eq!(s.context_pct, Some(25.0));
        assert_eq!(s.context_est, Some(250));
        assert_eq!(s.context_usable, Some(1000));
        assert_eq!(s.context_window, Some(8192));
        assert_eq!(s.context_system, None);
        assert_eq!(s.context_tools, None);
        assert_eq!(s.context_messages, None);
    }

    #[test]
    fn llm_ms_includes_plan_and_router_legs() {
        // plan-llm-call-trace D1
        let conn = mem();
        trace_turn_persist(
            &conn,
            &draft(
                "s1",
                vec![
                    step("plan_submit", Some(600), Some("submitted")),
                    step("router_domains", Some(180), Some("ok")),
                    step("llm_round", Some(900), Some("hi")),
                ],
            ),
            None,
            None,
        )
        .unwrap();
        let s = session_stats_get(&conn, "s1").unwrap();
        assert_eq!(s.llm_ms, 600 + 180 + 900);
    }

    #[test]
    fn parse_context_pct_clamps_and_rejects_bad() {
        assert_eq!(
            parse_context_pct("est=50 usable=100 window=1 dropped=0 digest=false"),
            Some(50.0)
        );
        assert_eq!(
            parse_context_pct("est=200 usable=100 window=1 dropped=0 digest=false"),
            Some(100.0)
        );
        assert_eq!(parse_context_pct("est=1 usable=0"), None);
        assert_eq!(parse_context_pct("nope"), None);
    }

    #[test]
    fn validate_session_id_rejects_junk() {
        assert!(validate_session_id("default").is_ok());
        assert!(validate_session_id("").is_err());
        assert!(validate_session_id("   ").is_err());
        assert!(validate_session_id(&"x".repeat(129)).is_err());
        assert!(validate_session_id("../etc").is_err());
    }

    #[test]
    fn folds_usage_ttft_decode_and_cache() {
        let conn = mem();
        let mut d = draft(
            "s1",
            vec![
                step(
                    "context_budget",
                    None,
                    Some("est=100 usable=1000 window=8 dropped=0 digest=false"),
                ),
                step("llm_round", Some(900), Some("hi")),
            ],
        );
        d.prompt_tokens_actual = Some(100);
        d.completion_tokens = Some(40);
        d.cache_read_tokens = Some(80);
        d.cache_write_tokens = Some(0);
        d.ttft_ms = Some(1100);
        d.decode_ms = Some(2000);
        d.decode_tokens = Some(40);
        trace_turn_persist(&conn, &d, None, None).unwrap();

        let s = session_stats_get(&conn, "s1").unwrap();
        assert_eq!(s.prompt_tokens, Some(100));
        assert_eq!(s.completion_tokens, Some(40));
        assert_eq!(s.cache_read, Some(80));
        assert!((s.cache_hit_rate.unwrap() - 0.8).abs() < 1e-9);
        assert_eq!(s.ttft_ms, 1100);
        assert_eq!(s.ttft_steps, 1);
        assert_eq!(s.decode_ms, 2000);
        assert_eq!(s.decode_tokens, 40);
        assert!((s.tps.unwrap() - 20.0).abs() < 1e-6);
    }

    #[test]
    fn ttft_average_uses_leg_count_not_turn_count() {
        let conn = mem();
        let mut d = draft("s1", vec![step("llm_round", Some(100), Some("a"))]);
        d.ttft_ms = Some(3000);
        d.ttft_steps = Some(2);
        trace_turn_persist(&conn, &d, None, None).unwrap();
        let s = session_stats_get(&conn, "s1").unwrap();
        assert_eq!(s.ttft_ms, 3000);
        assert_eq!(s.ttft_steps, 2);
    }

    #[test]
    fn legacy_ttft_row_without_steps_counts_as_one() {
        let conn = mem();
        let mut d = draft("s1", vec![step("llm_round", Some(100), Some("a"))]);
        d.ttft_ms = Some(800);
        d.ttft_steps = None;
        trace_turn_persist(&conn, &d, None, None).unwrap();
        let s = session_stats_get(&conn, "s1").unwrap();
        assert_eq!(s.ttft_ms, 800);
        assert_eq!(s.ttft_steps, 1);
    }

    #[test]
    fn session_stats_ui_defaults_on() {
        assert!(session_stats_ui_enabled(None));
        assert!(session_stats_ui_enabled(Some("1")));
        assert!(session_stats_ui_enabled(Some("on")));
        assert!(!session_stats_ui_enabled(Some("0")));
        assert!(!session_stats_ui_enabled(Some("off")));
        assert!(!session_stats_ui_enabled(Some(" false ")));
    }
}
