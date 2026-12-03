# plan-llm-call-trace v1 — 对话 LLM 调用收口与 `/trace` 观测面升级

| 文档信息 | 内容 |
|---|---|
| 版本 | **v1** |
| 日期 | 2026-12-03 |
| 状态 | **P0+P1 已实施**（P2 登记项仍待做） |
| 上游 | [`plan-message-trace.md`](../../plan-message-trace.md) + [`spec-s8-message-trace`](../../specs/agent/spec-s8-message-trace.md)；[`plan-session-stats/v1`](../../plan-session-stats/v1/index.md)；[`plan-retry.md`](../../plan-retry.md)；[`plan-planning.md`](../../plan-planning.md)；[`plan-context/v1`](../../plan-context/v1/index.md)；AGENTS「信任边界 / 本地优先 / 事实来源单一 / 模型调用 / 单文件 ≤700」 |
| 定位约束 | 旁路观测、不进气泡；D1 全量不截断；本地零 `tools[]`；不平行第二套追踪表；指标权威在 Rust |
| 一句话 | 把对话内每次模型 HTTP 收进统一 `LlmCall`（对齐 `call_backend_with_trace`），修齐 usage/失败/耗时；`/trace` 详情页读出 token·TTFT·失败类，并补齐步骤可读交互 |

---

## 0. 已裁决（本版按推荐锁定）

| ID | 议题 | 裁决 | 理由 |
|---|---|---|---|
| **D1** | `llm_ms` 口径 | **凡真实 HTTP 模型腿都计入**（`llm_round` + `plan_submit` + `router_domains`） | 统计条与墙钟对齐；计划/路由不再「隐形烧 token」 |
| **D2** | 本轮范围 | **P0 写路径收口 + P1 详情页读侧与 UI** | 列已写入却读不出是半成品；与 session-stats §5.3 债务一次清 |
| **D3** | 云端 tools 成功步 `output` | **正文优先**；`tool_calls` JSON 旁挂 `summary`（**不改 schema**） | 消除展开只见 `"[]"`；摘要卡 `reply_text` 仍是整轮终稿权威 |
| **D4** | 文档 | 本目录为权威方案；实施按里程碑合入，不覆盖本文 | AGENTS §7 |

**仍不改**：D1 全量永久保留；过程不进气泡；后台腿（抽取/巩固/预测）本轮不做；不引入 `tracing` crate；不做云端 tools 流式（TTFT 缺口记 P2）。

---

## 1. 为何要动

| 事实 | 含义 |
|---|---|
| 直答唯一完整范本 `call_backend_with_trace` | usage + TTFT + `kind=… attempts=… detail` 齐 |
| 云端主循环手写 `llm_round` + `note_usage_tick` | 计划轮/路由轮 **漏 usage**；error 无 detail |
| 成功 tools 轮 `output` 常为 tool JSON / `"[]"` | `/trace` 展开看不到本跳正文 |
| `turn_trace` 已有 token/TTFT/`error_kind` 列 | `turn_trace_get` **不 SELECT**；详情页看不见 |
| 前端 `stepKind` 缺 `closing`/`fallback`/`task_resume`/`router_domains` | 落灰色中性点，无专用展开 |
| 无统一「调模型 + 记 TraceRecorder」入口 | 新路径易再漏埋点 |

根因：观测权威在 `TraceRecorder`，但 **调用点未强制经过同一入口**。

---

## 2. 目标与非目标

### 2.1 目标

| # | 目标 | 验收直觉 |
|---|---|---|
| G1 | 对话内凡模型 HTTP 必经 `LlmCall` | 计划/路由/主循环/直答/总结/解读/主动搭话无散落直调 |
| G2 | usage / 失败 detail / 耗时记账一致 | 同轮 `prompt_tokens_actual` 含 plan+router；失败步可区分 401/502 |
| G3 | `llm_ms` 含全部模型腿（D1） | 会话统计「模型用时」≥ 各 `plan_submit`+`router_domains`+`llm_round` 之和 |
| G4 | `/trace` 摘要卡展示本轮 token·TTFT·error | 有数据才显示 pill；本地无 usage 诚实隐藏 |
| G5 | 步骤展开可读：正文 / tool_calls / 计划 / 路由 / 收尾 | 云端多跳不再只见空数组 |
| G6 | 交互保留 D2：时间常驻；复制/详情 hover；键盘可达 | 不推翻 `plan-message-trace` |

