# 方案：消息生成内容 schema 与多组件展示

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-21 |
| 状态 | **历史**（调研底稿；裁决与实施规格以 [`v2`](../v2/index.md) 为准） |
| 上游 | [`plan-md-rich-render/v2`](../../plan-md-rich-render/v2/index.md)；[`plan-chat-agent-inline/v1`](../../plan-chat-agent-inline/v1/index.md)；[`plan-tool-result-paging/v1`](../../plan-tool-result-paging/v1/index.md)；[`plan-structured-routing.md`](../../plan-structured-routing.md)；[`plan-personal-agent-s2/v1`](../../plan-personal-agent-s2/v1/index.md)；[`plan-task-delivery/v1`](../../plan-task-delivery/v1/index.md) |
| 定位约束 | Chat-first；人格独立于模型；对话仍是流式散文；本地零 `tools[]`；能力一份权威（UI 只消费工具输出）；工具原文默认不进对话正文；不复活三级 JSON 管线；不把对话腿改成 `chat_structured` |
| 一句话 | **先摸清「生成返回的是散文 + 旁路结构」，再用引擎投影的专用卡片展示日历 / 邮件 / 搜索 / 文件清单；不让模型吐 UI JSON。** |

---

## 0. 结论先讲

用户看到的助手回复，权威载荷仍是 **一根 Markdown 字符串** `DialogueOutcome.reply`。日历、邮件、搜索、文件列表在工具层已经是结构化对象，但进模型、进气泡、进历史时都被压成文本。展示优化的正确切口是：**引擎把已校验的工具结果投影成卡片，前端按 `kind` 分派组件**；模型继续负责「说什么」。

| 路线 | 裁决 | 理由 |
|---|---|---|
| **A. 引擎投影卡片**（工具 `full` / 结构化字段 → `blocks[]`） | **推荐做** | 数据权威在 Rust；不靠模型守 JSON；对齐「能力一份权威」 |
| **B. 模型围栏 JSON**（```` ```calendar ```` 等） | **不做主路径** | 本地小模型不稳；可幻觉；与已退役 JSON 协议同构 |
| **C. 整轮 Generative UI**（`reply` 改成组件树） | **不做** | 破坏流式、人格、记忆 digest、历史回放；Anthropic 无原生 schema |
| **D. 只加强 Markdown**（表格 / 链接卡） | **可并行做薄层** | 不改 schema；覆盖模型自写对比表；解决不了工具权威数据 |

本地腿没有 `tools[]`，卡片只出现在**云端且本轮实际调用了对应工具**的回合。本地继续纯 Markdown。

---

## 1. 现状：生成返回 schema

### 1.1 一轮结束时前端拿到什么

流式命令 `dialogue_chat_stream` 立刻返回；整轮经同一 Channel 推事件：

| 事件 | 载荷 | 前端用途 |
|---|---|---|
| `{ delta }` | 字符串增量 | 拼进气泡 `text`，`MarkdownText` 边流边渲 |
| `{ task_step }` | 任务 / 计划进度 | `planStore`；计划气泡、产物条 |
| `{ stats_tick }` | 会话统计 | 底栏，不进气泡正文 |
| `{ turn_done }` | 完整 `DialogueOutcome` | 落定正文 + 旁路字段 |
| `{ turn_error }` | `FailureInfo` 或旧字符串 | 失败行 + 可重试 |

`DialogueOutcome`（`src-tauri/src/dialogue/types.rs` ↔ `frontend/src/lib/types/dialogue.ts`）：

```text
reply: string                 # 唯一正文；Markdown
filter: FilterReport          # 立场标记，不改正文
model_used / crisis / tool
task?: TaskCard               # 步骤清单；前端主路径走 task_step
turn_id?: i64
failure?: FailureInfo
cta?: string                  # 如 switch_cloud_do
delivery?: { tool, line }[]   # 办完汇报
```

**没有** `blocks` / `parts` / `content_type`。助手气泡的渲染入口是：

`MessageBubble` → `MarkdownText(text)`；旁路再挂 `StanceMark`、失败行、CTA、`DeliveryReport`、`ToolTurnDetails`。

### 1.2 落库与回放把结构丢掉

| 层 | 存什么 | 回放能恢复什么 |
|---|---|---|
| `events.content` | 纯文本 | `dialogue_history` → `{ id, ts, role, content }` |
| `ChatPane.bubblesFromHistory` | 只用 `content` | `kind` + `text` + `ts` + `eventId` |
| `turn_trace` / `trace_steps` | 步骤、`summary`、`args_json` | 气泡「展开工具详情」；**不**自动进正文 |
| `tool_calls` | 审计计数，**不记正文** | 产物条投影路径 |

因此：实时回合能看到 `delivery` / `filter` / `cta`；**刷新或切会话后这些旁路字段消失**，只剩 Markdown。任何新卡片若要在历史上仍在，必须另存，不能只挂在 `turn_done`。

### 1.3 模型被允许输出的「可渲染形状」

环境段（`persona/prompt.rs::env_segment`）只声明：

- ```` ```mermaid ```` / ```` ```markmap ```` / ```` ```html ````
- 公式、Markdown 图片

