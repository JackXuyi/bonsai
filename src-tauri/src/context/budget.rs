//! 分段上限、窗口表、`Budget`、token 估算。
//!
//! 详见父模块文档与 `docs/zh/plan-context.md`。

/// 一条消息的结构开销：角色包装 + 分隔符。各家协议略有差异，统一 4。
pub const MSG_OVERHEAD: usize = 4;
/// 工具结果额外开销：`tool_call_id` + 角色名。协议要求一一对应，故单算。
pub const TOOL_OVERHEAD: usize = 8;

/// 未知模型的兜底窗口：宁可早压，不可溢出。
pub const FALLBACK_WINDOW: usize = 32_000;
/// DeepSeek Flash / V4：官方 1M（input+output）；见 plan-context/v1。
pub const DEEPSEEK_WINDOW: usize = 1_048_576;
/// Claude 原生协议：200K。
pub const CLAUDE_WINDOW: usize = 200_000;
/// OpenAI 兼容端点：按常用档保守取 128K。
pub const OPENAI_WINDOW: usize = 128_000;

/// 软预算默认值（plan-context/v1）：窗口是硬上限，软预算才是成本闸。
/// DeepSeek 硬窗 1M，默认只开放 128k（约 1/8），不是每轮装填目标。
pub const SOFT_BUDGET_DEFAULT: usize = 128_000;
/// 答复预留：与 `llm::CLOUD_MAX_TOKENS` 对齐，从可用额度里先扣掉。
pub const REPLY_RESERVE_TOKENS: usize = 4096;

/// 本地模型的最小可用窗口：低于此值连「宪法 + 一句」都装不下。
pub const MIN_LOCAL_CTX: usize = 1024;

// ---------------------------------------------------------------- 分段上限
//
// 优先级从高到低：宪法 > 边界 > 环境 > 本轮用户 > 画像/skill/目录 > 历史。
// 数字来自 plan §4.2，改之前先看那张表——这里的常量是它的唯一实现。

/// 人格宪法 + 关系段 + 状态段。
pub const CAP_CONSTITUTION: usize = 1500;
/// 用户边界。安全相关，永不裁。
pub const CAP_BOUNDARIES: usize = 300;
/// 环境段（时间/时区/语言）：一行，永不裁。
pub const CAP_ENVIRONMENT: usize = 100;
/// 用户画像（与 `persona::prompt::PROFILE_BUDGET_CHARS = 200` 字对齐）。
pub const CAP_PROFILE: usize = 400;
/// skill 目录段（plan-context/v1；正文经 skill_load，此处只截目录文案）。
pub const CAP_SKILLS: usize = 1200;
/// 历史名：曾表示「整份 tools[]」。现仅 Builtin 免裁后的 **MCP 段**额度别名。
pub const CAP_TOOL_CATALOG: usize = CAP_TOOL_CATALOG_MCP;
/// MCP / 非 Builtin 工具目录上限（Builtin 整份常驻，不吃本额度）。
pub const CAP_TOOL_CATALOG_MCP: usize = 8000;
/// 早期对话摘要（L1/L2 产物）。
pub const CAP_DIGEST: usize = 1200;
/// 隐式检索记忆段（plan-intelligence-phase2 I2）：可让路，非 must_keep。
pub const CAP_RETRIEVED_MEMORY: usize = 400;
/// 上一轮工具回放（plan-context/v1 §5）：最多若干条摘要，整段可让路。
pub const CAP_PRIOR_TOOLS: usize = 800;
/// 回放条数上限（只取上一轮，按 seq 从前截断）。
pub const PRIOR_TOOLS_MAX: usize = 4;
/// 本轮用户消息：**不截**（用户原话必须完整），这里只是告警阈值。
pub const CAP_USER_TEXT: usize = 4000;
/// 单条工具结果上限：超了就降级成 head+tail（T3 / plan-context/v1）。
pub const CAP_TOOL_RESULT: usize = 3000;
/// 单条工具描述上限（字）：目录裁剪前先把 description 压到这个长度，
/// 否则一个 MCP server 的自述就能吃掉整个目录额度（plan §6.6 第 2 条）。
pub const TOOL_DESC_MAX_CHARS: usize = 240;
/// 本轮工具结果合计占可用额度的比例。
pub const TOOL_ROOM_RATIO: f64 = 0.40;
/// 历史轮上限（plan-context/v1：12→24）；真正的闸门仍是预算。
pub const HISTORY_MAX_TURNS: usize = 24;

