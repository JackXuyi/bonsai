# 方案：消息生成内容 schema 与多组件展示

| 文档信息 | 内容 |
|---|---|
| 版本 | v2 |
| 日期 | 2026-12-21 |
| 状态 | **已实施**（M1–M3 L2；真机验收待） |
| 前序 | [`v1`](../v1/index.md)（调研底稿；待裁决项已闭合） |
| 上游 | [`plan-md-rich-render/v2`](../../plan-md-rich-render/v2/index.md)；[`plan-chat-agent-inline/v1`](../../plan-chat-agent-inline/v1/index.md)；[`plan-tool-result-paging/v1`](../../plan-tool-result-paging/v1/index.md)；[`plan-structured-routing.md`](../../plan-structured-routing.md)；[`plan-personal-agent-s2/v1`](../../plan-personal-agent-s2/v1/index.md)；[`plan-task-delivery/v1`](../../plan-task-delivery/v1/index.md) |
| 定位约束 | Chat-first；人格独立于模型；对话仍是流式散文；本地零 `tools[]`；能力一份权威（UI 只消费工具输出）；工具原文默认不进对话正文；不复活三级 JSON 管线；不把对话腿改成 `chat_structured` |
| 一句话 | **正文仍是模型散文；搜索与日程由引擎投影成卡片，挂在正文下方；刷新后卡片还在；允许模型在正文里短复述列表。** |

---

## 0. 已裁决

| ID | 裁决 | 含义 |
|---|---|---|
| **Q1** | 卡片放**正文下方** | 先读人格回复，再扫结构化数据 |
| **Q2** | **刷新后还要看到卡片** | 展示 DTO 必须落库；不能只挂在 `turn_done` |
| **Q3** | 首批只做 **搜索 + 日程** | `web_search` → 来源卡；`calendar_agenda` / `calendar_next` / `calendar_search` → 日程卡 |
| **Q4** | **允许**模型在正文里继续短复述列表 | 不改 prompt 去禁止列条目；卡片承担可点、可扫的完整列表 |

沿用 v1、本轮未改口的推荐：

| 项 | 裁决 |
|---|---|
| 路线 | 引擎投影 `blocks[]`；不做模型围栏 JSON；不做整轮 Generative UI |
| `memory_search` / 邮件 / 文件清单 | **首批不做** |
| Markdown 表窄屏滚动 | 可选薄层，不挡首批 |
| 本地腿 | 无 `tools[]`，不出卡片 |

调研事实（生成 schema、工具双通道、历史只回文本）见 [`v1` §1–§3、§9](../v1/index.md)。下文只写闭合后的实施规格。

---

## 1. 用户可感知结果

1. 云端回合里若成功调用了 `web_search` 或日历只读工具，助手气泡在 Markdown 正文**下面**出现对应卡片。
2. 正文仍可出现「搜到这几条」「下午有两场会」这类短复述；卡片给出标题、链接、时间，不要求正文把每一条写全。
3. 流式输出过程中只看到文字；卡片在本轮结束后一次出现。
4. 刷新应用、切走再切回同一会话、向上翻历史，卡片仍在原气泡下方。
5. 旧会话、本地回合、工具失败或空结果：没有卡片，气泡与今天一样。
6. 点搜索标题用系统打开链接；日程卡只读，不在卡片上改日历。

---

## 2. 返回与落库 schema

### 2.1 实时：`DialogueOutcome.blocks`

增量字段，缺省或空数组时行为与今天等价：

```text
blocks?: DisplayBlock[]
```

首批只承认三种 `kind`：

```text
DisplayBlock =
  | { kind: "web_hits";
      query: string;
      hits: { title: string; url: string; snippet: string }[] }
  | { kind: "calendar_agenda";
      day: "today" | "tomorrow";
      items: AgendaItem[] }
  | { kind: "calendar_next";
      item: AgendaItem | null }
  | { kind: "calendar_search";
      query: string;
      items: AgendaItem[] }

AgendaItem = {
  title: string;
  start_at: string;          # 已有 EventItem 字段，本地可读串或 RFC3339，投影时钉一种
  end_at: string;
  all_day: bool;
  calendar_name: string | null;
}
```

不暴露 `external_id`、出席名单、untrusted 前缀、`ToolOutput.full` 原文。

`calendar_next` 在「没有下一场」时：不投影卡片（与空搜索相同），让正文自己说。

### 2.2 持久化：跟回合走，不进 `events.content`

`events.content` **继续只存 reply 文本**，记忆抽取、digest、危机与人格评估都不吃卡片 JSON。

落点：`turn_trace` 增列 `blocks_json TEXT`（展示 DTO 数组；无卡片则 NULL）。

理由：

