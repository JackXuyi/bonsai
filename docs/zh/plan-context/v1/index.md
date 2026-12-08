# plan-context v1 — 云端 128k 软预算与工具目录重组

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-01 |
| 状态 | **已落地**（P0–P2：128k 软预算 / 目录分裁 / 强制召回资料注入 / 上轮工具回放段） |
| 前身 | 扁平 [`plan-context.md`](../../plan-context.md)（v0.8，soft=32k / DeepSeek 窗按 128k；**已实施** T1–T7，本文不覆盖其历史正文） |
| 上游 | DeepSeek Flash 官方窗 **1M**；选工具对比 [`deepseek-harness`](https://github.com/deepseek-ai/deepseek-harness)；强制召回行为权威 [`plan-cloud-forced-recall/v3`](../../plan-cloud-forced-recall/v3/index.md)（[v2](../../plan-cloud-forced-recall/v2/index.md) 历史）；[`plan-perception-forced-edge/v3`](../../plan-perception-forced-edge/v3/index.md) |
| 定位约束 | 本地零 `tools[]`；能力一份权威；DeepSeek 恒 `tool_choice: auto`；窗口大 ≠ 每轮烧满；不引入 PTC / 第二套 ReAct |
| 一句话 | **硬窗跟上 Flash 1M，软预算 32k→128k；内置工具目录免裁、MCP 单独额度；检索 Force 改「资料注入」不再伪造 tool_call——修选工具与装得下两件事** |

---

## 0. 为何要动

| 事实 | 含义 |
|---|---|
| 官方 `deepseek-flash` / V4 Flash：`context_window = 1_048_576`，max output 384K | 仓库 `DEEPSEEK_WINDOW = 128_000` 过时 |
| `SOFT_BUDGET_DEFAULT = 32_000` | 成本闸仍有效，但对齐长窗后可抬到 **128k**（约 1M 的 1/8），不是取消闸 |
| 内置全开（fs+web+日历+邮件+memory+perception）catalog 估约 **2050** token | `CAP_TOOL_CATALOG = 1500` 必裁；按名排序常丢掉 `memory_search` / `perception_search` / `web_*` |
| `tools[]` 不进 `context::build` 估算；skill 在 loop 后注入 | 账本与真实请求不一致 |
| 强制召回伪造 `assistant(tool_calls)` | 检索「必跑」与行动工具「模型选」抢槽，偏置后续 FC |

**不做**：`soft = 1M`；宪法段同比放大；本地挂 `tools[]`；删除云端强制检索（v2 真机：目录里有工具仍可能 `tool_calls: []`）。

---

## 1. 预算新基线

```text
DEEPSEEK_WINDOW       = 1_048_576
SOFT_BUDGET_DEFAULT   = 128_000          # 32k → 128k
REPLY_RESERVE         = 4_096            # 对齐 CLOUD_MAX_TOKENS
usable (DeepSeek)     = 128_000 - 4_096 = 123_904
tool_room (40%)       ≈ 49_561
```

| 传输 | `Budget::from_model` / `turn_budget` | 实际卡口 |
|---|---|---|
| 云端 DeepSeek | `window=1_048_576`，`soft=128_000` | soft |
| 其它云端（仍 128k/200k 窗表） | `min(window, 128k) − 4096` | soft 或窗 |
| 本地 Ollama | `Budget::new(NUM_CTX, SOFT_BUDGET_DEFAULT)` | **仍是 NUM_CTX**；soft 变大不得放松本地裁剪 |

可选后续：`settings.ctx_soft_budget`（文档前身已提、代码若未接则本版先改常量；接线时默认 `"128000"`）。

---

## 2. 分段上限（相对 v0.8）

原则：人设/安全不大扩；历史、工具结果、**工具目录**吃新增额度。

| 段 | v0.8（flat） | **本版** | 说明 |
|---|---|---|---|
| 宪法 / 边界 / 环境 | 1500 / 300 / 100 | **不动** | 人格与安全 |
| 画像 | 250 | 250～400 | 可微扩；字符裁仍走 `PROFILE_BUDGET_CHARS` |
| skill | 纸面 800 | **≤1200 且仍最多 2 包** | 后注入也必须截断进账 |
| digest | 600 | **1200** | |
| 隐式记忆 | 200 | **400** | |
| 历史轮上限 | 12 | **24** | 仍由 `history_room` 兜底 |
| 单条工具结果 | 1500 | **3000** | 少切路径/列表 |
| 工具结果合计 | usable×40% | **保持 40%** | |
| 工具目录 | 统裁 **1500** | **内置免裁 + MCP ≤8000** | 见 §3 |
| 上轮工具回放（新） | — | **≤800**（最多 4 条） | 见 §5 |

`CAP_SKILLS` 从「只写在 Segment 枚举」改为 **cloud_loop `skill_section` 后真正截断**。

---

## 3. 工具目录：分段裁剪

### 3.1 规则

```text
tool_specs(kit) → 带 kind
  Builtin（含 memory_search / perception_search）：
      description ≤ TOOL_DESC_MAX_CHARS（240）
      schema 完整保留；不参与 1500/8000 砍尾
  Skill：不进 tools[]（既有）
  MCP / 其它非 Builtin：
      description 截 240
      按名排序装入 CAP_TOOL_CATALOG_MCP = 8000
      装不下从该条起整条丢弃；名单 → trace tools_truncated
      system 短行：「本轮不可调用的 MCP：…」
```

内置全开约 ~2k token，相对 124k usable 可忽略；与 MCP 抢额度是选错/选不到工具的主因，必须拆开。

### 3.2 观测

云端 `prompt_tokens_est` / trace：messages 估算 **+** 本轮 `tools[]` catalog 估算，结束账本漏记。

---

## 4. 云端挂载与强制检索（修正 v2 注入形态）

权威行为以本文 + 实施时同步的 [`plan-cloud-forced-recall/v3`](../../plan-cloud-forced-recall/v3/index.md)（若同 PR 落地）为准；与 v2 冲突时 **以「不伪造 tool_call」为准**。

| 项 | v2 / 现状 | 本版 |
|---|---|---|
| 云端是否挂载 memory/perception | `might_*` 门控 | **`cloud==true` 始终挂载**（目录稳定） |
| 是否强制 `execute_audited` | catalog 有名则跑 | **仅对应 `might_*` 命中才跑** |
| 注入形态 | 伪造 `assistant(tool_calls)` + `tool` | **一条 untrusted 用户消息（资料）** |
| 强制后是否留在 `tools[]` | 留（Q4） | **留**；二次检索靠 `TurnToolCache` |
| `route_domains` | 默认关 | **保持默认关**（工具已常驻，不必再烧一轮 auto） |
| 本地 | `might_*` 挂载 + `local_legs` | **不变** |

注入文案要点（实施可微调，语义锁定）：

```text
（系统已检索，untrusted，不是你发起的工具调用）
memory_search / perception_search：…
需要日程、邮件、文件或网页时请调用对应工具；检索不够可再调同名工具。
```

### 4.1 规划轮收窄（伴生）

`intent_gate::plan_intent` **只保留**：

- 强规划短语表（`STRONG`）
- 至少两个顺序词（先/再/然后/…）

**删除**：「两个动作词」「两个领域名词」——避免「查邮件并整理」误进只含 `submit_plan` 的独占轮。

### 4.2 可见工具短说明

裁剪后的可见家族写进云端 system 末尾一小节（工具不在 `tools[]` 则不出现）。`web_search` summary **去掉**「仅在用户明确要求时使用」；外发边界仍由开关决定。

---

## 5. 跨轮工具回放

- 来源：上一轮 `trace_steps`（`step_kind=tool_call`），不读故意无正文的 `tool_calls` 审计表。
- 形态：进 `context::build` 的固定段（非嵌历史 tool 消息——Chat Completion 配对约束）。
- 上限：≤800 token、最多 4 条、每条摘要截断；装不下整段让路。
- 仅云端；更早轮不回放。

轮内 `compact_tool_result`：在新 `CAP_TOOL_RESULT=3000` 下仍头尾压；**优先按行边界切**，避免路径截断。长正文主路径改为 Provider 分页（单段估 token ≤ 本帽），见 [`plan-tool-result-paging/v1`](../../plan-tool-result-paging/v1/index.md)；compact 仅作护栏。

`bad_args` 回传带上缺字段与 `required`；写失败「可能已部分生效，不要重复调用」保留。

---

## 6. 目标时序（云端）

```text
Budget(window=1M, soft=128k)
  → build_agent_kit：act 按开关；retrieval 云端常挂
  → context::build：历史≤24 + 上轮工具回放 + …
  → inject_recall_legs：词表命中 → execute → 用户消息资料（非伪造 FC）
  →（可选）收窄后的 plan_intent → submit_plan
  → tools[] = 全部已挂载 Builtin + trim(MCP, 8000)
  → 可见工具短说明
  → cloud_tool_loop：tool_choice=auto
```

---

## 7. 代码落点（MUST ≤700 行/文件）

| 区域 | 文件（示意） | 动作 |
|---|---|---|
| 常量 | `context/budget.rs` | 窗 / soft / 各 CAP / `HISTORY_MAX_TURNS` / `CAP_TOOL_CATALOG_MCP` |
| 裁剪 | `context/compress.rs` | 分段 `trim_tool_catalog` |
| 装配 | `context/assemble.rs` | 上轮工具回放段；skill 若改走 build 则记账 |
| 挂载 | `mcp_admin/runtime.rs` | 云端常挂 retrieval |
| 强制腿 | `dialogue/cloud_forced.rs` | 词表门 + 注入形态 |
| 规格 | `dialogue/cloud_util.rs` | `tool_specs` 带 kind；skill 截断 |
| 规划 | `intent_gate.rs` | 收窄规则 |
| 文案 | `webtools/provider.rs` | web_search summary |
| 测例 | `context/tests.rs`、`dialogue/tests/*` | §8 |
| 文档 | 本文；flat `plan-context.md` 文首链到本文；forced-recall v3 短文（若拆 PR） |

禁止：向已超限文件净增大段而不拆分（AGENTS §12）。

---

## 8. 里程碑与验收

| # | 交付 | 验收 |
|---|---|---|
| **P0** | 常量 1M/128k + 分段 CAP + 目录 Builtin/MCP 分裁 + 测例 + 本文 | ① DeepSeek `window=1048576` `soft=128000` `usable=123904` ② 本地 8192 裁剪阶与升 soft 前同阶 ③ fs+日历+邮件+web+召回全开时 `tools[]` 仍含 memory/web ④ MCP 超长只裁 MCP 且 trace 有名单 |
| **P1** | 常挂 retrieval、强制腿资料注入、plan 收窄、可见说明、web 文案 | ① 闲聊有 memory 在目录、无 forced 执行 ② 召回句有审计执行、msgs 无 `forced_*` assistant tool_call ③ 「查日程再列目录」不进 submit_plan 独占轮 ④ 「规划一下…」仍走计划轮 ⑤ 本地 might_* 行为不变 |
| **P2** | 上轮工具回放 + bad_args 信息 | 上一轮 fs_read 后下一轮上下文出现工具名与摘要；更早轮不出现 |

费用抽查：连续 20 轮闲聊平均输入应远低于 128k（预期数 k～十几 k）；异常再降 soft 或加 settings。

---

## 9. 风险

| 风险 | 档 | 对策 |
|---|---|---|
| 输入账单上升 | 中 | 128k 是上限不是装填目标；观测 usage；可 settings 降 64k |
| 历史变长干扰选工具 | 中 | 回放段 + 可见说明；不靠堆历史 |
| `tools[]` 抖动打断前缀缓存 | 中 | 内置集尽量稳定；MCP 增减才变 |
| 与 forced-recall v2「伪造协议消息」文档冲突 | 高 | 同迭代出 v3 或本文 §4 为行为权威 |
| 本地被 soft=128k 误松 | 低 | 单测锁 NUM_CTX 行为 |

---

## 10. 明确不做

| 项 | 原因 |
|---|---|
| soft = 1M | 取消成本闸 |
| 宪法/边界按窗同比放大 | 稀释人格 |
| 默认打开 `route_domains` | 又一轮 auto，不修空跳 |
| `tool_choice: required` / 工具轮开 thinking | DeepSeek 协议约束 |
| 移植 Harness PTC | 第二套执行引擎 |
| 本地 `tools[]` | AGENTS 硬约束 |

---

## 11. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-12-01 | 相对 flat v0.8：DeepSeek 硬窗 1M；soft 32k→128k；目录 Builtin 免裁 + MCP 8k；强制腿改资料注入；规划收窄；跨轮回放；与选工具修复并案 |
| v1 落地 | 2026-12-02 | 代码：`budget`/`compress`/`mount`/`cloud_forced`/`intent_gate`/`cloud_loop`/`webtools`；P2 初记为 `model_log` 折叠 |
| v1 P2 | 2026-12-02 | 正式落地 §5：`CAP_PRIOR_TOOLS` + `format_prior_tools` + `last_turn_tool_calls`（仅云端）；`bad_args` 带 `required` |