### 2.2 非目标

- 不做会话级 trace 时间线 / 检索页 / 导出（仍归 data-portability / observability）。
- 不改 `tool_calls` 审计职责；`AgentKit::trace()` 短标签 ≠ 全文 prompt。
- 不把过程塞回 `chatStore.messages`。
- 本轮不做后台 `job_trace`、不做 Ollama `eval_count`、不做云端 tools SSE。
- 成功路径不向 `bonsai.log` 打全文 prompt（避免与 SQLite D1 双写膨胀）。

---

## 3. 核心抽象：`LlmCall`

新建 `src-tauri/src/dialogue/llm_call.rs`（同层；不另造 crate）。

### 3.1 契约

```text
LlmCall::plain(...)      → DialogueBackend reply* / 流式
LlmCall::with_tools(...) → ChatClient::chat_with_tools
         ↓
   清残留 → 计时(+TTFT) → 调传输 → add_usage → 规范化 output
         → rec.{llm_round|plan_round|router_round} → 可选 stats_tick
```

```rust
pub(crate) enum LlmStepKind {
    LlmRound,       // → rec.llm_round；计入 llm_ms
    PlanSubmit,     // → rec.plan_round；计入 llm_ms（D1）
    RouterDomains,  // → rec.router_round；计入 llm_ms（D1）
}

pub(crate) struct LlmCallResult {
    pub text: String,
    pub tool_calls: Vec</* 现有类型 */>,
    pub usage: Option<LlmUsage>,
    pub failure: Option<Failure>,
    pub timing: CallTiming,   // wall; ttft/decode 仅流式有
    pub outcome: &'static str // answered | tool_calls | error | interrupted | …
}
```

封装内固定：

1. `take_failure` / `take_usage` 清串轮残留  
2. 墙钟；流式记首 token / decode（≥200ms 且 completion>0 才进 TPS）  
3. `rec.add_usage`；流式 `add_stream_timing`  
4. **error output**：`kind={k} attempts={n} {detail}`（与直答一致）  
5. **成功 tools 且有 content（D3）**：`output = content`；`summary = tool_calls_json`（可空 `[]`）  
6. **成功 tools 且无 content**：`output = tool_calls_json`；`summary` 可空（兼容旧展开）  
7. `stats_tick` 合并今日 `note_usage_tick`（调用方不再手写 `add_usage`）

### 3.2 `TraceRecorder` 小改（D1）

`push_step` 对 `plan_submit` / `router_domains` 与 `llm_round` 一样累加 `llm_ms`。  
会话 fold SQL（若按 `step_kind='llm_round'` 过滤）**同步**改为三种 kind 之和，避免写侧与 fold 分叉。

### 3.3 迁入调用点（P0）

| 原位置 | 迁入 |
|---|---|
| `turn::call_backend_with_trace` | `LlmCall::plain`（可保留薄包装别名） |
| `cloud_loop` 主循环 4 处 + 计划轮 | `LlmCall::with_tools` |
| `cloud_router::maybe_run_router` | `LlmCall::with_tools` + `RouterDomains` |
| `local_legs::summarize_tool_result` | `LlmCall::plain` |
| `summary_turn` / `proactive_text` | `LlmCall::plain` |

禁止：上述路径再直接 `client.chat_with_tools` / 手写 `rec.add_usage`。

---

## 4. 数据读侧（P1，无 schema bump）

列已在 `turn_trace`（v15–v23）。本轮只改 **SELECT + 类型 + UI**。

### 4.1 `TurnTrace` 增补字段（camelCase wire）

