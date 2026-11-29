//! 指数退避与作业守门（plan-retry §4 / §5.5）。

use std::time::Duration;

// ------------------------------------------------------------------ backoff

/// 指数退避 + 上限 + 确定性抖动。
///
/// `delay(attempt)` 的 attempt 从 1 开始（第 1 次重试前等多久）。
/// 抖动不是为「错开惊群」（桌面单用户没有惊群），只为避免每次都在同一秒
/// 撞上限流窗口；确定性哈希让测试能断言确切毫秒数。
#[derive(Debug, Clone, Copy)]
pub struct Backoff {
    pub(crate) base_ms: u64,
    pub(crate) cap_ms: u64,
    pub(crate) jitter_pct: u64,
    seed: u64,
}

impl Backoff {
    pub const fn new(base_ms: u64, cap_ms: u64, jitter_pct: u64) -> Self {
        Backoff {
            base_ms,
            cap_ms,
            jitter_pct,
            seed: 0x9E37_79B9_7F4A_7C15,
        }
    }

    pub const fn seeded(base_ms: u64, cap_ms: u64, jitter_pct: u64, seed: u64) -> Self {
        Backoff {
            base_ms,
            cap_ms,
            jitter_pct,
            seed,
        }
    }

    pub fn delay(&self, attempt: u32) -> Duration {
        let n = attempt.max(1).min(20); // 1 << 20 已经远大于任何 cap
        let grown = self.base_ms.saturating_mul(1u64 << (n - 1));
        let capped = grown.min(self.cap_ms);
        let span = capped * self.jitter_pct / 100;
        let offset = if span == 0 {
            0i64
        } else {
            (mix(n as u64, self.seed) % (span * 2 + 1)) as i64 - span as i64
        };
        // cap 是硬上限：抖动也不许把等待拖过它（否则「30 分钟后重试」
        // 在日志里会变成 37 分钟，读日志的人会以为有第三个参数）。
        Duration::from_millis((capped as i64 + offset).clamp(1, self.cap_ms.max(1) as i64) as u64)
    }
}

/// splitmix64：小、确定、不需要 `rand` 依赖。
fn mix(x: u64, seed: u64) -> u64 {
    let mut z = x.wrapping_add(seed).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// 模型请求（非流式）：最多 2 次重试 = 共 3 次请求（§4.2）。
pub const MODEL_RETRIES: u32 = 2;
/// 流式：最多 1 次，且仅在零 delta 时（由调用点判定）。
pub const STREAM_RETRIES: u32 = 1;
/// 工具（Read 档）：1 次重试 = 共 2 次尝试（与 T4 现状一致）。
pub const TOOL_RETRIES: u32 = 1;
/// 夜间作业：当日最多 5 次，之后等明天。
pub const JOB_DAILY_FAIL_CAP: u32 = 5;

pub const MODEL: Backoff = Backoff::seeded(500, 4_000, 25, 0x01);
pub const STREAM: Backoff = Backoff::seeded(500, 1_000, 25, 0x02);
pub const TOOL: Backoff = Backoff::seeded(500, 2_000, 25, 0x03);
pub const JOB: Backoff = Backoff::seeded(60_000, 1_800_000, 0, 0x04);

// --------------------------------------------------------------- job guard

/// 作业退避状态（存 `settings` 的 KV，不建表，§5.5）。
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct JobState {
    pub fails: u32,
    /// RFC3339（本地时区偏移保留），下次允许执行的时刻。
    pub next_at: String,
}

impl JobState {
    /// 第 `fails_before + 1` 次失败之后的状态。
    ///
    /// 达到当日上限就不再按指数等，直接推到**明天 03:00**——继续在当天
    /// 重试只会刷日志，用户在睡觉，问题也不会自己好。
    pub fn after_fail(fails_before: u32, now: chrono::DateTime<chrono::Local>) -> Self {
        let fails = fails_before.saturating_add(1);
        let next = if fails >= JOB_DAILY_FAIL_CAP {
            tomorrow_at_three(now)
        } else {
            now + chrono::Duration::from_std(JOB.delay(fails))
                .unwrap_or_else(|_| chrono::Duration::minutes(30))
        };
        JobState {
            fails,
            next_at: next.to_rfc3339(),
        }
    }

    pub fn encode(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn parse(raw: &str) -> Option<Self> {
        serde_json::from_str(raw).ok()
    }

    /// 现在能不能跑。解析不了的脏数据当作「没退避」（宁可多跑一次，
    /// 也不要因为一个坏字符串把作业永久卡死）。
    pub fn allows(&self, now: chrono::DateTime<chrono::Local>) -> bool {
        match chrono::DateTime::parse_from_rfc3339(&self.next_at) {
            Ok(t) => now >= t.with_timezone(&chrono::Local),
            Err(_) => true,
        }
    }
}

fn tomorrow_at_three(now: chrono::DateTime<chrono::Local>) -> chrono::DateTime<chrono::Local> {
    let tomorrow = now.date_naive() + chrono::Duration::days(1);
    tomorrow
        .and_hms_opt(3, 0, 0)
        .and_then(|t| t.and_local_timezone(*now.offset()).single())
        .map(|t| t.with_timezone(&chrono::Local))
        .unwrap_or_else(|| now + chrono::Duration::hours(24))
}

// --------------------------------------------------------------- job guard（T5 §5.5）

/// 作业守门（plan-retry §5.5）：退避状态存 `settings` KV（不建新表）。
/// 「该不该跑」是 `decide_trigger` 的纯函数职责；「能不能跑」在这里——
/// 两件事分开，谁也不污染谁的签名。
pub struct JobGuard {
    pub name: &'static str,
}

impl JobGuard {
    fn key(&self) -> String {
        format!("job_backoff:{}", self.name)
    }

    pub(crate) fn read(&self, conn: &rusqlite::Connection) -> Option<JobState> {
        crate::memory::db::get_setting(conn, &self.key())
            .ok()
            .flatten()
            .and_then(|raw| JobState::parse(&raw))
    }

    /// 现在能不能跑。没有退避记录 / 脏数据 → 能跑（宁可多跑一次）。
    pub fn should_run(
        &self,
        conn: &rusqlite::Connection,
        now: chrono::DateTime<chrono::Local>,
    ) -> bool {
        self.read(conn).map(|s| s.allows(now)).unwrap_or(true)
    }

    /// 累计失败次数（作业层写审计 / 诊断用）。
    pub fn fails(&self, conn: &rusqlite::Connection) -> u32 {
        self.read(conn).map(|s| s.fails).unwrap_or(0)
    }

    /// 成功 → 清 key，明天从零算起。
    pub fn record_ok(&self, conn: &rusqlite::Connection) {
        let _ = crate::memory::db::remove_setting(conn, &self.key());
    }

    /// 失败 → 按 `Backoff{60s, 30min}` 写退避状态，返回新状态
    /// （`next_at` 给审计行；第 5 次起直接推到明天 03:00）。
    pub fn record_fail(
        &self,
        conn: &rusqlite::Connection,
        now: chrono::DateTime<chrono::Local>,
    ) -> JobState {
        let state = JobState::after_fail(self.fails(conn), now);
        let _ = crate::memory::db::set_setting(conn, &self.key(), &state.encode());
        state
    }
}
