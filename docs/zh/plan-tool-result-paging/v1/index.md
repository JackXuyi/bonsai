# 方案：Tool 结果过长 → 分段切割与续读（全工具覆盖）

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-03 |
| 状态 | **已实施（M0–M3 代码；M4 真机抽检待做）** |
| 上游 | [`plan-files.md`](../../plan-files.md)；[`plan-web.md`](../../plan-web.md)；[`plan-context.md`](../../plan-context.md) §6.6 / [`plan-context/v1`](../../plan-context/v1/index.md)；[`plan-external-content/v1`](../../plan-external-content/v1/index.md)；挂载源 [`mount/inventory.rs`](../../../../src-tauri/src/mount/inventory.rs) |
| 定位约束 | 本地零 `tools[]`；能力一份权威（不新开平行读工具）；untrusted 硬标签；正文默认不落 facts；Chat Completion `tool_call_id` 配对不破 |
| 一句话 | **挂载清单里每一个工具都归入 BodyPaging / CatalogBound / AckOnly 之一；连续正文按字符切段+续读且单段不被 compact 腰斩；目录类有界且截断可见；确认类短回执** |

---

## 0. 问题

今天过长处理是「各写各的帽 + 最后靠 `compact_tool_result` 兜底」：

| 路径 | 现状帽 | 失败模式 |
|---|---|---|
| `fs_read` | 分段 4000/8000 | 纯 CJK 仍可能 > `CAP_TOOL_RESULT=3000` → head+tail 丢中段 |
| `web_fetch` | 硬截 8000，无续读 | 尾不可达；再被 compact ≈1350 |
| `shell_run` | stdout 截 16000 | 一次 dump → compact 腰斩；尾不可达 |
| `skill_load` | 包体 ≤16KiB 整份喂入 | 同上 |
| MCP tool / `mcp_resource_read` | remote 200 / local 16k | remote 几乎读不到；local 仍撞 compact |
| `memory_search` / `perception_search` | 1600 / 800 字硬裁 | 有界但截断语义弱 |
| `fs_search` / `fs_list` | summary 再 clip 200 | 命中多时静默丢尾 |
| 其余 Ack / 日历 / 邮件头 / market | 短回执或小列表 | 多数安全，缺统一断言 |

产品目标：**全工具有明确过长策略**——连续原文可多轮读完；目录类有界且「未展示完」可见；确认类永不灌正文。

---

## 1. 目标与非目标

### 目标

1. **全量归类无遗漏**：以 `mount::sources()` + 协议工具为清单，每个工具名落入 §2 三模式之一（见 §4 总表）。
2. **BodyPaging 统一算法**：字符 `offset` / `max_chars`、换行吸附、续读契约、单段 `estimate(summary) ≤ CAP_TOOL_RESULT`。
3. **CatalogBound 截断可见**：列表/检索类硬顶条目或总长；触顶 MUST 带「还有更多 / 请收窄」类提示，禁止静默砍尾冒充读完。
4. **AckOnly 短回执**：写操作/安装/标已读等只回状态句；单测断言远低于 CAP。
5. **不新开平行工具名**：续读仍调原名；禁止 `*_more` / `*_page` 第二权威。
6. **安全不回退**：untrusted、审计不记正文、开关语义不变；MCP 分页前先 `mask_secrets`。

### 非目标

| 不做 | 理由 |
|---|---|
| OCR / SPA 渲染 / 任意二进制解码 | 无可读文本则显式错误 |
| 向量化后再检索片段 | 另案 |
| 引擎自动连打 N 段通读 | 抢云端请求护栏 |
| 分段正文进 facts | G-12 |
| 本地挂 `tools[]` | AGENTS |
| 取消 `compact_tool_result` | 仍作 L2 护栏 |
| 跨会话持久缓存表 | 本期仅本轮内存缓存 |
| 给 AckOnly / 协议工具加 offset | 无连续正文可切 |

---

## 2. 三模式（全工具唯一分类）

每个工具 **MUST** 恰好属于一种：

