//! Failure / FailureKind 与 LLM·tool·DB 分类（plan-retry §4）。
//!
//! 分类字符串匹配只留本文件（plan-retry 不变量）。

use crate::llm::LlmError;

/// 11 类失败。新增一类要同时给它 hint、retryable 与 from_* 的归类分支。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FailureKind {
    /// 连接被拒 / DNS / 断流。
    Transport,
    /// 请求超时。
    Timeout,
    /// 429。
    RateLimit,
    /// 5xx。
    Server,
    /// 401 / 403。
    Auth,
    /// 其它 4xx（含参数不合法、上下文超限）。
    BadRequest,
    /// 协议 / JSON 解析失败。
    Decode,
    /// 流式中途断（已产出部分正文）。
    Interrupted,
    /// 审批拒绝 / 权限不足。
    Denied,
    /// 工具或服务不存在 / 未启用。
    Unavailable,
    /// DB / Mutex 中毒 / panic。
    Internal,
}

impl FailureKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            FailureKind::Transport => "transport",
            FailureKind::Timeout => "timeout",
            FailureKind::RateLimit => "rate_limit",
            FailureKind::Server => "server",
            FailureKind::Auth => "auth",
            FailureKind::BadRequest => "bad_request",
            FailureKind::Decode => "decode",
            FailureKind::Interrupted => "interrupted",
            FailureKind::Denied => "denied",
            FailureKind::Unavailable => "unavailable",
            FailureKind::Internal => "internal",
        }
    }

    /// trace / DB 里存的是短串，读回来要能还原（`/trace` 与诊断列表用）。
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "transport" => FailureKind::Transport,
            "timeout" => FailureKind::Timeout,
            "rate_limit" => FailureKind::RateLimit,
            "server" => FailureKind::Server,
            "auth" => FailureKind::Auth,
            "bad_request" => FailureKind::BadRequest,
            "decode" => FailureKind::Decode,
            "interrupted" => FailureKind::Interrupted,
            "denied" => FailureKind::Denied,
            "unavailable" => FailureKind::Unavailable,
            "internal" => FailureKind::Internal,
            _ => return None,
        })
    }

    /// 该 kind 在**没有额外上下文**时是否允许重试。调用点可以再收紧
    /// （流式已产出、Write 档、web 语义失败），但不能放宽。
    pub const fn retryable(self) -> bool {
        matches!(
            self,
            FailureKind::Transport
                | FailureKind::Timeout
                | FailureKind::RateLimit
                | FailureKind::Server
        )
    }

    /// 给用户的一句话（中文，不带技术术语）。`degraded` 用于「已流出一半」
    /// 这类需要补一句现状的场景，由调用点决定加不加。
    pub const fn hint(self) -> &'static str {
        match self {
            FailureKind::Transport => "网络没连上，等一下再试",
            FailureKind::Timeout => "它想太久了，没等到结果",
            FailureKind::RateLimit => "云端限流了，歇一会儿",
            FailureKind::Server => "云端出故障了（不是你的问题）",
            FailureKind::Auth => "API Key 或额度不对，去设置里看一下",
            FailureKind::BadRequest => "请求被拒了（配置或上下文超限）",
            FailureKind::Decode => "回复格式不对，已丢弃",
            FailureKind::Interrupted => "说到一半断了",
            FailureKind::Denied => "这次调用被拒绝了",
            FailureKind::Unavailable => "这个工具暂时用不了",
            FailureKind::Internal => "它内部出错了，重启一下试试",
        }
    }
}

/// 唯一的失败形状。`retryable` 由 kind 推出但不设 `pub` 赋值口：
/// 想禁重试只能走 [`Failure::downgrade`]，这样「谁把它变成不可重试」永远
/// 在调用点看得见。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub kind: FailureKind,
    pub retryable: bool,
    pub hint: &'static str,
    pub detail: String,
    /// 这次失败一共发起过几次请求（含重试）；`trace.attempts` 的来源。
    pub attempts: u32,
}

impl Failure {
    pub fn new(kind: FailureKind, detail: impl Into<String>) -> Self {
        Failure {
            kind,
            retryable: kind.retryable(),
            hint: kind.hint(),
            detail: detail.into(),
            attempts: 1,
        }
    }

    /// 重试循环里把真实尝试次数写回（trace 观测用）。
    pub fn with_attempts(mut self, attempts: u32) -> Self {
        self.attempts = attempts.max(1);
        self
    }