| 字段 | 来源列 | UI |
|---|---|---|
| `promptTokensEst` | `prompt_tokens_est` | 摘要「估 N tok」；有 actual 时次要 |
| `promptTokensActual` | `prompt_tokens_actual` | 摘要「入 N」 |
| `completionTokens` | `completion_tokens` | 摘要「出 N」 |
| `cacheReadTokens` / `cacheWriteTokens` | 同名列 | 有则「缓存读/写」；算命中率与 strip 同公式 |
| `ttftMs` / `ttftSteps` | 同名列 | 有腿则「首 token 均 Xs」 |
| `decodeMs` / `decodeTokens` | 同名列 | 合格则展示 tok/s |
| `droppedTurns` | `dropped_turns` | 有丢轮则徽标 |
| `errorKind` / `attempts` | 同名列 | 失败轮红徽标 |

缺数据 → **隐藏** pill（与 session-stats 一致，不装数）。

### 4.2 步骤展示约定（D3 + 类型补齐）

`TraceStep.stepKind` 联合类型补：

- 保留兼容：`tool_intent` / `prose_retry`（已无写入点）
- 新增：`closing` | `fallback` | `task_resume` | `router_domains`

| step_kind | 折叠 hint | 展开 |
|---|---|---|
| `llm_round` | 首行 output（正文或错误串） | Prompt 分段 + Output；若 `summary` 含 tool_calls JSON → 「本跳工具调用」块 |
| `plan_submit` | 目标 goal | 现有计划卡 |
| `router_domains` | outcome + domains 摘要 | prompt + output |
| `closing` / `fallback` / `retry` | outcome | output 全文 |
| `task_resume` | ready | 挂载任务摘要 |
| `tool_call` / `step_state` / … | 维持现状 | 维持现状 |

---

## 5. 交互流

### 5.1 入口（不变骨架）

```text
聊天气泡（assistant，非流式中）
  └─ MessageActions
       ├─ 时间（常驻灰字）
       ├─ 复制（hover / focus-within）
       └─ 查看详情 →（hover / focus-within）
            ├─ 有 turnId  → /trace?turn={id}
            └─ 仅有 eventId → invoke turn_trace_find_by_event
                               → /trace?turn={id} 或「没有留下记录」
```

约束（已裁决，维持）：

- 流式进行中 **不渲染** 操作条  
- 危机 / 上线前消息无 turn → 空态文案不变  
- 主动搭话有 `turnId` 时可进详情（`kind=proactive`）

### 5.2 详情页信息架构

```text
SecondaryChrome「生成链路」
└─ TraceView
    ├─ 摘要卡 TraceSummary（升级）
    │    ├─ 行1：kind 徽标 · toolLabel · 总耗时 · 过滤 · error（若有）
    │    ├─ 行2：观测 pills（token / TTFT / TPS / 丢轮）——有则显示
    │    ├─ 行3：用户原文（可折叠长文）
    │    ├─ 行4：最终回复（可折叠长文）
    │    └─ 行5：时间 · 步数 · sessionId
    └─ TraceTimeline
         └─ 每步 TraceNode（点色 + 卡 + 可选展开）
```

### 5.3 步骤交互

| 动作 | 行为 |
|---|---|
| 点击可展开卡 / Enter | 切换开合；caret ▸/▾ |
| 展开 llm_round | 默认先看到 **Output（正文）**；其下可再折 Prompt；有 tool_calls 则第三块 |
| 展开失败 llm_round / retry | 全文 error 串；红点 + outcome「出错」 |
| 复制块内 PreBlock | 复制该块；**失败须 toast**（修今日静默吞错） |
| 键盘 | 卡可 Tab 聚焦；按钮有可见 focus |

不做：步骤筛选器、跨 turn 翻页、页内编辑、把步骤「应用到对话」。

### 5.4 与会话统计条的关系

```text
Composer 底 Stats strip  ──只读 fold──► 多轮聚合
/trace 摘要卡            ──只读单行──► 本 turn_trace 列
字段语义同一字典（plan-session-stats §3）；禁止前端两套文案公式。
```

---

## 6. UI Wireframe

### 6.1 气泡操作条（现状确认，不改布局）