| 模式 | 何时用 | 过长策略 | 续读 |
|---|---|---|---|
| **A · BodyPaging** | 返回体是一篇连续可读正文 | `page_segment`；单段 ≤ CAP | 同工具 + `offset`（或 `_bonsai_offset`） |
| **B · CatalogBound** | 条目列表 / 检索摘要 / 日程卡片 | 条目数 + 渲染总长双硬顶；触顶显式提示 | **不**做字符窗；靠收窄 query / day / path 或「下一批」参数（若已有） |
| **C · AckOnly** | 确认、状态、错误短句 | 固定短模板；禁止附带大段原文 | 无 |

```text
原文或结果
   │
   ├─ A 连续正文 ──▶ page_segment ──▶ summary（可续读）──▶ L2 compact（应 None）
   ├─ B 目录/检索 ──▶ 有界渲染 + 触顶提示 ──▶ summary（应 ≪ CAP）
   └─ C 确认短句 ──▶ 固定模板 ──▶ summary（应 ≪ CAP）
```

L2 `compact_tool_result` 对 A 的达标产出应返回 `None`；对 B/C 同理。若仍触发 → 实现 bug。

---

## 3. 详细切割方案（模式 A）

### 3.1 术语

| 词 | 定义 |
|---|---|
| **原文** `text` | 工具侧完整可读 UTF-8（文件 / 网页抽取 / shell 合并输出 / skill 正文 / MCP text / resource 文本） |
| **总长** `total` | `text.chars().count()`（Unicode 标量，非字节） |
| **offset / max_chars** | 窗起点（0-based）与请求窗长 |
| **segment** | 吸附后的字符切片 |
| **脚手架** | untrusted、来源元数据、大纲、范围行、续读句 |
| **summary** | 脚手架 + segment；唯一喂模型的工具结果正文 |

### 3.2 常量（锁定）

对齐 `CAP_TOOL_RESULT = 3000` token。CJK ≈1.0 token/字 → 正文窗必须给脚手架留余量。

| 常量 | 值 | 含义 |
|---|---|---|
| `PAGE_BODY_DEFAULT` | **2000** 字 | 默认正文窗 |
| `PAGE_BODY_MAX` | **2400** 字 | 硬顶（再高 CJK 必撞 CAP） |
| `PAGE_BODY_MIN` | **1** | `max_chars=0` 钳到 1 |
| `PAGE_SCAFFOLD_RESERVE` | **500** token | untrusted+元数据+大纲+续读 |
| `OUTLINE_MAX_ITEMS` | **30** | 首读大纲条数 |
| `OUTLINE_ITEM_CHARS` | **80** | 单条大纲 |
| `SNAP_NEWLINE_SLACK` | **40** 字 | 段尾换行吸附松弛窗 |
| `TURN_CACHE_MAX_ENTRIES` | **8** | 本轮正文缓存总条数（web / MCP / resource / shell 共用预算） |

历史 `READ_SUMMARY_CHARS=4000` / `FETCH_SUMMARY_CHARS=8000` / shell `OUTPUT_CAP=16000` 作为「一次 dump」**退役**；短文整读阈值 = `PAGE_BODY_DEFAULT`。

### 3.3 算法（权威伪代码）

```text
page_segment(text, offset, max_chars, opts) -> PageSlice

  total ← chars(text)
  if total == 0: return Empty

  seg_len ← clamp(max_chars ?? PAGE_BODY_DEFAULT, PAGE_BODY_MIN, PAGE_BODY_MAX)

  if offset == 0 and total ≤ PAGE_BODY_DEFAULT and opts.allow_short_passthrough:
      return WholeDocument(text)    # 无大纲、无续读句

  if offset ≥ total:
      return PastEnd(total, offset)

  raw_end ← min(offset + seg_len, total)
  end ← snap_end_to_newline(text, offset, raw_end, SNAP_NEWLINE_SLACK)
  # 仅在 (raw_end−slack, raw_end] 找 '\n'；切后会空段则放弃吸附
  segment ← chars(text)[offset .. end)

  outline ← (offset == 0 and opts.outline) ? extract_outline(text) : []
  more ← end < total
  return Window { total, offset, end, segment, outline, more, next_offset: end }
```

