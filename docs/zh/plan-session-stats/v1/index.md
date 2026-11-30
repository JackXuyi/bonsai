# plan-session-stats v1 — Composer 底部会话统计条（DeepSeek harness 对标）

| 文档信息 | 内容 |
|---|---|
| 版本 | **v1** |
| 日期 | 2026-11-30 |
| 状态 | **P0+P1 已实施**（P2 待做） |
| 上游 | [`plan-context.md`](../../plan-context.md)（T7 usage / `prompt_tokens_*`）；[`plan-message-trace.md`](../../plan-message-trace.md) + [`spec-s8-message-trace`](../../specs/agent/spec-s8-message-trace.md)；[`plan-task-card.md`](../../plan-task-card.md)；[`plan-chat-first-ui/v3`](../../plan-chat-first-ui/v3/index.md)；AGENTS「信任边界 / 本地优先 / 事实来源单一 / 耗时异步」 |
| 外部对标 | [DeepSeek harness `session-stats`](https://github.com/deepseek-ai/deepseek-harness/blob/master/packages/session/session-stats/README.md)；cache hit 语义见 [Discussion #9091](https://github.com/deepseek-ai/deepseek-harness/discussions/9091)；TPS 虚高陷阱见 [#7960](https://github.com/deepseek-ai/deepseek-harness/discussions/7960)、[#9408](https://github.com/deepseek-ai/deepseek-harness/discussions/9408) |
| 定位约束 | 指标权威在 Rust；默认不上云、无隐式遥测；不平行第二套统计；前端不可信；本地无 usage/cache 字段时**隐藏** pill，不装数据 |
| 一句话 | Composer 底栏展示会话级轮/步、耗时、TTFT、TPS、token 与缓存命中；权威 fold 来自 `turn_trace` / `trace_steps` + provider `usage`，UI 只消费 |

---

## 0. 一句话结论

参考 DeepSeek harness 的 **stats strip + 会话统计弹层**，在 bonsai 对话 Composer 底部增加只读观测面。数字来自对已落库 step 边界的**纯折叠**（必要时辅以流式 Channel 增量），**不**移植 DSH projection registry，**不**把工具审计 `cache_hit` 当成 prompt cache 命中率。

---

## 1. 现状锚点（实测）

| 现状 | 位置 | 对方案的约束 |
|---|---|---|
| Composer 浮于 `ChatPane` 底；无会话指标条 | `frontend/src/components/chat/Composer.tsx`、`ChatPane.tsx` | 挂载点明确：`.composer-dock` 内 toolbar 下方 |
| 流式 Channel 仅 `delta` / `task_step` / `turn_done` / `turn_error` | `useChat.ts` `StreamMsg`；`dialogue/commands.rs` | 实时 TTFT/TPS/进度需扩事件或前端近似；P0 可只读结束后数据 |
| `DialogueOutcome` 无 timing / usage | `dialogue/types.rs`、`frontend/src/lib/types/dialogue.ts` | 指标不塞进 outcome 正文语义；独立 stats 载荷 |
| `turn_trace.duration_ms` + `trace_steps.duration_ms`（`llm_round` / `tool_call` 等） | `dialogue/trace.rs`、`memory/db/chat.rs`、`/trace` TraceView | P0 可聚合轮/步/分段耗时，无需新表 |
| schema 已有 `prompt_tokens_est` / `prompt_tokens_actual` / `dropped_turns` | `schema_sql.rs`（v15）；`plan-context` T7 | **列在、写入缺**：`trace_turn_persist` INSERT **未含**这三列 |
| 云端 SSE usage 末帧被解析器丢弃（历史债） | `llm/cloud.rs`；`plan-context.md` §1 | P1 必须接 `usage` 才能真 TPS / cache |
| 工具审计 `result_status = "cache_hit"` | `mcp_admin/runtime.rs` | **语义不同**（工具结果缓存）≠ prompt/KV cache；**禁止**用作底栏「缓存命中 %」 |
| `context_budget` 步 output 含 `est=` / `usable=` | trace 埋点 | 进度 % 可解析；尚无会话级 API |
| `CLOUD_REQUEST_CAP` / `CLOUD_TOOL_CALL_CAP` = 32 | `dialogue/cloud_util.rs` | 可选「请求进度」；非 DSH 原 pill，本版进度优先用 **上下文占用** |
| 人格评测 `persona/eval` harness | `src-tauri/src/persona/eval/` | **无关**；命名勿混用 |
| `SCHEMA_VERSION = 21` | `memory/db/schema.rs` | 本方案若加列 → 升 **22**（见 §7） |

---

## 2. 目标与非目标

### 2.1 目标

| # | 目标 | 验收直觉 |
|---|---|---|
| G1 | Composer 底出现 stats strip：轮/步·TPS、总 tok·缓存命中、上下文 % | 视觉对齐截图结构，贴合现有 composer 气质 |
| G2 | 点击左侧 pill 打开「会话统计」弹层：模型用时、工具用时、首 token 平均、输出速度 | 字段语义与 §3 一致 |
| G3 | 指标权威在 Rust fold；前端不自己发明第二套公式 | 同会话 reload 后数字与 DB 一致（P2） |
| G4 | 缺数据诚实降级：无 usage → 无 TPS/总 tok 真值；无 cache 字段 → 隐藏缓存 pill | 本地模式不假装 DeepSeek 账单语义 |
| G5 | 采集与展示默认本机；**MUST NOT** 默认上传 / 静默云调用 | 符合 AGENTS §2 |

### 2.2 非目标

- 不移植 DSH `@deepseek-ai/dsh-session-stats` / projection registry / 完整 event log。  
- 不做计费账单页、日维度 ledger（可后接 observability 导出）。  
- 不把 `tool_calls.result_status=cache_hit` 映射为「缓存命中 %」。  
- 不在前端用字符长度冒充官方 tok/s（若做估算须标「估」且默认不进主 pill）。  
- 不改 `/trace` 详情页主职责；strip 与 trace **共用字段定义**，不平行文案语义。  
- 不混入 `persona/eval` 评测 harness。

---

## 3. 指标定义（权威字典）

对齐 DSH `sessionStats` 字段名（wire 可用 snake_case）；bonsai 会话范围 = 当前 `session_id` 的 durable log（`turn_trace` + `trace_steps`），**非**当前视口消息条数。

| 字段 | 含义 | 计入规则 | 展示 |
|---|---|---|---|
| `turns` | 轮 | 至少有一条**闭合** step 的 `turn_trace` 行；空/拒绝轮不计 | `N 轮` |
| `steps` | 步 | 闭合的 `trace_steps`（`ok`/`error`/`denied`/取消等价均计）；崩溃恢复后补记的闭合步也计 | `M 步` |
| `llm_ms` | 模型用时 | Σ `step_kind = llm_round` 的 `duration_ms`（有组装消息或等价 LLM 墙钟的步） | 弹层「模型用时」 |
| `tool_ms` | 工具调用用时 | Σ `step_kind = tool_call` 的 `duration_ms`（或配对 tool 起止墙钟） | 弹层「工具调用用时」 |
| `ttft_ms` / `ttft_steps` | 首 token | 步内：**首个非空 text delta** − 该 LLM 请求开始；retry 不重置已记录的首 token | 弹层「首 token 平均」= `ttft_ms / ttft_steps`（无步则 —） |
| `decode_ms` / `decode_tokens` | 解码 | 仅同时具备 first-token 与**合法** provider `usage.completion`（或 output）的步；TPS = `decode_tokens / decode_ms * 1000` | strip `tok/s`；弹层「输出速度」 |
| `prompt_tokens` | 输入 | Σ provider `prompt_tokens`（有则 actual，否则可选 est 并标估） | 计入总 tok |
| `completion_tokens` | 输出 | Σ provider completion / output | 计入总 tok |
| `cache_read` / `cache_write` | 缓存桶 | 仅 provider 明确返回时（如 `prompt_tokens_details.cached_tokens`）；无则整段缺席 | — |
| `cache_hit_rate` | 缓存命中 | `cache_read / (prompt_uncached + cache_read + cache_write)`；分母为 0 → 隐藏 | strip `缓存命中 N%` |
| `context_pct` | 进度 | 本会话**最近一轮** `context_budget`：`est / usable`（夹紧 0–100）；无预算步 → 隐藏 | strip 圆环 `N%` |

### 3.1 TPS 守卫（MUST）

吸取 DSH 虚高：整块非流式 tool-args / 同毫秒多 chunk 会使 `decode_ms` 极短而 tokens 很大。

| 规则 | 要求 |
|---|---|
| 最短解码窗 | `decode_ms < 200` 的步**不计入** `decode_ms` / `decode_tokens` 会话合计（仍可计入 turns/steps/llm_ms） |
| 无 first-token | 不计 decode |
| 无合法 usage | 不计 decode；**禁止**用字符估 token 填官方 TPS |
| 展示 | 合计无合格步 → strip 不显示 `tok/s`（或显示 —），不显示荒诞五六位数 |

### 3.2 与工具 `cache_hit` 的边界

| 概念 | 来源 | 用途 |
|---|---|---|
| Prompt / KV cache hit | provider `usage` 缓存桶 | 底栏「缓存命中 %」 |
| 工具结果 cache_hit | `tool_calls.result_status` | 工具审计 / MCP；**不进**本 strip |

---

## 4. 产品形态

### 4.1 Strip 与弹层

```text
┌─ composer-dock ─────────────────────────────────────────────┐
│  InlineApprovalBar / ChatPet / textarea / toolbar …          │
│  ┌ SessionStatsStrip ─────────────────────────────────────┐ │
│  │ ⏱ N 轮 M 步 · K tok/s │ 🗄 X tok · 缓存命中 P% │ ◯ Q% │ │
│  └────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
         ↑ 点击左侧（或整条可点区）→ Popover

┌ 会话统计 ──────── N 轮 M 步 ──┐
│ 模型用时          mm 分 ss 秒   │
│ 工具调用用时      mm 分 ss 秒   │
│ 首 token 平均     x.x 秒        │
│ 输出速度          K tok/s       │
└────────────────────────────────┘
```

| 行为 | 规则 |
|---|---|
| 显隐 | 当前会话 `turns==0` 且无进行中回合 → **整条隐藏**；有进行中可显示「进行中」弱态（P1） |
| 缺字段 | 无 TPS / 无 cache / 无 context → **省略对应 pill 或段**，不留假 0%（0% 仅当分母合法且分子为 0） |
| 无障碍 | pill 可键盘聚焦；弹层 Esc / 失焦关闭；焦点环可见 |
| 样式 | Tailwind + 现有 composer token；**禁止**另起一套紫色仪表盘皮肤 |
| 空闲更新 | 切会话 → 拉取该会话快照；forget 会话 → strip 清空 |

### 4.2 挂载与组件拆分

| 符号 | 路径（建议） | 职责 |
|---|---|---|
| `SessionStatsStrip` | `frontend/src/components/chat/SessionStatsStrip.tsx` | 三 pill + 显隐 |
| `SessionStatsPopover` | 同目录或 strip 内子组件 | 弹层四行 |
| `useSessionStatsStore` | `frontend/src/lib/stores/useSessionStatsStore.ts` | 会话快照 + 进行中 tick |
| 纯函数 fold 镜像（可选） | `frontend/src/lib/sessionStats.ts` | **仅**格式化/显隐；**禁止**重算权威合计 |

`Composer.tsx` 只挂载 strip；逻辑 MUST 拆文件（§12 行数）。

---

## 5. 架构

### 5.1 数据流（目标态）

```text
LLM / tool 执行
  → 记 step 边界、first_token_at、usage（P1）
  → turn_trace + trace_steps（+ token/cache 列）
        ↓ fold（Rust）
  SessionStats { turns, steps, llm_ms, tool_ms, ttft_*, decode_*, tokens_*, cache_*, context_pct }
        ↓
  invoke session_stats_get(session_id)
  与/或 Channel `stats_tick` / `turn_stats`（P1，非阻塞）
        ↓
  useSessionStatsStore → SessionStatsStrip / Popover
```

### 5.2 权威与分层

| 层 | 职责 | MUST NOT |
|---|---|---|
| Rust fold | 会话合计、TPS 守卫、cache 公式、写库 | 把未校验 IPC 当权威 |
| Channel | 进行中增量（可选） | 阻塞 UI / 持锁重计算 |
| 前端 store | 缓存快照、驱动 UI | 自行 Σ duration 当「真」会话统计（调试预览除外且不得标为官方） |
| `/trace` | 单轮逐步真相 | 另造一套字段名含义 |

### 5.3 与 plan-context T7 的衔接

本方案 **闭合** `plan-context` 已规划但未写入的观测：

1. `trace_turn_persist` / `turn_trace_get` 读写 `prompt_tokens_est` / `prompt_tokens_actual` / `dropped_turns`。  
2. 云端解析 SSE/`chat` 响应 `usage`，填 `prompt_tokens_actual` 与新增 completion / cache 列（§7）。  
3. `context::build` 的 `est_tokens` 在回合收尾写入 `prompt_tokens_est`（若尚未写）。

不新开平行「用量表」；会话 strip 是 **投影**，真值仍在 trace。

---

## 6. 接口

### 6.1 只读命令（P0 起）

```rust
/// 当前会话 durable 统计快照；无回合时返回全 0 + 各 Option 字段 None。
#[tauri::command]
fn session_stats_get(session_id: String) -> Result<SessionStats, String>;
```

```ts
// frontend types（snake_case 对齐 serde；封装层可 camelCase）
export type SessionStats = {
  turns: number;
  steps: number;
  llm_ms: number;
  tool_ms: number;
  ttft_ms: number;
  ttft_steps: number;
  decode_ms: number;
  decode_tokens: number;
  /** 有 usage 合计时有值 */
  prompt_tokens?: number | null;
  completion_tokens?: number | null;
  cache_read?: number | null;
  cache_write?: number | null;
  /** 0–1；无法计算则 null → UI 隐藏 */
  cache_hit_rate?: number | null;
  /** 0–100；无 context_budget 则 null */
  context_pct?: number | null;
  /** 派生只读：decode_tokens/decode_ms；不合格则 null */
  tps?: number | null;
};
```

- `session_id`：**Rust 校验**非空、长度上限、字符集（与现有 session id 惯例一致）；禁止路径穿越类输入。  
- 实现：SQL 聚合 `turn_trace`/`trace_steps`（+ 新列）；**MUST NOT** 在 command 持锁期间跑 LLM。

### 6.2 Channel 扩展（P1）

在现有 `dialogue_chat_stream` 载荷上增加（命名二选一，文档冻结后勿漂移）：

```json
{ "stats_tick": { "turns": 1, "steps": 12, "llm_ms": 120000, "tool_ms": 5000, "tps": 38.0, "context_pct": 13 } }
```

| 规则 | 要求 |
|---|---|
| 频率 | 步闭合或 LLM 首 token / 回合结束时推；避免每 delta 打满 IPC |
| 语义 | **提示用**；权威仍以 `session_stats_get` / 落库为准 |
| 失败 | tick 丢失不影响对话正文；前端可在 `turn_done` 后强制 refresh |

**不**把完整 `SessionStats` 塞进 `DialogueOutcome`（保持 outcome 稳定）。

### 6.3 前端封装

| API | 位置 |
|---|---|
| `sessionStatsGet(sessionId)` | `frontend/src/lib/commands.ts` |
| store `hydrate(sessionId)` / `applyTick` / `clear` | `useSessionStatsStore` |
| `useChat` 在切会话、`turn_done`、可选 tick 处挂钩 | `hooks/useChat.ts` |

叶子组件 **不**裸 `invoke`。

---

## 7. Schema（P1  bump）

当前 `SCHEMA_VERSION = 21`。P0 **可不 bump**（只读聚合已有 duration）。P1 升 **22**：

```sql
-- turn_trace：补齐写入（列多已在 v15）+ 新增输出/缓存观测
-- prompt_tokens_est / prompt_tokens_actual / dropped_turns：persist/get 接通
ALTER TABLE turn_trace ADD COLUMN completion_tokens INTEGER;     -- Σ 本轮 provider 输出（可只记末次请求，须在实现注释写清）
ALTER TABLE turn_trace ADD COLUMN cache_read_tokens INTEGER;
ALTER TABLE turn_trace ADD COLUMN cache_write_tokens INTEGER;
ALTER TABLE turn_trace ADD COLUMN ttft_ms INTEGER;              -- 本轮各 LLM 步 TTFT 之和或「主答复步」；实现选一种并单测钉死
ALTER TABLE turn_trace ADD COLUMN decode_ms INTEGER;
ALTER TABLE turn_trace ADD COLUMN decode_tokens INTEGER;
```

| 约束 | 说明 |
|---|---|
| 幂等 | `add_column_if_missing` 惯例 |
| 粒度 | **回合级**列即可支撑会话 fold；步级 TTFT 若需要可后续加 `trace_steps` 列，本版不强制 |
| 遗忘 | `forget_session` / `forget_all` 已级联或须确认仍删除对应 `turn_trace`（合规与 plan-context I1 旁路一致） |

`trace_steps` 步级扩展（可选、同版本或 v23）：`ttft_ms`、`completion_tokens`——仅当回合级无法支撑平均 TTFT 时再加。

---

## 8. 分期

| 期 | 交付 | 门禁 |
|---|---|---|
| **P0** | `session_stats_get`（turns/steps/`llm_ms`/`tool_ms`/`context_pct`）；Strip + Popover（TTFT/TPS/cache 隐藏或 —）；`turn_done` / 切会话 hydrate | `pnpm check`；相关 Rust 测；`tsc`；vitest strip 显隐/格式化；手测 Composer |
| **P1** | usage 解析；接通 `prompt_tokens_*` 写入；schema v22；TTFT 采集；TPS+守卫；cache pill；`stats_tick` | 云端单测 usage；TPS 短窗不计入；本地隐藏 cache；Channel 不堵 UI |
| **P2** | 打开会话即稳定 whole-log；与 Observability 导出字段对齐；文档验收勾选 | reload 数字不变；forget 后为 0；L3 清单可选 |

建议：**先合 P0** 验证 UI 与聚合；P1 依赖 LLM 流改动，单独 PR。

---

## 9. 文件改动面（预估）

### 9.1 Rust

| 区域 | 改动 |
|---|---|
| `memory/db/chat.rs`（或新建 `memory/db/session_stats.rs`） | fold SQL + `SessionStats` 序列化；persist 补 token 列 |
| `memory/db/schema.rs` / `schema_sql.rs` | v22 注释与列 |
| `dialogue/commands.rs` | `session_stats_get`；P1 Channel tick |
| `dialogue/trace.rs` / cloud loop / `llm/cloud.rs` | first_token、usage 提取与写入 |
| `lib.rs` | `generate_handler` 注册 |
| `memory/db/tests/` + `dialogue/tests/` | 聚合、守卫、usage、forget |

### 9.2 前端

| 区域 | 改动 |
|---|---|
| `Composer.tsx` + `composer.css` / Tailwind | 挂 strip |
| `SessionStatsStrip.tsx`（+ Popover） | UI |
| `useSessionStatsStore.ts`、`commands.ts`、types | 状态与 IPC |
| `useChat.ts` | hydrate / tick |
| `frontend/tests/` | 显隐、格式化、缺字段降级 |

---

## 10. 待裁决（推荐默认）

| # | 问题 | 推荐 | 备选 |
|---|---|---|---|
| **Q1** | 进度 % 含义 | **上下文 `est/usable`** | 云端 `request/32`；或双显 |
| **Q2** | 本地模式 strip | **显示轮/步/耗时/context**；隐藏 TPS/cache | 本地整条隐藏 |
| **Q3** | TTFT 无后端时 P0 | **弹层显示 —** | 前端用首 `delta` 近似并标「估」（默认不进官方字段） |
| **Q4** | `completion_tokens` 粒度 | **每回合 Σ 各 LLM 请求 usage**（工具循环多请求累加） | 只记最终答复轮 |
| **Q5** | strip 默认开？ | **默认开**；设置页可关（settings key `ui:session_stats`） | 仅开发者 / 诊断开 |

未决前按推荐实施；偏离须在 PR 写明。

---

## 11. 验收清单

### 11.1 P0

- [x] 有至少一轮闭合对话后，Composer 底出现 strip：`N 轮 M 步`（单测 + 组件测；真机待勾）  
- [x] 弹层模型用时 / 工具用时与 fold 的 `llm_round` / `tool_call` Σ 一致（Rust 单测）  
- [x] 上下文 % 与最近轮 `context_budget` 一致或可解释隐藏（Rust + 格式化测）  
- [x] 切会话 / 新会话 strip 跟随；空会话隐藏（ChatPane hydrate + 显隐测）  
- [x] `session_id` 非法 → 命令错误，不假装成功（`validate_session_id` 单测）  


### 11.2 P1

- [x] 云端 provider 返回 usage 时，总 tok 与 TPS 有值；TPS 无五六位虚高（SSE/tool usage 解析 + fold 单测）  
- [x] `decode_ms < 200` 的爆发步不拉高会话 TPS（`DECODE_MIN_MS` 写入守卫）  
- [x] 无 cache 桶的模型 / 本地：不显示「缓存命中」（format 测 + UI 缺字段隐藏）  
- [x] TTFT 弹层为有 first-token 步的平均值（流式 `call_backend_with_trace` 打点；工具循环无流式则 —）  
- [x] `stats_tick` 丢失或乱序不导致对话失败；`turn_done` 后 `hydrate` 收敛  

### 11.3 约束回归

- [ ] 无新增默认离机遥测  
- [ ] 密钥 / raw prompt 不进 strip  
- [ ] 相关手写源文件 ≤700 行；新增组件有最小测  
- [ ] `pnpm check` / 前端 `tsc` + 相关 test 绿  

---

## 12. 风险与缓解

| 风险 | 缓解 |
|---|---|
| usage 各 provider 字段不一致 | 适配收在 `llm/cloud.rs`（及日后 Anthropic）；未知结构 → 当无 usage |
| 与 DSH 数字不完全同构 | 文档写清 bonsai 以 `trace_steps` 为 step，不以 DSH event 名为准 |
| Strip 挤占 Composer 高度 | 单行 caps；小窗优先藏次要 pill（cache → tps → 保留轮步） |
| 聚合查询随会话变长变慢 | 会话级物化可选（P2）；P0/P1 先 SQL 聚合 + 索引已有 `turn_id` |

---

## 13. 文档关系

| 文档 | 关系 |
|---|---|
| [`plan-context.md`](../../plan-context.md) | T7 usage / `prompt_tokens_*` 由本方案 P1 **闭合写入** |
| [`spec-s8-message-trace`](../../specs/agent/spec-s8-message-trace.md) | step 边界与 duration 权威；本方案只 fold |
| [`plan-task-card.md`](../../plan-task-card.md) | `task_step` 可作进行中 UX，不替代 stats fold |
| [`plan-presence-im`](../../plan-presence-im/v4/index.md) | 仅视觉/presence 参考；**非**本指标方案 |
| 本文后续 | 重大语义变更建 `v2/`，不覆盖本目录 |

---

## 14. 实施顺序建议

1. 冻结 §3 字典与 §10 推荐默认（评审一次）。  
2. P0：`session_stats_get` + Strip/Popover + hydrate。  
3. P1：usage + schema v22 + TTFT/TPS/cache + tick。  
4. P2：reload 稳定与导出对齐。  

**完成定义**：对应分期验收勾选 + AGENTS §5 适用质量门通过。