    /// 调用点知道这次不能重试（流式已产出 / Write 档 / 已重试过一轮）。
    pub fn downgrade(mut self) -> Self {
        self.retryable = false;
        self
    }

    /// 模型层：`LlmError` 三变体在这里第一次被当作信息，而不是被抹平。
    pub fn from_llm(err: &LlmError) -> Self {
        match err {
            LlmError::Transport(raw) => {
                let lower = raw.to_ascii_lowercase();
                if lower.contains("timed out") || lower.contains("timeout") {
                    // ureq 的超时走 Transport：对用户是两件不同的事
                    // （网络没连上 vs 它想太久），别混成一句。
                    Failure::new(FailureKind::Timeout, raw.clone())
                } else {
                    Failure::new(FailureKind::Transport, raw.clone())
                }
            }
            LlmError::Status(code, body) => {
                let mut detail = format!("http {code}");
                if !body.trim().is_empty() {
                    detail.push_str(": ");
                    detail.push_str(body);
                }
                Failure::new(status_kind(*code), detail)
            }
            LlmError::Decode(raw) => Failure::new(FailureKind::Decode, raw.clone()),
        }
    }

    /// 工具层：现有错误串 → 语义的唯一翻译点。
    ///
    /// 约定（§5.4）：
    /// - `bad_args*` / `unknown_tool` / `unsupported` → `BadRequest`（重试无意义）；
    /// - `denied` / `forbidden` → `Denied`；
    /// - `mcp_timeout` / "timed out" → `Timeout`；
    /// - `mcp_unreachable` → `Transport`：这是连接层失败，Read 档允许 1 次
    ///   重试（与 T4 现状一致）；`Unavailable` 只留给「工具/服务不存在」，
    ///   那种错误重试一百次也一样；
    /// - 其余未知错误 → `Internal`（不重试：陌生错误不该被当成抖动）。
    pub fn from_tool(err: &str) -> Self {
        let raw = err.trim();
        let lower = raw.to_ascii_lowercase();
        let kind = if raw.starts_with("bad_args") || raw == "unknown_tool" || raw == "unsupported" {
            FailureKind::BadRequest
        } else if raw == "denied" || raw == "forbidden" {
            FailureKind::Denied
        } else if raw.starts_with("mcp_timeout") || lower.contains("timed out") {
            FailureKind::Timeout
        } else if raw.starts_with("mcp_unreachable")
            || lower.contains("connection refused")
            || lower.contains("could not connect")
        {
            FailureKind::Transport
        } else if raw.starts_with("tool_not_found") || raw.starts_with("not_configured") {
            FailureKind::Unavailable
        } else {
            FailureKind::Internal
        };
        Failure::new(kind, raw.to_string())
    }

    /// DB 层：一律 `Internal`（DB 出问题不是「再试一次就好了」的那种事），
    /// 但 detail 保留 sqlite 原文，且是否走自愈由 [`is_corrupt_db`] 判——
    /// 分类与处置分开，避免「BUSY 也被当成坏库」。
    pub fn from_db(err: &rusqlite::Error) -> Self {
        Failure::new(FailureKind::Internal, err.to_string())
    }
}

fn status_kind(code: u16) -> FailureKind {
    match code {
        401 | 403 => FailureKind::Auth,
        429 => FailureKind::RateLimit,
        408 => FailureKind::Timeout,
        500..=599 => FailureKind::Server,
        _ => FailureKind::BadRequest,
    }
}

fn sqlite_code(err: &rusqlite::Error) -> Option<rusqlite::ErrorCode> {
    match err {
        rusqlite::Error::SqliteFailure(e, _) => Some(e.code),
        _ => None,
    }
}

/// 只有这两种才允许走「改名备份 + 建空库」（§11 风险矩阵：`SQLITE_BUSY`
/// 是文件锁，误判会把好好的库搬走）。
pub fn is_corrupt_db(err: &rusqlite::Error) -> bool {
    matches!(
        sqlite_code(err),
        Some(rusqlite::ErrorCode::DatabaseCorrupt) | Some(rusqlite::ErrorCode::NotADatabase)
    )
}

/// 文件锁：先重试（1s/2s/4s）再报错，绝不搬库。
pub fn is_busy_db(err: &rusqlite::Error) -> bool {
    matches!(
        sqlite_code(err),
        Some(rusqlite::ErrorCode::DatabaseBusy) | Some(rusqlite::ErrorCode::DatabaseLocked)
    )
}