**只动 `end`，不动 `offset`**（同 offset 幂等）。

禁止：按字节切、按 BPE 切、只留 head 不给续读、按原文比例留 90%。

### 3.4 模型可见包

首读进入分页：

```text
【untrusted：…】
来源：{kind_label}（共 {total} 字符）
{可选路径/URL/标题}

【全文大纲】   # 可空则整块省略
- …

（以下为第 1–{end} 字符）
{segment}

…[未读完：共 {total} 字符，已读 {end}。继续读请再调 {tool}，传 {续读 JSON}]
```

续读 / 末段：范围行 + segment +「未读完」或「已到末尾」。

**续读 JSON 模板**：

| 工具 | 提示内 JSON |
|---|---|
| `fs_read` | `{"path":"…","offset":N}` |
| `web_fetch` | `{"url":"…","offset":N}` |
| `shell_run` | 同 argv + `"offset":N`（命中本轮缓存，不重跑命令） |
| `skill_load` | `{"name":"…","offset":N}` |
| MCP 工具 | 原参数 + `"_bonsai_offset":N`（剥离后再 forward 上游） |
| `mcp_resource_read` | `{"server":"…","uri":"…","offset":N}` |

### 3.5 与 CAP 数值闭环

```text
estimate(scaffold+outline) ≤ 500
estimate(segment)          ≤ 2400   # CJK 最坏
合计                       ≤ 2900 < CAP_TOOL_RESULT(3000)
```

仍超：先丢大纲尾条目 → 再缩 segment（仍吸附）。**禁止**靠 L2 compact 收拾分页结果。

### 3.6 本轮正文缓存（A 模式共用）

键 → 完整 `text`（+ 可选 title）。生命周期：本轮结束丢弃。

| 键形态 | 适用 |
|---|---|
| `web:{final_url}` | `web_fetch` |
| `shell:{workspace}:{argv_hash}` | `shell_run` 续读（**不**重执行） |
| `skill:{pack_id}` | `skill_load` |
| `mcp:{server}:{tool}:{args_hash}` | MCP tools |
| `mcpres:{server}:{uri}` | `mcp_resource_read` |

`fs_read` 不强制缓存（本地文件可重读）；PDF 抽取成本高时可选用同路径键，非 MUST。

条数总预算 `TURN_CACHE_MAX_ENTRIES=8`；超出按插入序淘汰。

### 3.7 流程

```mermaid
flowchart TD
  call[Any Mode A ToolCall]
  load[Load full text or turn cache]
  page[page_segment]
  short{short passthrough}
  whole[WholeDocument]
  past{offset ge total}
  pastEnd[PastEnd]
  win[scaffold plus segment]
  fit{estimate le CAP}
  trim[trim outline then body]
  out[ToolOutput summary]
  model[Model may continue]

  call --> load --> page
  page --> short
  short -->|yes| whole --> out
  short -->|no| past
  past -->|yes| pastEnd --> out
  past -->|no| win --> fit
  fit -->|no| trim --> fit
  fit -->|yes| out --> model
  model -->|offset| call
```

---

## 4. 全工具总表（权威清单）

来源：`mount/inventory.rs` 的 settings/mount 描述符 + 对话协议工具。  
**新增工具时 MUST 同步改本表**，并选 A/B/C。

### 4.1 模式 A · BodyPaging（连续正文）

| 工具 | 原文来源 | 现状问题 | 本版动作 |
|---|---|---|---|
| `fs_read` | 文件 / PDF 文本层 | 默认 4000/顶 8000，可撞 CAP | 校准默认 **2000** / 顶 **2400**；换行吸附；调共享 `page_segment` |
| `web_fetch` | 抽取正文 | 8000 硬截无续读 | `offset`/`max_chars`；废止一次 dump；turn cache |
| `shell_run` | stdout+stderr 合并 | 截 16k 一次喂入 | 先收满（仍可保留进程侧安全帽防 OOM，见下）再 `page_segment`；续读走 cache **禁止重跑** |
| `skill_load` | SKILL.md + refs | ≤16KiB 整份 summary | `page_segment`；`offset` 进 schema；短包整读 |
| MCP 各 tool（动态名） | 上游 text 拼接 | remote 200 / local 16k | 引擎 mask→page；`_bonsai_offset`；cache |
| `mcp_resource_read` | resource 文本 | 同 MCP 帽 | 原生加 `offset`/`max_chars`（自有 schema）；cache |