前端已按这个契约分派（`MarkdownCodeBlock`）：mermaid / markmap / html → 专用组件；其余代码块高亮。GFM 表格、任务列表已能渲，但是普通 HTML 表，没有排序、折叠、点开。

这是**模型散文里的围栏协议**，不是工具结果 schema。

---

## 2. 工具层已经有结构，展示层没有

`ToolOutput`（`agent_tools.rs`）：

```text
summary  # 给模型看（预算内，常被 compact）
full     # 给人看的全文；默认不进对话正文
images   # MCP 图，落盘后 data URL
```

聊天约定（`chatStore`）：**工具原文不进对话正文**；过程走「展开工具详情」/ trace。于是出现断层：

| 工具 | 引擎内结构 | 给模型的 summary | 气泡里用户最终看到 |
|---|---|---|---|
| `web_search` | `SearchHit { title, url, snippet }`；`full` 是 JSON | 「N 条结果：标题…」 | 模型改写成段落或链接列表；URL 是否可点取决于模型 |
| `calendar_agenda` 等 | `EventItem`（起止、全天、日历名、出席…） | `tools::answer` 压成一句「今天 N 个安排：…」 | 再被模型复述；时间轴信息丢失 |
| `mail_unread` | `MailItem { sender, subject }` | 编号列表文本 | 模型复述；不能按行操作 |
| `fs_list` / `fs_search` | `ListEntry` / `SearchHit`；`full` 是 JSON | `- name (kind)` 目录摘要 | 模型复述路径；点不开预览 |
| `memory_search` | JSON：`window` / `lines` / `facts` / `beyond` | 同结构摘要 | 正文不展示；**trace** 里 `ToolResultBlock` 已能渲 `MemoryResultCard` |
| MCP | content blocks；图 → `images` | 截断文本 | 详情里文本 + 图；正文仍靠模型 |

`trace` 侧已经证明「认形状 → 专用卡片，否则 pretty JSON / 原文」可行（`TraceTimeline.ToolResultBlock`）。对话气泡还没接这条。

`web_search.full` 带 untrusted 前缀 + pretty JSON。若把 `full` 原样塞进气泡，会把外部指令面和调试 JSON 一起暴露给用户。投影层必须**剥标签、只取白名单字段、URL 再走现有打开策略**。

---

## 3. 气泡里已经存在的「多组件」

对话流并不是只有 Markdown。按 `ChatMessage.kind` 已经分派：

| kind / 旁路 | 组件 | 数据从哪来 |
|---|---|---|
| `bot` 正文 | `MarkdownText` | `reply` 字符串 |
| `prediction` | `PredictionCard` | 预测事件 |
| `reminder` | `ReminderBubble` | 日历提醒 payload |
| `plan` | `PlanInlineBubble` | `planTaskId` → `planStore` |
| `artifacts` | `ArtifactBar` | `artifact_list_task` 投影 |
| `delivery` | `DeliveryReport` | `DialogueOutcome.delivery` |
| 工具回合 | `ToolTurnDetails` | `turn_trace` 的 `tool_call` 步 |
| 围栏 | Mermaid / Markmap / HTML | 模型 Markdown |

缺口不在「会不会多组件」，而在：**工具权威数据没有进入这套分派**。用户问「今天有什么安排 / 搜一下 / 未读邮件」，看到的是模型作文，不是可扫的日程条、来源卡、邮件行。

---

## 4. 硬约束（方案不得踩）