- `turn_trace.assistant_event_id` 已对齐助手 `events.id`，历史气泡已有 `eventId`。
- 已有索引 `idx_turn_trace_asst`。
- 遗忘 / 按事件回滚已删对应 `turn_trace`，卡片不会变成孤儿。

实施时 `SCHEMA_VERSION` 从当前 **29** 升到 **30**（以开工时仓库值为准，只加这一列）。`schema_sql.rs` 新库与 migrate 双写。

写入时机：与本轮 `persist_model_turn` / trace 收尾同一把写锁；`blocks` 为空则不写或写 NULL。

### 2.3 回放：历史行带上 blocks

`DialogueBubble` 增加可选 `blocks`。`dialogue_bubbles` 对 assistant 行 `LEFT JOIN turn_trace ON assistant_event_id = events.id`，把 `blocks_json` 解析进返回值。解析失败当作无卡片，不让整页历史失败。

前端：

- `DialogueBubble` 类型补 `blocks?`
- `bubblesFromHistory` 写入 `ChatMessage.blocks`
- 向上分页同一条路径，避免「最新一页有卡、旧页没有」

不另做「先回放文本、再逐条 `turn_trace_get`」——历史一页最多 200 行，N+1 会抖。

导出 / 换机：若会话导出含对话历史，**SHOULD** 一并带上 `blocks_json`（或等价展示 DTO）。首批若导出仍只含 `events.content`，须在 PR 写明「换机后卡片不在」；能顺手带上则带上。

---

## 3. 投影规则

```text
cloud_tool_loop 一次成功的只读 tool_call
  → 工具内 typed 值（Vec<SearchHit> / Vec<EventItem>）
  → display_project(name, args, typed)
  → 累加到本轮 blocks
turn_done + 落库 blocks_json
```

| 规则 | 规格 |
|---|---|
| 来源 | **只**用工具实现里的 typed 列表。禁止 parse 模型正文，禁止 parse 日历中文句 `tools::answer` |
| 日历 | provider 在调用 `tools::answer` 的同时把 `Vec<EventItem>` 留给投影；summary 给模型的句子不变 |
| 搜索 | 从 `web_search` 已有 `Vec<SearchHit>` 投影；剥 untrusted；URL 只保留 `http`/`https` |
| 成功 | `outcome=ok` 且有可展示条目才投影 |
| 空 / 失败 / 拒绝 | 不投影 |
| 同工具多次 | 按调用序保留，本轮最多 **4** 块；超出丢弃，卡片不假装「已展示全部」——详情仍可从工具详情看 |
| 条数帽 | 搜索 hits ≤ 工具本轮实际返回条数（现网上限仍由 `web_search` 自己裁）；日程 items 与工具返回一致，单卡最多展示工具已返回的全部（日历日本身有界） |
| 字段裁剪 | title / snippet / query 超长在 Rust 截断（建议 title 120、snippet 200、query 80 字） |
| 本地 / 危机 / 无模型 | `blocks` 省略 |

`web_fetch`、MCP、文件、邮件、记忆检索：本版不投影。

---

## 4. 前端布局与组件

气泡内顺序（助手、非流式）：

```text
MarkdownText(reply)          # 可含模型短复述的列表
StanceMark / note            # 维持现有相对位置：立场仍贴正文
DisplayBlocks(blocks)        # 正文下方；无 blocks 则不占位
failure / cta
DeliveryReport
ToolTurnDetails
MessageActions
```

立场标记继续贴在正文后、卡片前，避免「它不同意」跑到搜索卡下面。

| kind | 组件 | 只读交互 |
|---|---|---|
| `web_hits` | `WebHitCard` | 标题、摘要、域名；点击标题 → 系统打开该 URL（沿用现有外链，不扩 CSP） |
| `calendar_agenda` / `calendar_search` | `AgendaCard` | 时间 + 标题；全天单独样式；日历名作弱标签 |
| `calendar_next` | `AgendaCard`（单条） | 同上 |

文件落点（均 ≤700 行）：

```text
frontend/src/components/chat/DisplayBlocks.tsx
frontend/src/components/chat/WebHitCard.tsx
frontend/src/components/chat/AgendaCard.tsx
frontend/src/lib/types/dialogue.ts          # DisplayBlock
src-tauri/src/dialogue/display_blocks.rs    # 投影 + 校验
```

`MessageBubble.tsx` 只负责在正文下挂 `DisplayBlocks`。卡片样式走现有 token 与 Tailwind，不新开 CSS 文件。

流式中 `streaming=true`：不渲染卡片。`turn_done` 写入 `blocks` 后再出现。

---

## 5. 模型正文（Q4）