**`shell_run` 进程侧安全帽**：执行阶段可继续限制读入上限（防恶意命令喷数据拖死进程），但 **MUST** 在 summary 声明「输出共 N 字，已缓冲 M 字」；若 M&lt;N（真截断），属数据丢失，续读只能覆盖已缓冲部分，并明示「未捕获尾部」。目标是：在缓冲完整时，分页可读完缓冲原文。

### 4.2 模式 B · CatalogBound（有界目录 / 检索）

原则：**不**对渲染串做字符续读（那会逼模型「读完」一份已被裁过的假全文）。触顶 = 诚实提示 + 引导收窄条件。

| 工具 | 现行有界 | 本版 MUST |
|---|---|---|
| `fs_search` | 最多 20 hit；summary 再 clip 200 | 渲染完整命中列表至条目帽；总长估 token ≤ CAP；触顶句「还有命中未列出，请收窄 query/path」；**去掉**把有效命中再压成 200 字以致不可用 |
| `fs_list` | 直接子项；summary clip 200 | 同左：条目全展示或触顶提示；单条名 clip；总长 ≤ CAP |
| `web_search` | ≤5 条；summary clip 200 | 保持 ≤5；每条标题/URL/摘要字段各自短帽；总长 ≤ CAP；空结果诚实 |
| `memory_search` | `SUMMARY_TOTAL_CHARS=1600` | 保持有界；触顶/无结果文案保留；断言 `compact` None |
| `perception_search` | `SUMMARY_TOTAL_CHARS=800` | 同上 |
| `calendar_agenda` / `calendar_next` / `calendar_search` | 日程卡片串 | 事件条数合理上限（沿用现实现）；总 summary ≤ CAP；过密日触顶「仅列出前 K 场，请换 day/query」 |
| `mail_unread` | `MAX_UNREAD=5`，仅元数据 | 保持；不读正文（非目标不变） |
| `market_search` | truncate 200 | 目录命中有界列表；触顶可见；总长 ≤ CAP |
| `mcp_resources_list` | 拼接各 server 行 | 行数/总长双顶；触顶提示；超长 server 名 clip |

B 类统一验收：`estimate(summary) ≤ CAP_TOOL_RESULT` 且触顶时 summary **含**未列完语义（固定短语，便于单测）。

### 4.3 模式 C · AckOnly（短确认）

| 工具 | 回执形态 |
|---|---|
| `fs_write` / `fs_copy` / `fs_move` / `fs_delete` / `fs_edit` | 路径 + 成功/错误短句；**不**回写文件正文 |
| `mail_mark_read` / `mail_compose_draft` | 状态句；草稿不回灌大正文 |
| `market_install` | 安装结果短句（≤200 字级） |

断言：`chars(summary) ≤ 400`（或等价远低于 CAP）；失败走结构化 Err，不塞 stack/正文。

### 4.4 协议 / 非挂载内容工具（登记但不分页）

| 工具 | 归类 | 说明 |
|---|---|---|
| `submit_plan` / `plan_confirm` | 协议 | 计划 JSON / 确认；非正文阅读；不走 A |
| `route_domains` | 协议 | 域路由；短结果 |
| Skill 目录名（非 `skill_load`） | 目录披露 | 仅 tools[] 名与短 summary；正文只经 `skill_load`（A） |

以上 **不**加 `offset`；若异常超长 → L2 compact 护栏 + 修生成侧 bug。

### 4.5 模式判定规则（新增工具用）

```text
if 返回主要是「一篇连续可读文本」且用户可能要读完:
    → A BodyPaging
else if 返回主要是「多条记录的列表/检索摘要」:
    → B CatalogBound
else:
    → C AckOnly
```

禁止：B/C 工具为「省事」整份 dump 再靠 compact；禁止 A 工具只截断不给续读。

