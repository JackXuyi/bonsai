# plan-session-stats v2 — 底栏补「Token 用量」与「上下文已用」弹层

| 文档信息 | 内容 |
|---|---|
| 版本 | **v2**（v1 的增量，不覆盖 v1） |
| 日期 | 2026-12-23 |
| 状态 | **已实施** |
| 上游 | [`plan-session-stats/v1`](../v1/index.md)；截图对标 DSH 底栏两张弹层 |
| 一句话 | 底栏的 token 摘要、上下文 % pill 变成可点击按钮，分别打开「Token 用量」与「上下文已用」明细；上下文弹层补系统提示词 / 工具定义 / 对话消息拆段，全部由 Rust 估算并落 trace，UI 只消费。 |

---

## 1. 范围

v1 的 strip（轮/步 · token 摘要 · 上下文圆环）与会话统计弹层保持不变。v2 补齐：

| 入口 | 弹层 |
|---|---|
| `Token 用量` pill（`19.9M tok · 缓存命中 99%`） | 精确总数 `19,949,577 tok`；缓存命中 %；未缓存输入 / 缓存读取 / 输出三行 |
| `上下文已用` pill（圆环 + `20%`） | `上下文已用 20%` + `~24K / 120K` + 分段条 + 系统提示词 / 工具定义 / 对话消息图例 |

非目标：不新增表、不改 schema、不额外发请求、不改 v1 的指标权威与公式、
不把前端字符估算当官方 token（拆段一律来自 Rust，UI 文案带 `~` 表示估算）。

---

## 2. 数据（权威仍在 Rust）

### 2.1 v1 已有、v2 直接消费

- Token 明细来自 `SessionStats.prompt_tokens` / `completion_tokens` / `cache_read` /
  `cache_hit_rate`（provider `usage` 的 durable fold）。
- 未缓存输入 = `prompt_tokens − cache_read`（与 v1 `cache_hit_rate` 的
  uncached 定义同源，夹紧 ≥ 0）；输出 = `completion_tokens`。
  `cache_write` 不另起一行：DeepSeek 把 miss 桶写进该字段，另起一行会与
  「未缓存输入」重复计数。
- 无 usage → 无 token pill / 弹层；缺 cache 桶 → 隐藏缓存命中与缓存读取行，
  不造 0%。

### 2.2 v2 新增

`context_budget` 步的 output 追加三个估算字段（估的，不是 provider actual）：

```text
est=… usable=… window=… dropped=… digest=… system=… tools=… messages=…
```

- `est` 现在计入本轮 `tools[]` 定义估算：`est = system + tools + messages`。
  `tools` 与 `cloud_loop` 共用 `cloud_util::trimmed_tool_specs`（同一裁剪入口），
  本地零工具腿为 0。
- `system` = `Built.system_tokens`（system 段估算）；`messages` =
  `Built.message_tokens`（历史轮 + 本轮用户话）；两者由 `context::build` 返回。
- `SessionStats` 新增 camelCase 字段：`context_est`、`context_usable`、
  `context_window`、`context_system`、`context_tools`、`context_messages`。
  `context_pct` 仍为 `est / usable`，口径与 v1 一致但分子含 tools 定义。
  `stats_tick` 同步带出新字段（仍只是提示，`turn_done` 后 hydrate 收敛）。

---

## 3. UI 口径

- 上下文弹层右上角写 `~est / usable`（与圆环 `context_pct` 同一分母，保证
  「20% 就是 24K/120K」一致）；`window` 不直接做分母，作为 `title` 提示
  「本轮可用预算；模型窗口 1M」。不写 `window` 的 `~214K / 1M` 是因为
  bonsai 的可用预算是 min(window, soft) − 回复预留，不是模型硬窗口。
- 分段条按 `contextPct` 填充，再按 `system/tools/messages` 的 token 占比切色：
  系统提示词 = 中性灰、工具定义 = accent 混合、对话消息 = accent。
  `style={{ width }}` 只用于运行时占比（Tailwind 无法穷举），已加注释。
- 弹层为 `role="dialog"` + `aria-label`，pill 为原生 button，
  `aria-expanded` / `aria-controls` / `aria-haspopup="dialog"`；Esc 与外部点击
  关闭；同时只开一个弹层（在另一个 pill 上点会切换，不叠层）。
- 旧 trace 无拆段字段 → 隐藏三行图例，进度条退回单色 `contextPct` 填充；
  无可比值 → 隐藏右侧比例；无 `contextPct` → 不渲染上下文 pill。

---

## 4. 文件

| 区域 | 文件 |
|---|---|
| Rust 估算 | `context/assemble.rs`（`Built.{system_tokens,message_tokens}`）、`dialogue/turn.rs`（写 output / tick）、`dialogue/cloud_util.rs`（`trimmed_tool_specs`） |
| Rust 聚合 | `memory/db/session_stats.rs`、`dialogue/trace.rs` |
| 前端 UI | `components/chat/SessionStatsStrip.tsx`、`TokenUsagePopover.tsx`、`ContextUsagePopover.tsx`、`SessionStatsGlyphs.tsx` |
| 前端纯函数 | `lib/sessionStats.ts`（`tokenUsageDetail` / `contextBreakdown` / `contextMeterSegments` / `formatExactTokens`） |
| 测试 | `frontend/tests/sessionStats.test.ts`、`SessionStatsStrip.test.tsx`；`memory/db/session_stats.rs`、`context/tests.rs` |

---

## 5. 验收

- [x] token 弹层总数 = prompt + completion（精确带千分位），四行与 provider usage 一致；
- [x] 上下文拆段 `system + tools + messages = est`（Rust 单测），旧 trace 缺字段隐藏图例；
- [x] 底栏三枚 pill 可键盘聚焦；弹层 Esc/外点关闭；切换只留一个；
- [x] 无 usage / 缺 cache / 无 context 时诚实隐藏，不造 0%；
- [x] 前端 `tsc --noEmit`、相关 vitest、Rust `session_stats` / `context` 单测通过。