/// plan-memory-layers：**X** = 最近原文轮上限（与 [`HISTORY_MAX_TURNS`] 同源，禁止另写）。
pub const KEEP_RAW_TURNS: usize = HISTORY_MAX_TURNS;
/// plan-memory-layers：**Y** = 超过后对更早轮做 C1；绑死 X，不单独暴露设置。
pub const COMPRESS_AFTER_TURNS: usize = KEEP_RAW_TURNS;
/// plan-memory-layers：**Z** = digest 已覆盖轮数 ≥ 此值时触发 C2（= 2Y）。
pub const DIGEST_SECONDARY_AFTER_TURNS: usize = KEEP_RAW_TURNS * 2;

/// 一个有固定上限的上下文分段。
///
/// 只覆盖「固定上限」的那几段；历史轮与工具结果的上限取决于可用额度，
/// 由 [`Budget`] 在装配时算，不入枚举（避免一个枚举里混两种语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Segment {
    Constitution,
    Boundaries,
    Environment,
    Profile,
    Skills,
    ToolCatalog,
    Digest,
    /// 隐式检索记忆（untrusted；plan-intelligence-phase2 I2）。
    RetrievedMemory,
    /// 上一轮工具回放（plan-context/v1 §5）。
    PriorTools,
}

impl Segment {
    /// 该段的硬上限（tokens）。
    pub fn cap(self) -> usize {
        match self {
            Segment::Constitution => CAP_CONSTITUTION,
            Segment::Boundaries => CAP_BOUNDARIES,
            Segment::Environment => CAP_ENVIRONMENT,
            Segment::Profile => CAP_PROFILE,
            Segment::Skills => CAP_SKILLS,
            Segment::ToolCatalog => CAP_TOOL_CATALOG,
            Segment::Digest => CAP_DIGEST,
            Segment::RetrievedMemory => CAP_RETRIEVED_MEMORY,
            Segment::PriorTools => CAP_PRIOR_TOOLS,
        }
    }

    /// 是否属于「永不裁剪」的安全段。装配层据此决定让路顺序。
    pub fn must_keep(self) -> bool {
        matches!(
            self,
            Segment::Constitution | Segment::Boundaries | Segment::Environment
        )
    }

    /// 稳定短名：进 trace / 日志用，避免 Debug 格式漂移。
    pub fn label(self) -> &'static str {
        match self {
            Segment::Constitution => "constitution",
            Segment::Boundaries => "boundaries",
            Segment::Environment => "environment",
            Segment::Profile => "profile",
            Segment::Skills => "skills",
            Segment::ToolCatalog => "tool_catalog",
            Segment::Digest => "digest",
            Segment::RetrievedMemory => "retrieved_memory",
            Segment::PriorTools => "prior_tools",
        }
    }
}

/// 一轮对话的预算视图。
///
/// `window` 是模型硬上限（超了报错/截断），`soft` 是成本闸（我们自己设的
/// 天花），`usable` 是扣掉答复预留之后真正能塞上下文的部分。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    pub window: usize,
    pub soft: usize,
    pub reply_reserve: usize,
    pub usable: usize,
}

impl Budget {
    /// 按窗口与软预算构造；`usable` 用饱和减法，窗口比预留还小时得 0 而不是 panic。
    pub fn new(window: usize, soft: usize) -> Self {
        let capped = window.min(soft);
        Budget {
            window,
            soft,
            reply_reserve: REPLY_RESERVE_TOKENS,
            usable: capped.saturating_sub(REPLY_RESERVE_TOKENS),
        }
    }