```text
┌─────────────────────────────────────────────┐
│ 助手回复正文…                                 │
│                                              │
│  14:32                    [复制] [查看详情 →] │  ← 后两者 hover/focus 浮现
└─────────────────────────────────────────────┘
```

### 6.2 `/trace` 摘要卡 — 成功云端工具轮（有 usage）

```text
┌─ 生成链路 ──────────────────────────────────┐
│                                              │
│  ┌─ summary card ─────────────────────────┐  │
│  │ [模型回合]  builtin:memory_search  3.2s │  │
│  │ [过滤通过]                              │  │
│  │                                         │  │
│  │  入 12.4k · 出 386 · 缓存命中 41%        │  │  ← P1 新增 pills
│  │  首 token 均 420ms · 38 tok/s · 丢 2 轮 │  │
│  │                                         │  │
│  │  用户：下周两场会分别在哪…                │  │
│  │  回复：下周二下午在 A 厅，周三…           │  │
│  │  今天 14:32 · 11 步 · 会话 abc123        │  │
│  └─────────────────────────────────────────┘  │
│                                              │
│  ● 用户输入                          —       │
│  ● 危机检查 · 未命中                 —       │
│  ● 上下文预算 · 已压缩               —       │
│  ● 域路由 · ok                     180ms     │  ← 可展开
│  ● 规划轮 · submitted              620ms     │
│  ● 云端工具轮 #1 · 有工具调用       1.1s  ▸  │
│  ● 工具调用 · memory_search · 成功  40ms     │
│  ● 云端工具轮 #2 · 有输出           900ms ▸  │
│  ● 过滤 · 通过                       —       │
└──────────────────────────────────────────────┘
```

### 6.3 摘要卡 — 失败轮（有 error_kind）

```text
┌─ summary card ─────────────────────────────┐
│ [模型回合]  总耗时 8.1s  [失败 Auth] ×3     │  ← errorKind + attempts
│                                             │
│ （无 token pills — provider 未返回 usage）   │
│                                             │
│ 用户：帮我改这段配置…                        │
│ 回复：（无）                                 │
│ 今天 15:01 · 6 步 · 会话 …                  │
└─────────────────────────────────────────────┘
```

### 6.4 摘要卡 — 本地直答（无 usage）

```text
┌─ summary card ─────────────────────────────┐
│ [模型回合]  1.8s  [过滤通过]                 │
│                                             │
│ 首 token 均 210ms                           │  ← 仅有流式计时；无 tok/s
│ （不显示 入/出/缓存 — 诚实隐藏）              │
│                                             │
│ 用户：…   回复：…                            │
└─────────────────────────────────────────────┘
```

### 6.5 `llm_round` 展开 — 正文优先（D3）

```text
● 云端工具轮 #2 · 有输出              900ms  ▾
  ┌─ detail ─────────────────────────────────┐
  │ ▼ Output                                 │
  │   下周二下午在 A 厅，周三线上…              │  ← output = content
  │                                          │
  │ ▶ Prompt（ToolMsg[] 分段）                │  ← 默认折起可开
  │                                          │
  │ ▶ 本跳工具调用                            │  ← summary 解析出的 JSON
  │   （本跳无调用时可整块隐藏）                │
  │                                          │
  │ [复制 Output]                             │
  └──────────────────────────────────────────┘
```

工具调用跳（`outcome=tool_calls`，无散文）：

```text
● 云端工具轮 #1 · 有工具调用          1.1s  ▾
  ┌─ detail ─────────────────────────────────┐
  │ ▼ 本跳工具调用                            │
  │   [{ "tool": "memory_search", ... }]     │  ← output 回落 tool JSON
  │ ▶ Prompt                                 │
  └──────────────────────────────────────────┘
```

### 6.6 新增 kind 着色（时间线点）

| kind | tone | 说明 |
|---|---|---|
| `router_domains` | `tone-plan` 或中性偏蓝 | 与计划同族「编排」 |
| `closing` | `tone-warn` | 收尾请求 |
| `fallback` | `tone-warn` | 本地拼装 |
| `task_resume` | `tone-ok` | 续跑就绪 |
| 失败 outcome | `tone-bad` 覆盖 | 维持现状 |

