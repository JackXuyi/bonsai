// Rust 命令的 payload 类型。字段名按 Rust serde 实际输出（snake_case），
// 以 ui/main.js 实际消费的字段为准，不确定的标 optional。
// 命令签名以 src-tauri/src/lib.rs generate_handler 为准，不凭记忆写。

// ── agent（mcp_admin.rs / skill.rs / agent_tools.rs，spec-s2/s5/s4）──────
export interface ToolDescriptor {
  name: string;
  summary: string;
  detail: string;
  kind: "mcp" | "skill" | "builtin";
  remote: boolean;
  /** 权限档：read | ask | forbidden（缺省按 read）。 */
  access?: "read" | "ask" | "forbidden";
}

/** plan-mcp-parity M1 连接 live 状态 */
export type McpConnStatus =
  | "disconnected"
  | "connecting"
  | "ready"
  | "degraded"
  | "error";

export interface McpServerRow {
  id: string;
  name: string;
  transport: "stdio" | "http" | "sse";
  command?: string | null;
  args: string[];
  url?: string | null;
  headers: [string, string][];
  env: [string, string][];
  enabled: boolean;
  toolCount: number;
  toolCacheAt?: string | null;
  status: McpConnStatus;
  statusDetail?: string | null;
  /** plan-mcp-parity M4 */
  oauthClientId?: string | null;
  oauthScopes?: string | null;
  oauthStatus: string;
  envFile?: string | null;
}

export interface McpOAuthStatus {
  serverId: string;
  status: string;
  scope?: string | null;
  clientId?: string | null;
}

export interface McpOAuthStatusEvent {
  serverId: string;
  status: string;
  detail?: string | null;
}

export interface McpServerStatusEvent {
  id: string;
  status: McpConnStatus;
  detail?: string | null;
}

export interface McpLogEntry {
  id: number;
  at: string;
  serverId?: string | null;
  serverName?: string | null;
  kind: string;
  level: string;
  message: string;
}

/** plan-mcp-parity M2：对话 Available Tools */
export interface McpEnabledTool {
  name: string;
  summary: string;
  detail: string;
  access: string;
  remote: boolean;
}

export interface McpEnabledServer {
  id: string;
  name: string;
  transport: string;
  remote: boolean;
  connected: boolean;
  tools: McpEnabledTool[];
}

/** plan-mcp-parity M3：Resources / Prompts */
export interface McpResourceItem {
  uri: string;
  name: string;
  description?: string | null;
  mimeType?: string | null;
}

export interface McpPromptArg {
  name: string;
  title?: string | null;
  description?: string | null;
  required: boolean;
}

export interface McpPromptItem {
  name: string;
  title?: string | null;
  description?: string | null;
  arguments: McpPromptArg[];
}

export interface McpResourceQuote {
  uri: string;
  text: string;
  truncated: boolean;
}

export interface McpPromptRender {
  name: string;
  text: string;
}

export interface McpProtocolServer {
  id: string;
  name: string;
  transport: string;
  connected: boolean;
  resources: McpResourceItem[];
  prompts: McpPromptItem[];
}

export interface McpProtocolNoticeEvent {
  kind: string;
  message: string;
  serverId?: string | null;
  serverName?: string | null;
}

/** plan-mcp-parity v2 M1：form elicitation */
export interface McpElicitProp {
  type?: string;
  title?: string;
  description?: string;
  enum?: string[];
  default?: unknown;
  format?: string;
  minimum?: number;
  maximum?: number;
  sensitive?: boolean;
  oneOf?: { const?: string; title?: string }[];
}

export interface McpElicitSchema {
  type?: string;
  title?: string;
  description?: string;
  required?: string[];
  properties?: Record<string, McpElicitProp>;
}

export interface McpElicitationEvent {
  id: number;
  mode: string;
  message: string;
  schema: McpElicitSchema;
  url?: string | null;
  host?: string | null;
  serverId?: string | null;
  serverName?: string | null;
  waitSecs: number;
}

/** plan-mcp-parity v2 M2：roots 确认 */
export interface McpRootsRequestEvent {
  id: number;
  serverId?: string | null;
  serverName?: string | null;
  suggested: string[];
  waitSecs: number;
}

export interface ToolImageRef {
  mime: string;
  relPath: string;
  remote: boolean;
}

/** plan-capability-market/v1 */
export type MarketInstallState =
  | "not_installed"
  | "installed_disabled"
  | "installed_enabled"
  | "update_available"
  | "local_present";

export type MarketLocalOrigin =
  | "market"
  | "manual"
  | "discover"
  | "remote_url"
  | "auto_extract"
  | "builtin";

export interface MarketInstallSpec {
  transport?: string | null;
  command?: string | null;
  args?: string[];
  envKeys?: string[];
  requiresUserFields?: string[];
  url?: string | null;
  discoverHint?: boolean;
}

export interface MarketLocalRef {
  id: string;
  enabled: boolean;
  origin: MarketLocalOrigin;
  version?: string | null;
}

export interface MarketMergedItem {
  id: string;
  kind: "mcp" | "skill" | string;
  name: string;
  summary: string;
  tags: string[];
  risk: string;
  version: string;
  publisher: string;
  homepage?: string;
  install: MarketInstallSpec;
  state: MarketInstallState;
  local?: MarketLocalRef | null;
}

export interface MarketLocalCapability {
  kind: string;
  id: string;
  name: string;
  enabled: boolean;
  origin: MarketLocalOrigin;
  version?: string | null;
  draft: boolean;
}

