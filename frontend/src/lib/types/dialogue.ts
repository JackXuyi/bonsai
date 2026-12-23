// Rust 命令的 payload 类型。字段名按 Rust serde 实际输出（snake_case），
// 以 ui/main.js 实际消费的字段为准，不确定的标 optional。
// 命令签名以 src-tauri/src/lib.rs generate_handler 为准，不凭记忆写。

// ── dialogue / session / prediction / consolidate ──
// ── dialogue（dialogue.rs DialogueOutcome）──────────────────────
export interface DialogueFilter {
  unconditional_affirmation?: boolean;
  hedged_disagreement?: boolean;
  /** W1：实质反对（气泡「它不同意」） */
  explicit_disagreement?: boolean;
}

/** 轮层失败（plan-retry T7）：kind 决定文案，不再靠字符串 includes。 */
export interface TurnFailure {
  kind: string;
  message: string;
  retryable: boolean;
}

export interface DialogueOutcome {
  reply: string;
  crisis?: boolean;
  /** None | "agenda_today"… | "mcp:<tool>" | "skill:<name>" | "builtin:memory_search"（spec-s3 + P3 内置工具） */
  tool?: string | null;
  model_used?: boolean;
  filter?: DialogueFilter;
  /** 本回合链路追踪 id（spec-s8），气泡「查看详情」入口 */
  turn_id?: number | null;
  /** 本轮失败：有值时气泡下方出失败行；401/429/超时各说各话 */
  failure?: TurnFailure | null;
  /** Personal Agent S1：如 `switch_cloud_do` */
  cta?: string | null;
  /** Personal Agent S2：办完汇报 */
  delivery?: { tool: string; line: string }[] | null;
  /** 结构化展示块（plan-chat-structured-display v2）：正文下的卡片；空省略 */
  blocks?: DisplayBlock[] | null;
}

/** 主动搭话手动触发的返回（spec-s8：文本 + trace turn id）。 */
export interface ProactiveReply {
  text: string;
  turnId: number;
}

/** 链路追踪单步（trace_steps 行，spec-s8）。 */
export interface TraceStep {
  seq: number;
  stepKind:
    | "user_input"
    | "crisis_check"
    | "tool_intent"
    | "summary_intent"
    | "context_budget"
    | "tools_truncated"
    | "llm_round"
    | "tool_call"
    | "json_retry"
    | "prose_retry"
    | "filter"
    | "plan_submit"
    | "step_state"
    | "retry"
    | "closing"
    | "fallback"
    | "task_resume"
    | "router_domains";
  title: string;
  prompt?: string | null;
  output?: string | null;
  argsJson?: string | null;
  summary?: string | null;
  outcome?: string | null;
  durationMs?: number | null;
  /** 当前输入（user message——不在 system prompt 里，v11 起每步自带） */
  userText?: string | null;
  ts: string;
}

/** 链路追踪回合主档 + 有序步骤（turn_trace 行，spec-s8）。 */
export interface TurnTrace {
  id: number;
  sessionId: string;
  userEventId?: number | null;
  assistantEventId?: number | null;
  kind: "model" | "tool" | "crisis" | "proactive";
  modelUsed: boolean;
  toolLabel?: string | null;
  filterReport?: string | null;
  durationMs?: number | null;
  /** 用户原文 / 最终回复（摘要卡显示；proactive 无 userText） */
  userText?: string | null;
  replyText?: string | null;
  /** plan-llm-call-trace P1：缺则 UI 隐藏 */
  promptTokensEst?: number | null;
  promptTokensActual?: number | null;
  completionTokens?: number | null;
  cacheReadTokens?: number | null;
  cacheWriteTokens?: number | null;
  ttftMs?: number | null;
  ttftSteps?: number | null;
  decodeMs?: number | null;
  decodeTokens?: number | null;
  droppedTurns?: number | null;
  errorKind?: string | null;
  attempts?: number | null;
  ts: string;
  steps: TraceStep[];
}

/** 对话页启动回放的单条消息（events 表 kind=dialogue 平铺行，旧→新）。 */
export interface DialogueBubble {
  id: number;
  ts: string;
  role: "user" | "assistant";
  content: string;
  /** 助手气泡的结构化展示块（Rust 历史查询带上；旧行无） */
  blocks?: DisplayBlock[] | null;
}

/** 网页搜索来源卡。字段已在 Rust 侧裁剪；这里只消费。 */
export interface WebHit {
  title: string;
  url: string;
  snippet: string;
}

/** 日程卡的只读展示项（不含 external_id / 出席名单等）。 */
export interface AgendaItem {
  title: string;
  start_at: string;
  end_at: string;
  all_day: boolean;
  calendar_name: string | null;
}

/** 引擎投影的展示块（plan-chat-structured-display v2）。 */
export type DisplayBlock =
  | { kind: "web_hits"; query: string; hits: WebHit[] }
  | { kind: "calendar_agenda"; day: "today" | "tomorrow"; items: AgendaItem[] }
  | { kind: "calendar_next"; item: AgendaItem | null }
  | { kind: "calendar_search"; query: string; items: AgendaItem[] };

/** 会话级统计（plan-session-stats v1；Rust SessionStats camelCase）。 */
export interface SessionStats {
  turns: number;
  steps: number;
  llmMs: number;
  toolMs: number;
  ttftMs: number;
  ttftSteps: number;
  decodeMs: number;
  decodeTokens: number;
  promptTokens?: number | null;
  completionTokens?: number | null;
  cacheRead?: number | null;
  cacheWrite?: number | null;
  /** 0–1；无法计算则 null → UI 隐藏 */
  cacheHitRate?: number | null;
  /** 0–100；无 context_budget 则 null */
  contextPct?: number | null;
  /** 最近一轮 context_budget：est = system + tools + messages（估算值） */
  contextEst?: number | null;
  contextUsable?: number | null;
  contextWindow?: number | null;
  /** 拆段估算；旧 trace 无此三字段 → null → UI 隐藏图例 */
  contextSystem?: number | null;
  contextTools?: number | null;
  contextMessages?: number | null;
  /** decode 合格时有值 */
  tps?: number | null;
}

/** 会话索引行（session.rs / sessions 表，plan-context.md §6.7）。
 *  `title` 空串 = 未命名（显示层兜「新对话」，后端不造中文占位串）。 */
export interface SessionRow {
  id: string;
  title: string;
  createdAt: string;
  updatedAt: string;
  archived: boolean;
  messageCount: number;
  digest?: string | null;
  digestUptoEventId?: number | null;
  /** 上次成功 C2 时的 digest upto（防抖）；缺省/null = 从未二次压缩 */
  digestSecondaryUpto?: number | null;
  workspace?: string | null;
  toolPreset?: string | null;
  /** ask | plan | do（plan-task-delivery M1） */
  runMode?: string | null;
  /** 写家族产物条数（M5 列表角标） */
  artifactCount?: number | null;
  /** 是否有进行中/可恢复计划（M5 列表角标） */
  hasActivePlan?: boolean | null;
}

// ── prediction（predict.rs）───────────────────────────────────
export interface PredictionAskedPayload {
  id: number;
  guess: string;
}

// ── memory（memory.rs consolidate 等）──────────────────────────
export interface ConsolidateResult {
  trigger: string;
  events_in_window: number;
  extracted: number;
  merged: number;
  contradicted: number;
  promoted: number;
  deleted: number;
  consumed: number;
}