    /// 从模型名推预算：本地传 `Some(num_ctx)`，云端传 `None`。
    pub fn from_model(model: &str, local_ctx: Option<usize>) -> Self {
        Budget::new(window_for(model, local_ctx), SOFT_BUDGET_DEFAULT)
    }

    /// 本轮工具结果可用的合计额度（按 `usable` 的比例，至少留 0）。
    pub fn tool_room(&self) -> usize {
        if self.usable == 0 {
            return 0;
        }
        (self.usable as f64 * TOOL_ROOM_RATIO).floor() as usize
    }

    /// 历史轮可用的剩余额度：可用额度减去「不可压段」与工具额度。
    ///
    /// 饱和到 0——装配层拿到 0 就该只保留最近 2 轮（plan §6.3 的例外）。
    pub fn history_room(&self, fixed_tokens: usize) -> usize {
        self.usable.saturating_sub(fixed_tokens + self.tool_room())
    }
}

// ---------------------------------------------------------------- 估算器

/// 估算一段文本的 token 数（不含消息结构开销）。
///
/// 系数按「宁高勿低」取：汉字/全角标点 1 token/字（实际约 0.6-0.7），
/// 英文数字与空白 4 字符/token，其余符号 0.75 token/字符。结果向上取整，
/// 保证同输入同输出（预算判断不该有抖动）。
pub fn estimate(text: &str) -> usize {
    let mut cjk = 0usize;
    let mut latin = 0usize;
    let mut other = 0usize;
    for c in text.chars() {
        if is_cjk(c) {
            cjk += 1;
        } else if c.is_ascii_alphanumeric() || c.is_ascii_whitespace() {
            latin += 1;
        } else {
            other += 1;
        }
    }
    let tokens = cjk as f64 + latin as f64 / 4.0 + other as f64 * 0.75;
    tokens.ceil() as usize
}

/// 一条普通消息（user / assistant / system）的估算，含结构开销。
pub fn estimate_msg(text: &str) -> usize {
    estimate(text) + MSG_OVERHEAD
}

/// 一条 `tool` 结果消息的估算，含 `tool_call_id` 与角色开销。
pub fn estimate_tool_result(text: &str) -> usize {
    estimate(text) + TOOL_OVERHEAD
}

/// 一对 user/assistant 轮次的估算（历史累加用）。
pub fn estimate_turn(user: &str, assistant: &str) -> usize {
    estimate_msg(user) + estimate_msg(assistant)
}

pub(crate) fn is_cjk(c: char) -> bool {
    matches!(c as u32,
        0x3000..=0x303F       // CJK 标点
        | 0x3400..=0x4DBF     // 扩展 A
        | 0x4E00..=0x9FFF     // 基本区
        | 0xF900..=0xFAFF     // 兼容表意
        | 0xFF00..=0xFFEF     // 全角形式
    )
}

/// 模型 → 硬窗口。
///
/// 本地传输必须传 `Some(num_ctx)`（T2 会把 `ollama.rs` 里现在缺省的
/// `num_ctx = 0` 改成显式值）：本地模型的窗口是我们自己定的，模型名推不出来。
/// 云端传 `None`，按模型名匹配；匹配不上取 [`FALLBACK_WINDOW`]。
pub fn window_for(model: &str, local_ctx: Option<usize>) -> usize {
    if let Some(ctx) = local_ctx {
        return ctx.max(MIN_LOCAL_CTX);
    }
    let m = model.to_ascii_lowercase();
    if m.contains("deepseek") {
        DEEPSEEK_WINDOW
    } else if m.contains("claude") {
        CLAUDE_WINDOW
    } else if m.starts_with("gpt-") || m.contains("openai") {
        OPENAI_WINDOW
    } else {
        FALLBACK_WINDOW
    }
}