export interface MarketCatalogView {
  catalogItems: MarketMergedItem[];
  localOnly: MarketLocalCapability[];
  source: "seed" | "cache" | "network";
  fetchedAt?: string | null;
  refreshError?: string | null;
}

export interface MarketInstallResult {
  marketId: string;
  kind: string;
  localId: string;
  enabled: boolean;
}

export interface SkillView {
  id: string;
  name: string;
  description: string;
  enabled: boolean;
  valid: boolean;
  errorCode?: string | null;
  /** 自动提取草稿（plan-skill-auto-extract）。 */
  autoExtracted?: boolean | null;
  autoSource?: string | null;
  autoConfidence?: number | null;
  /** M3：启用后注入对话次数。 */
  autoUseCount?: number | null;
  /** 自动草稿的硬约束，最多 3 条。 */
  autoConstraints?: string[] | null;
}

export interface SkillAutoCandidate {
  taskId: string;
  goal: string;
  status: string;
  okTools: number;
  explicit: boolean;
  /** 折叠后的工具签名。 */
  chainKey: string;
  /** 显式固化 / 模型提炼。 */
  reason: string;
}

export interface SkillExtractResult {
  id?: string;
  name?: string;
  skipped?: boolean;
  reason?: string;
  /** M5：合并改写已有自动包。 */
  updated?: boolean;
}

/** 技能预览：元信息 + 全文 + 已加载引用（skill_read）。 */
export interface SkillRefView {
  name: string;
  content: string;
}

export interface SkillDetail {
  id: string;
  name: string;
  description: string;
  /** frontmatter `version:`；缺省 null/undefined，预览显示「—」 */
  version?: string | null;
  body: string;
  refs: SkillRefView[];
  enabled: boolean;
  sizeBytes: number;
}

/** 手写创建技能包的入参（skill_create）。 */
export interface SkillCreateInput {
  id: string;
  name: string;
  description: string;
  body: string;
}

export interface ToolCallRecord {
  id: number;
  ts: string;
  tool: string;
  action: string;
  outcome: string;
  resultStatus?: string | null;
  paramsSummary?: string | null;
  promptTrace?: string | null;
  remote: boolean;
  durationMs?: number | null;
  /** 关联任务卡 id；旁路审计行常为空。 */
  taskId?: string | null;
}

export interface McpSaveInput {
  id?: string;
  name: string;
  transport: "stdio" | "http" | "sse";
  command?: string | null;
  args?: string[];
  url?: string | null;
  headers?: [string, string][];
  env?: [string, string][];
  oauthClientId?: string | null;
  oauthScopes?: string | null;
  envFile?: string | null;
  oauthClientSecret?: string | null;
}

// ── 本机 MCP 自动发现（mcp_discover.rs，spec-s2 §6）──────────────
export interface DiscoveredServer {
  name: string;
  transport: "stdio" | "http";
  command?: string | null;
  args: string[];
  url?: string | null;
  /** 已脱敏（后端 mask_secrets），导入走后端重扫，前端不带明文。 */
  headers: [string, string][];
  env: [string, string][];
  source: string;
  signature: string;
  imported: boolean;
}

export interface McpImportReport {
  inserted: number;
  skipped: number;
}

// ── 计划进度（plan-planning.md §4.2 / §5.6，T6）────────────────
/** 落库契约（Rust `PlanJson`，嵌套字段保持 snake_case）。 */
export interface PlanStepRow {
  seq: number;
  intent: string;
  tool_hint?: string;
  status?: string;
  attempts?: number;
  tool_call_id?: number | null;
}

export interface PlanJsonRow {
  version?: number;
  goal: string;
  steps: PlanStepRow[];
  replans?: number;
}

/** `plan_list` 行（Rust `TaskRow`，camelCase）。 */
export interface PlanTaskRow {
  id: string;
  createdAt: string;
  goal: string;
  status: string;
  toolCalls: number;
  finalReply?: string | null;
  plan?: PlanJsonRow | null;
  planMode: string;
  cancelReason?: string | null;
  confirmMode: string;
  /** Phase 3 A1 */
  resumeCursor?: number | null;
  interruptKind?: string | null;
  resumable?: boolean;
}

/** `task_resume` / `task_reentry_choice` 返回。 */
export interface ResumePrepareResult {
  taskId: string;
  outcome: string;
  resumeCursor?: number | null;
  message: string;
  lastSafeSeq: number;
}

/** P3-5 `job_list` 行（Rust `JobRow`，camelCase）。 */
export interface JobRow {
  id: string;
  name: string;
  scheduleKind: string;
  scheduleExpr: string;
  enabled: boolean;
  lastRunAt?: string | null;
  lastStatus?: string | null;
  consecutiveFails: number;
  payloadJson: string;
}

/** 步骤态：库/事件里是 `done|skipped|failed` 与 `ok|denied|error` 两套，
 *  统一收敛到这一组（store 里映射，组件只认这一份）。 */
export type PlanStepStatus =
  | "pending"
  | "running"
  | "done"
  | "failed"
  | "skipped";

/** 面板视图模型：id/goal 来自 tasks，steps 由 plan_json + task_step 合并。 */
export interface PlanStepView {
  seq: number;
  intent: string;
  toolHint: string;
  status: PlanStepStatus;
  attempts: number;
  toolCallId?: number | null;
}

export interface PlanProgress {
  id: string;
  goal: string;
  /** tasks.status：running / done / failed / canceled / interrupted */
  status: string;
  cancelReason?: string | null;
  steps: PlanStepView[];
  /** Phase 3 A1：面板「恢复」 */
  resumable?: boolean;
  resumeCursor?: number | null;
  interruptKind?: string | null;
}