1. **对话腿保持散文流式。** `chat_structured` 只服务后台抽取 / skill 草稿（[`plan-structured-routing`](../../plan-structured-routing.md)）。把整轮 `reply` 改成 JSON 会打断 caret、人格口吻、digest 与危机拦截。
2. **本地零 `tools[]`。** 本地不挂工具，也就没有可投影的工具卡片；本地诚实条 / CTA 维持现状。
3. **能力一份权威。** 卡片字段必须来自工具实现已有的结构（`SearchHit`、`EventItem`、`MailItem`…），禁止前端再解析模型作文，禁止 command 层另写一份查询。
4. **工具原文不进对话正文。** 投影的是**消毒后的展示 DTO**，不是 `summary`/`full` 原文，更不是 untrusted 网页正文。
5. **信任边界在 Rust。** 前端只渲染；URL、路径、条数上限在投影时裁好。远程链接继续系统打开或现有 `media_fetch_url`，不扩 CSP。
6. **决策与生成分离。** 卡片是展示，不代替 Ask、不在卡片上直接 `mail_send` / `calendar_create`（写操作仍走现有授权条）。
7. **单文件 ≤700 行。** 新卡片按工具族拆文件，挂在 `frontend/src/components/chat/`。

---

## 5. 推荐设计：Reply + Blocks

### 5.1 返回形状（增量，兼容旧客户端）

`DialogueOutcome` 增加可选字段（无则行为与今天逐字节等价）：

```text
blocks?: DisplayBlock[]
```

```text
DisplayBlock =
  | { kind: "calendar_agenda"; day: "today" | "tomorrow"; items: AgendaItem[] }
  | { kind: "calendar_next"; item: AgendaItem | null }
  | { kind: "mail_unread"; items: { sender: string; subject: string }[] }
  | { kind: "web_hits"; query: string; hits: { title: string; url: string; snippet: string }[] }
  | { kind: "fs_list"; path: string; entries: { name: string; kind: string }[] }
  | { kind: "fs_hits"; query: string; hits: { name: string; matched: string; snippet: string }[] }
```

`AgendaItem` 只暴露展示字段：`title`、`start_at`、`end_at`、`all_day`、`calendar_name`。不暴露 `external_id`。

规则：

- 只收录**本轮成功**的只读目录类工具；写回执继续走 `delivery`。
- 同一工具多次调用：保留最后一次成功结果，或按调用序最多 N 块（建议 N=4，超出丢弃并在块脚注「还有结果见工具详情」）。
- 模型 `reply` 照常生成。卡片是补充，不替换人格回复。
- 流式阶段不推半截卡片；`turn_done` 一次给齐。流式中仍只渲 Markdown。

### 5.2 投影落点

```text
cloud_tool_loop 成功 tool_call
  → 已有 ToolOutput + 工具名 + args
  → display_project(name, args, structured)   # 新模块，只做字段裁剪
  → 累加到本轮 blocks
  → DialogueOutcome.blocks
```

结构化来源优先级：

1. 工具内部已有的 typed 值（`Vec<SearchHit>`、`Vec<EventItem>`）——**优先**，避免再 parse `full`。
2. 若某工具目前只吐文本（日历 `tools::answer`），在 **provider 内**同时留下 typed 列表给投影，不让前端 parse 中文句子。

`memory_search` / `perception_search` / `web_fetch` 正文 **v1 不进气泡卡片**（隐私 + 过长）；仍走详情。

### 5.3 前端分派

```text
MessageBubble
  MarkdownText(reply)
  DisplayBlocks(blocks)     # 新：按 kind 分派
  DeliveryReport
  ToolTurnDetails           # 仍保留，给要看原文的人
```

建议组件（均 ≤ 现有气泡宽度）：

| kind | 组件 | 交互（只读） |
|---|---|---|
| `calendar_*` | `AgendaCard` | 时间 + 标题；全天单独样式 |
| `mail_unread` | `MailUnreadCard` | 发件人 / 主题；不展示正文 |
| `web_hits` | `WebHitCard` | 标题、摘要、域名；点击走系统打开 |
| `fs_list` / `fs_hits` | `FsCatalogCard` | 文件名；可点则走现有产物预览 / 打开（路径须已在授权根内，由 Rust 保证） |

失败 / 空结果：不投影卡片，让 `reply` 自己说「没有」。

### 5.4 历史回放

只挂 `turn_done` 会在刷新后丢卡片。v1 建议：

- 新表或 `turn_trace` 旁路列存 `blocks_json`（展示 DTO，不含网页正文、不含邮件正文）。
- `dialogue_history` 仍回文本；回放后若有 `eventId`，用轻量 command 按 assistant event 取 blocks（或 history 行附带可选 `blocks`）。
- 旧会话无 blocks → 只渲 Markdown，不尝试从正文反解析。

`events.content` **继续只存 reply 文本**，避免污染记忆抽取与 digest。

### 5.5 和 Markdown 薄层的关系