---

## 5. 分工具落地细节

### 5.1 `fs_read`（A，校准）

| 项 | 旧 | 新 |
|---|---|---|
| 默认段 | 4000 | **2000** |
| 硬顶 | 8000 | **2400** |
| 短文阈值 | ≤4000 | ≤2000 |
| 段尾 | 直接 take | 换行吸附 |
| 实现 | `read.rs` 内联 | 调 `tool_paging::page_segment` |

### 5.2 `web_fetch`（A）

参数增加 `offset`/`max_chars`；cache 键最终 URL；大纲启发式（title + 短行）；废止 8000 dump 主路径。SSRF/2MB/超时闸门不变。

### 5.3 `shell_run`（A）

- Schema 增加可选 `offset`/`max_chars`。
- 首次：执行 → 缓冲全文（受进程安全帽）→ page → 写入 turn cache。
- 续读：同 argv 命中 cache → 只 page，**MUST NOT** 再 `Command::spawn`。
- Descriptor 写明：长输出分段；续读不重跑。

### 5.4 `skill_load`（A）

- 组装 body+refs 后 page；短包 WholeDocument。
- 续读同 `name`+`offset`；pack 正文已在内存，不必 cache 也可，但写入 cache 可与统一路径一致。

### 5.5 MCP tools（A，引擎侧）

1. 剥离 `_bonsai_*` 后调上游（首次）。
2. `mask_secrets(full)` → `page_segment` → summary。
3. `more` 时提示带原参 + `_bonsai_offset`。
4. 续读命中 cache → 不打上游。

remote/local **同一套分页**（取消「remote 只 200」作为模型主路径）。

### 5.6 `mcp_resource_read`（A）

自有 schema 直接加 `offset`/`max_chars`（不必 `_bonsai_*`）。list 为 B。

### 5.7 全部 B 工具

共享小助手（可放 `tool_paging`）：`catalog_fit(lines, cap_tokens) -> (kept, truncated)`，末行固定 `…[未列出：已达上限，请收窄条件]`。  
`fs_search`/`fs_list`：**删除**对已渲染命中再 `clip_chars(..., 200)` 的二次致盲（或仅 clip 单行字段，不 clip 整包至 200）。

### 5.8 全部 C 工具

保持短模板；加单测上限；禁止「成功时把 content 回显进 summary」。

---

## 6. 对话循环与预算

- 每段 / 每次工具调用仍走既有 `cloud_tool_loop` + `execute_audited`；不新开循环。
- 请求护栏照旧；是否通读由模型决定。
- 跨轮 `CAP_PRIOR_TOOLS` 只回放短摘要，不回放各段正文；新轮需正文则重调工具。
- 分页只改 tool 消息 content，不删配对消息。

---

## 7. 代码落点

| 区域 | 文件 | 动作 |
|---|---|---|
| 共享 | 新建 `src-tauri/src/tool_paging.rs`（≤700 行） | A：`page_segment` / snap / format；B：`catalog_fit`；常量；turn cache 类型 |
| 文件 | `filetools/read.rs` `caps.rs` `provider.rs` | A 校准；B 去掉整包 200 致盲 |
| 网页 | `webtools/*` | A 分页 + cache |
| Shell | `shell/exec.rs` `policy.rs` | A 分页 + cache；禁续读重跑 |
| Skill | `skill/load.rs` | A 分页 |
| MCP | `mcp.rs` `mcp_proto.rs` | A 分页；resource offset；B list |
| 检索/日历/邮/市场 | `memory_search` `perception_search` `tools.rs` `mail` `market` | B 触顶可见 + CAP 断言 |
| 写路径 | `filetools` mutate/edit、mail 写、market_install | C 短回执断言 |
| 接线 | `dialogue/cloud_loop.rs` / kit | 挂载 turn cache；summary 出口可选 debug assert |
| 测例 | 各模块 + `context/tests` | §9；A 产出 `compact_tool_result.is_none()` |
| 文档 | 本文；index / plan-web / plan-context / plan-files 已挂链 | 实施后回写状态 |

禁止：前端切割；skill 平行实现读页；第二 tool loop。