- **不**在环境段或 tool guidance 里加「不要列清单 / 不要复述搜索结果」。
- 卡片与正文允许信息重叠：正文负责口吻与取舍，卡片负责可点链接与完整时间。
- 不要求模型输出任何 `kind` 或 JSON。
- 环境段可渲染声明维持 mermaid / markmap / html / 公式 / 图片，不新增围栏协议。

---

## 6. 非目标（本版）

| 不做 | 理由 |
|---|---|
| 邮件未读卡、文件目录卡 | Q3 首批只做搜索 + 日程 |
| `memory_search` 进气泡 | 强制召回已进上下文；气泡再铺易吵 |
| 卡片放正文上方 | Q1 |
| 只在内存里挂卡片 | Q2 |
| 禁止模型短复述 | Q4 |
| 整轮 UI JSON / 模型围栏 JSON / 对话 `chat_structured` | 同 v1 |
| 卡片上创建日程、发信 | 写操作必须 Ask |
| 为卡片放宽 CSP | 外链走系统打开 |

---

## 7. 里程碑

| ID | 内容 | 验收 |
|---|---|---|
| M0 | Q1–Q4 已闭合（本文） | — |
| M1 | Rust：`display_project` + `web_search` / 日历三只读工具 typed 投影；`DialogueOutcome.blocks`；单测白名单、剥 untrusted、空结果不投影、非法 URL 丢弃 | 根目录 `pnpm check`；相关 `pnpm test` |
| M2 | 前端：`WebHitCard` + `AgendaCard`；正文下方；`turn_done` 接入；流式中无卡 | `cd frontend && npx tsc --noEmit`；`npm run test`；改组件时 `npm run lint` |
| M3 | `SCHEMA_VERSION` 升版；`turn_trace.blocks_json`；`dialogue_bubbles` 带回 blocks；回放与分页 | 刷新 / 切会话 / 上翻后卡片仍在；旧行无卡不报错 |
| M4 | （可选）GFM 表窄屏横滚 | 宽表不撑破气泡 |

首批交付 = **M1–M3**。M4 不阻塞。

---

## 8. 验收清单

- [ ] 云端问「搜一下 …」：正文下出现来源卡，链接可打开；正文仍可有短复述
- [ ] 云端问「今天有什么安排」：正文下出现日程卡，时间与标题来自日历工具，不是从正文反解析
- [ ] 搜索无结果 / 日历未授权：无卡片，失败或空态仍由正文或现有错误说话
- [ ] 流式过程中不闪卡片
- [ ] 刷新、切会话、上翻历史：卡片仍在对应助手气泡下方
- [ ] 本地模式同一问法：无卡片
- [ ] 展开工具详情仍可用；卡片不是 `full` JSON 原文
- [ ] 旧会话回放不崩

---

## 9. 实施锚点

| 事实 | 位置 |
|---|---|
| `DialogueOutcome` | `src-tauri/src/dialogue/types.rs` |
| 流式 `turn_done` | `dialogue/commands.rs`；`frontend/src/hooks/useChat.ts` |
| 历史行 | `memory/db/chat.rs` `DialogueBubble` / `dialogue_bubbles` |
| 回放 | `ChatPane.bubblesFromHistory` |
| `turn_trace.assistant_event_id` | `schema_sql.rs`；`SCHEMA_VERSION = 30`（已升版） |
| 搜索 typed hit | `webtools/search_fetch.rs` `SearchHit` |
| 日历 typed 事件 | `calendar/types.rs` `EventItem`；provider 现只把 `tools::answer` 句子交给模型 |
| 气泡入口 | `MessageBubble.tsx` → `MarkdownText.tsx` |

---

## 10. 实施回填（2026-12-23）

- M1：`dialogue/display_blocks.rs` 从 typed `SearchHit` / `EventItem` 投影；`ToolOutput.display`
  由 `web_search` 与日历三只读工具填充，`cloud_tool_loop` 按调用序累计（≤4 块，工具名↔
  kind 白名单）；`DialogueOutcome.blocks` 随 `turn_done` 回前端。
- M3：`turn_trace.blocks_json`（`SCHEMA_VERSION` 30）；`dialogue_bubbles` 用
  `turn_trace.assistant_event_id` 带回 blocks，坏 JSON 当无卡片、整页不失败。
- M2：`DisplayBlocks` / `WebHitCard` / `AgendaCard` 挂正文下方（在立场标记之后、卡片之前，
  见 §4 说明；原图次序与说明矛盾，按说明修正）；流式中不渲染；历史分页同一路径。
- 验收：Rust 965 passed / 1 ignored；frontend 468 tests；tsc / lint 通过。
  **L3 真机（真实搜索 / 日历授权、刷新与翻页）未验。**