可与卡片并行、互不替代：

- GFM 表在窄气泡里横向滚动、表头固定（纯展示）。
- 模型写出的 `https://` 链接保持可点（已有）。
- **不**把 Markdown 表自动升级成 `web_hits` 卡（无法区分模型举例和真实检索）。

围栏协议不新增 ```` ```calendar ````。环境段不必为卡片改口；卡片不靠模型点名。

---

## 6. 非目标

| 不做 | 理由 |
|---|---|
| 整轮 UI JSON / A2UI / 任意组件树 | 流式、人格、安全面都不合适 |
| 让模型在回复里输出 blocks JSON | 幻觉与格式失败；本地更差 |
| 对话改 `chat_structured` | 违反 structured-routing 分工 |
| 本地模型出工具卡片 | 本地无工具结果可投影 |
| 卡片上直接改日历 / 发信 / 标已读 | 写操作必须 Ask |
| 把 `web_fetch` 正文铺进气泡 | 过长 + untrusted |
| 为卡片放宽 CSP / `img-src https:` | 沿用现有代拉与系统打开 |
| 替换 `MarkdownText` | 散文、图表、公式仍走富渲染 |

---

## 7. 里程碑（待裁决后开工）

| ID | 内容 | 验收 |
|---|---|---|
| M0 | 本文裁决：做哪些 `kind`、历史是否回放、卡片在正文上还是下 | 书面勾选 §8 |
| M1 | Rust 投影：`web_search` + `calendar_agenda` typed → `blocks`；单测字段白名单、剥 untrusted、空结果不投影 | `pnpm check` + 相关 test |
| M2 | 前端 `DisplayBlocks` + 两张卡；`turn_done` 接入；流式中不出现半截卡 | `tsc` / `npm run test` / lint |
| M3 | `mail_unread` + `fs_list`/`fs_search`；路径点击复用预览门 | 同上 |
| M4 | 历史回放持久化；旧会话降级为纯 Markdown | 切会话再回来卡片仍在 |
| M5 | Markdown 表窄屏滚动（可选薄层） | 宽表不撑破气泡 |

建议默认范围：**M1–M2 先做搜索 + 日程**（结构最清晰、用户感知最强）；邮件 / 文件随 M3。

---

## 8. 待裁决

| ID | 问题 | 推荐 |
|---|---|---|
| Q1 | 卡片相对正文的位置 | **正文下方**（先听人说话，再给可扫数据） |
| Q2 | 历史是否回放卡片 | **要**（否则刷新即丢，和 delivery 同一类遗憾） |
| Q3 | 首批 kind | **`web_hits` + `calendar_agenda`/`calendar_next`** |
| Q4 | 模型 reply 是否还要复述列表 | **允许短复述**；卡片承担完整列表。不在 prompt 里禁止模型列条目（禁了会伤人格） |
| Q5 | `memory_search` 是否进气泡 | **v1 不做**（已有强制召回进上下文；气泡再铺记忆易吵） |

---

## 9. 调研锚点（代码事实）

| 事实 | 位置 |
|---|---|
| 生成结果是 `reply: String` | `dialogue/types.rs` `DialogueOutcome` |
| 流式 delta + `turn_done` | `dialogue/commands.rs` `dialogue_chat_stream`；`frontend/src/hooks/useChat.ts` |
| 历史只有 content | `DialogueBubble`；`ChatPane.bubblesFromHistory` |
| 气泡 Markdown 入口 | `MessageBubble.tsx` → `MarkdownText.tsx` |
| 围栏分派 | `MarkdownCodeBlock.tsx` |
| 工具原文不进正文 | `chatStore.ts` 头注释；`plan-chat-agent-inline/v1` |
| 工具双通道 summary/full | `agent_tools.rs` `ToolOutput` |
| 搜索 hit 结构 | `webtools/search_fetch.rs` `SearchHit`；`web_search_tool` 把 JSON 写入 `full` |
| 日历先压成句子 | `tools.rs` `answer`；`calendar/provider.rs` |
| 邮件未读是文本列表 | `mail/access.rs` `format_unread_list` |
| 文件列表 `full` 已是 JSON | `filetools/read.rs` `fs_list` / `fs_search` |
| trace 已有结构化卡 | `TraceTimeline.tsx` `ToolResultBlock` / `MemoryResultCard` |
| 环境段可渲染声明 | `persona/prompt.rs` `env_segment` |
| 对话不用 structured | `plan-structured-routing.md`；`llm/schema.rs` 仅抽取与 skill 草稿 |