---

## 8. 里程碑

| ID | 范围 | 验收 |
|---|---|---|
| **M0** | `tool_paging` 纯函数 + turn cache 类型 | 单测：短文/中段/末段/past-end/吸附/CJK/catalog_fit |
| **M1** | 全部 **A**：fs_read 校准、web_fetch、shell_run、skill_load、MCP tool、mcp_resource_read | 各工具可续读至末尾；分页 summary compact=None；shell 续读不重跑 |
| **M2** | 全部 **B**：fs_search/list、web_search、memory/perception、calendar_*、mail_unread、market_search、mcp_resources_list | 触顶可见；estimate≤CAP；fs_* 不再 200 字致盲 |
| **M3** | 全部 **C** 断言 + 协议工具登记 | 短回执上限单测 |
| **M4** | 文档状态→已实施 + L3 抽检 | 长文件/长网页/长 shell/长 MCP/检索触顶各 1 条 |

建议：M0→M1→M2→M3；M1 可按 fs→web→shell→skill→MCP 子 PR，但合入前总表 A 列须全绿。

---

## 9. 验收用例

| ID | 模式 | Given / When / Then |
|---|---|---|
| P1 | A | 3000 字汉字文件 / `fs_read` → 首段≤2000+续读 offset；compact None |
| P2 | A | 连续 offset 至末尾 → 「已到末尾」；拼接==原文 |
| P3 | A | 长网页两次同 URL → 只抓 1 次网；段序相接 |
| P4 | A | `shell_run` 输出 5k 字 → 分页；第二次带 offset → 进程不再 spawn |
| P5 | A | `skill_load` 大包 → 首窗+offset；续读拼回全文 |
| P6 | A | MCP 10k → 首窗+`_bonsai_offset`；续读不打上游 |
| P7 | A | `mcp_resource_read` 长资源 → 原生 offset 续读 |
| P8 | B | `fs_search` 很多命中 → 列表可用且触顶提示；非 200 字一团 |
| P9 | B | `memory_search` / `web_search` / `calendar_agenda` → estimate≤CAP |
| P10 | C | `fs_write` 成功 → summary 无文件正文；长度短帽 |
| P11 | 全 | 总表每个工具名有且仅有一种模式（文档+测或静态列表测） |

---

## 10. 风险与对策

| 风险 | 对策 |
|---|---|
| 模型不续读 | 强提示 + descriptor；大纲跳读；接受「未续读=未读完」 |
| A 默认 2000 体感变碎 | 用完整可读换单次宽度；仅允许在 ≤CAP 前提下微调常量 |
| shell 续读误重跑 | cache 键含 argv；单测断言 spawn 次数 |
| MCP `_bonsai_*` 泄漏给上游 | 转发前剥离 |
| B 放开 fs_search 200 后变长 | `catalog_fit` 按 token 裁条目，不裁成致盲短串 |
| 新工具漏归类 | §4.5 + CI/单测维护工具名集合 |

---

## 11. 对既有文档的收口

| 文档 | 动作 |
|---|---|
| [`plan-web.md`](../../plan-web.md) §7.2 | 已挂链本文 |
| [`plan-context.md`](../../plan-context.md) §6.6 | 已挂链；主路径 L1 分页 |
| [`plan-files.md`](../../plan-files.md) | 已挂链默认段校准 |
| 本文 | **全工具过长策略唯一权威** |

---

## 12. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-12-03 | 初稿：L1 分页；fs/web/MCP |
| v1 修订 | 2026-12-03 | **全工具覆盖**：A/B/C 三模式；总表含 mount 全部 Builtin/MCP/Skill/Shell/Market/Resource 与协议工具；shell/skill_load/resource 纳入 A；检索/日历/邮/市场纳入 B；写路径 C；里程碑 M0–M4 按模式推进 |
| v1 落地 | 2026-12-03 | `tool_paging` + `TurnBodyCache`；`execute_audited` 续读短接；fs_read 校准；web/shell/skill/MCP/resource 走 A；fs_search/list/resources_list 走 catalog_fit；AckOnly 短回执断言 |