### 6.7 空态 / 加载（维持文案）

```text
加载：  链路读取中…
缺失：  没有留下记录 / 上线前无记录
错误：  链路读取失败 / 本地数据库读取出错了
```

---

## 7. 里程碑与验收

### T0 — `LlmCall` + 直答迁入

- [ ] `dialogue/llm_call.rs`；`call_backend_with_trace` 变薄包装  
- [ ] `trace_lock` / 直答相关单测绿  

### T1 — 云端循环 / 计划 / 路由收口（P0）

- [ ] 主循环 + plan + router 均走 `with_tools`；删除手写 `note_usage_tick`  
- [ ] 计划/路由成功后 `prompt_tokens_actual` 有累加  
- [ ] 云端失败步 output 含 `detail`  
- [ ] `llm_ms` 含 plan/router（单测锁 fold 或 recorder 累加）  
- [ ] summary / local_legs / proactive 走 `plain`  

### T2 — 读侧 + 摘要 pills（P1）

- [ ] `turn_trace_get` SELECT 新列；TS `TurnTrace` 对齐  
- [ ] TraceView 摘要卡按 §6 wireframe 渲染；缺数据隐藏  
- [ ] vitest：有/无 usage、失败徽标  

### T3 — 步骤 UI（P1）

- [ ] `stepKind` 联合类型补齐；tone 表更新  
- [ ] `llm_round` 展开：Output 优先 + Prompt + 可选 tool_calls 块（D3）  
- [ ] PreBlock 复制失败 toast  
- [ ] 未知 kind 仍中性灰，不炸  

### 质量门

- Rust：`pnpm check`；相关 `pnpm test` / `cargo test`  
- 前端：`npx tsc --noEmit`；`npm run test`；改组件时 `npm run lint`  
- 手写源文件 ≤700 行；`cloud_loop` 迁出后宜净减行数  

---

## 8. 风险与缓解

| 风险 | 缓解 |
|---|---|
| 封装过厚 | 只收「调用+记 trace」；计划门控/工具执行留原处 |
| D3 改 output 破坏旧前端假设 | 展开逻辑兼容：`summary` 无可解析 JSON 则不渲染工具块；单测锁两种形状 |
| `llm_ms` 口径变大导致 strip「变慢」 | 属纠偏；在 PR 说明与 session-stats 字典同步一句 |
| usage 双计 | 封装外禁止 `add_usage`；code review / 单测 |
| 文件超 700 | 新文件承载逻辑；禁止无意义拆抽象层 |

---

## 9. P2 登记（本版不做）

| 项 | 说明 |
|---|---|
| 云端 `chat_with_tools` 流式 | 工具回合才有真 TTFT |
| Ollama `eval_count` | 本地 tok/s |
| 传输层成功 HTTP 一行 debug | 与 trace 字段子集对齐 |
| 后台 `job_trace` | 抽取/巩固另产品面 |
| `/trace` 步骤筛选 / 相邻 turn 导航 | 体验增强，非观测正确性 |

---

## 10. 文件落点

| 动作 | 路径 |
|---|---|
| 新增 | `src-tauri/src/dialogue/llm_call.rs`；必要单测 |
| 改（P0） | `turn.rs`、`cloud_loop.rs`、`cloud_router.rs`、`local_legs.rs`、`summary_turn.rs`、`proactive.rs`、`trace.rs`；session fold 若按 kind 过滤 |
| 改（P1） | `memory/db/chat.rs`（SELECT）；`frontend/.../dialogue.ts`；`TraceView.tsx`；`TraceTimeline.tsx`；`TraceStepCard.tsx`；`trace.css`；相关 vitest |
| 文档 | 本文；实施后可在 [`plan-session-stats/v1`](../../plan-session-stats/v1/index.md) 加一句「单轮读侧已由 plan-llm-call-trace 补齐」（纠错级补丁或下一版，避免覆写历史正文） |

---

## 11. 修订记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-12-03 | 初版：按推荐锁定 D1–D4；P0+P1；D3 正文优先；补交互流与 UI wireframe |
