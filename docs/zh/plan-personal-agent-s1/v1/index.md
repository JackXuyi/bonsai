# 方案：Personal Agent S1 — 办事入口 + 日历最小创建

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-16 |
| 状态 | **已实施（L2）** — 2026-12-16；M0+M1 合入；M2 真机待勾 |
| 上游 | 产品 review（Personal Agent）；[`roadmap-warm-personal-agent/v1`](../../roadmap-warm-personal-agent/v1/index.md)；[`roadmap-architecture-r2/v3`](../../roadmap-architecture-r2/v3/index.md)；[`roadmap-agent-capabilities.md`](../../roadmap-agent-capabilities.md) G-06 邻域写闭环；[`plan-calendar.md`](../../plan-calendar.md)（只读基线）；[`plan-calendar-cloud-fc/v1`](../../plan-calendar-cloud-fc/v1/index.md)；[`plan-task-delivery/v1`](../../plan-task-delivery/v1/index.md)（Ask/Plan/Do） |
| 定位约束 | 本地优先；本地零 `tools[]`；能力一份权威；Ask-first；Denied ≠ empty；日程标题不进长期记忆；**不**开 Computer Use / 邮件发送 / 日历改删 |
| 一句话 | **让「帮我约个会」在真机上走通：云端 + 做 + Ask → EventKit 里真有一条事件；入口可发现，不另造第二套 Agent 模式** |

---

## 0. 结论与闸门

### 0.1 为何是 S1

Personal Agent 与「带工具的陪伴」的分界，是用户能否用一句话**改真实世界状态**。  
现状：日历只读（`calendar/mod.rs` **No writes**）、Composer 已有 Ask|Plan|Do 与云端模型切换，但「要办事」路径不可发现，且写闭环为零。

本 Sprint **只交付两条用户可感知结果**：

| # | 用户故事 | 成功标准 |
|---|---|---|
| U1 | 「我想让它帮我办事」 | ≤3 步切到云端 + 模式「做」；本地仍诚实提示，不装会办 |
| U2 | 「帮我约明天下午 3 点开会」 | 云端 FC → Ask 卡展示标题/时间/冲突 → 批准 → 系统日历出现事件 |

### 0.2 与既有轨关系

| 轨 | 本方案角色 |
|---|---|
| R2 / W0 | **不替代** Chat-first 稳态；S1 假定主路径已可聊可授权 |
| warm-personal-agent W4 | **不抢** 语音；本页是能力写闭环，非通道扩展 |
| plan-calendar | **显式修订**「全期不做写」→ 本版仅开放 **create**；改/删仍缓做 |
| task-delivery | **复用** `run_mode` / Ask 内联；不新增平行「Craft」模式 |

### 0.3 明确不做（S1）

| 不做 | 理由 |
|---|---|
| `calendar_update` / `calendar_delete` / 改期 | 冲突与撤销面更大；先验证 create |
| 重复规则、邀请参会人、多日历智能选择 | MVP 只写默认可写日历 |
| 邮件 `send` | 归 S2 |
| proactive / `action_rank` 接 Remind | 归 S3 |
| 本地挂日历写工具 | AGENTS 硬约束 |
| 静默写入、一揽子批准「本会话所有日历写」默认开 | Ask-first；「本会话允许」可复用既有钩子，但**首次 create 必须显式 Ask** |
| 新垂直：MCP / Skill 市场 / 3D | 与 S1 无关 |

---

## 1. 现状锚点（代码事实）

| 事实 | 位置 | 含义 |
|---|---|---|
| 日历 **No writes** | `calendar/mod.rs` 头注释；`CalendarSource` 仅 `events_between` | 写路径需扩 trait + EventKit `saveEvent` |
| 只读三工具 FC | `tools.rs` `CalendarToolsProvider`；`calendar_agenda/next/search` | 新增 `calendar_create` 同 provider，勿平行实现 |
| 挂载条件 | `mount/inventory.rs`：云端 + `tools.calendar.enabled` | 写工具再加 `tools.calendar.write` |
| 权限四态 | `CalendarAccess`；`WriteOnly` **不可读** | create 前冲突预览 **要求 Full**；WriteOnly → 明确错误，不降级盲写 |
| TCC / Info.plist | 已有 Full / WriteOnly usage 文案 | 仍只请求 Full；不另弹 WriteOnly 路径 |
| Ask 管线 | `agent_tools::ToolAccess::Ask` + 聊天内联批准 | create = Ask，对齐 `mail_draft` / `fs_write` |
| 会话模式 | `sessions.run_mode` ask\|plan\|do；Composer `ComposerMoreMenu` | 「做」= standard preset，可挂写工具 |
| 本地诚实 | `dialogue/local_honesty.rs` | 本地日历意图不代办；可增强「一键切云端+做」 |
| 预留键 | `plan-calendar.md`：`tools.calendar.write` 恒 0 | **本版启用**该键（默认 0） |
| 审计 | `tool_calls` 只记计数/结果，不记标题 | create 同口径：`action=create`，detail 无 title |

---

## 2. 产品裁决（待确认默认）

| ID | 议题 | **推荐默认** | 备选 | 理由 |
|---|---|---|---|---|
| **D1** | 办事入口形态 | **增强既有路径**：空态/诚实条 CTA「切到云端并设为做」+ Composer 模式文案微调；**不**新增顶栏第四模式 | 单独「办事」大开关 | 避免第二套心智；Ask/Plan/Do 已是执行面 |
| **D2** | 写开关 | `tools.calendar.write` 独立，默认 **关**；打开前须 `tools.calendar.enabled=1` 且 Full 授权 | 跟 enabled 捆绑自动开 | 写比读攻击面大；用户主动拨开更易过 TCC 心智 |
| **D3** | 冲突策略 | Ask 卡展示「同时段已有 N 场」；**不**自动改时间；用户批准即写入（可重叠） | 有冲突则拒绝 | MVP 简单；冲突只作知情，不替用户决策 |
| **D4** | WriteOnly | **拒绝 create**，错误码 `calendar_write_only`，提示去系统设置开完全访问 | 允许盲写 | 无冲突预览 = 不可接受的写风险 |
| **D5** | 时区 | 参数用 **本地墙钟** ISO 或 `YYYY-MM-DDTHH:mm` + 本机 TZ；存 EventKit 本地日历 | 强制 UTC | 对齐用户口述「明天下午 3 点」 |
| **D6** | 云端可见性 | 与只读修订一致：用户已开云端且日历开时，**标题/时间可进当次 tool 结果**；**不写 facts** | 标题打码 | 模型需要看见自己建了什么才能成文 |
| **D7** | Ask 文案 | 「将在系统日历创建：{title} · {start}–{end}」+ 可选冲突一行 | 仅工具名 | 写操作必须人话预览 |

拍板方式：实施 PR 按推荐默认；若产品改 D1/D3，同 PR 改本文 §2 并记变更记录。

---

## 3. 里程碑拆解

```text
M0 办事入口可发现 ──► M1 calendar_create Ask ──► M2 真机 L3
        │                      │
        └─ 可并行设计 ──────────┘  （M1 不依赖 M0 UI，但验收故事绑在一起）
```

### M0 — 办事入口 UX

| ID | Task | 类型 | 落点 | 验收 |
|---|---|---|---|---|
| **M0-T1** | Composer「做」hint 改为含办事语义 | 前端 | `sessionPolicy.ts` `runModeChoices`：做 → hint「可改文件/日历等（需批准）」 | 文案可见；无新依赖 |
| **M0-T2** | 本地诚实条：日历/办事意图 → CTA | 前端+可选 Rust | `local_honesty` 返回可区分码；聊天气泡或 Composer 旁路按钮「切换云端并设为做」：选已配置 cloud 条目（若无则打开设置云端段）+ `session_set_run_mode(do)` | 本地点 CTA 后 `provider=cloud` 且 `run_mode=do`；无云端配置则进设置而非假装成功 |
| **M0-T3** | 空态一行引导（可选，建议做） | 前端 | Chat 空态：有云端配置时显示「试试：帮我约明天下午开会」；无则「先添加云端模型再办事」 | 不打断养成空态主视觉；一行即可 |
| **M0-T4** | 工具页：日历写开关 | 前端 | 日历卡增加「允许创建日程」→ `tools.calendar.write`；enabled 关时写开关禁用 | 默认关；开关状态可测 |

**M0 Done when**：T1+T2+T4 合入；T3 建议同 PR，可豁免但须在 PR 说明。

### M1 — `calendar_create`（Ask）

| ID | Task | 类型 | 落点 | 验收 |
|---|---|---|---|---|
| **M1-T1** | 修订文档不变量 | 文档 | 本页；`plan-calendar.md` 文首加指针「写：见 plan-personal-agent-s1」；**不**改写历史正文大段 | 权威指向清晰 |
| **M1-T2** | `CalendarSource::create_event` | Rust | `calendar/types.rs` / `bridge.rs`（Mock + EK）；入参结构化 `NewEvent`；成功返回 `external_id`；失败映射既有错误码风格 | Mock 单测：Full 成功；Denied/WriteOnly 失败 |
| **M1-T3** | 缓存失效 | Rust | create 成功后 `calendar_clear` 或等价 invalidate（今明窗） | 紧接着 `calendar_agenda` 能看到新事件（同测） |
| **M1-T4** | settings：`tools.calendar.write` | Rust | 读开关；默认 `"0"`；`is_write_enabled(conn)` | 关 → kit 无 `calendar_create` |
| **M1-T5** | builtin `calendar_create` | Rust | `tools.rs` descriptor：`ToolAccess::Ask`；args：`title`（必填）、`start`、`end`（必填）、`all_day`（可选 bool）；挂载条件 = 日历开 ∧ 写开 ∧ 云端 | FC schema 与 execute 同权威 |
| **M1-T6** | 执行与审计 | Rust | `execute_with_conn`：校验 Full → 解析时间 →（可选）同窗 `events_between` 算冲突数写入 **Ask 预览/summary** → `create_event` → 审计 `action=create` detail 仅 `ok|denied|…` + 时长；summary 含 untrusted 标签 | 标题不进 `facts`/`events`；审计无 title |
| **M1-T7** | Ask 预览字段 | Rust/前端 | 复用内联 Ask；确保模型/引擎把 title+时间放进审批可见文案（对齐 D7）；冲突 N>0 时多一行 | 真机/单测可见预览串 |
| **M1-T8** | 挂载与 prompt 提示 | Rust | `mount` / `cloud_util` 工具说明增加 `calendar_create`；Ask/Plan 模式 **不挂** 写工具（跟 `preset_for_run_mode`：ask/plan=read_only） | Ask 模式 kit 无 create；Do 模式有 |
| **M1-T9** | 单测集 | Rust | 见 §5 | `pnpm test` 相关绿 |

**M1 Done when**：T2–T9 合入且 §5 表 R1–R8 单测覆盖；真机见 M2。

### M2 — L3 真机（发版宣称前）

| ID | 勾选 | 步骤摘要 |
|---|---|---|
| **L3-A** | □ | 干净会话：本地模型说「约明天下午 3 点会」→ 诚实提示 → CTA → 云端+做 |
| **L3-B** | □ | 日历读开、写开、Full 授权；说「帮我约明天 15:00–16:00 产品评审」→ Ask 卡正确 → 批准 → 日历 App 可见 |
| **L3-C** | □ | 拒批 → 无新事件；可区分错误/状态 |
| **L3-D** | □ | 写开关关 → 模型不可用该工具或明确不可写（不静默空成功） |
| **L3-E** | □ | Forget / 关日历后缓存可清；长期记忆无该会议标题 |

---

## 4. 技术设计

### 4.1 工具契约

```text
name: calendar_create
access: Ask
mount: cloud ∧ tools.calendar.enabled ∧ tools.calendar.write ∧ run_mode=do
      （ask/plan 因 read_only preset 自然排除）

args:
  title: string, 1..=120 chars, trim 非空
  start: string, 本地墙钟 "YYYY-MM-DDTHH:mm" 或 RFC3339（有 offset 则换算本地）
  end:   string, 同上；必须 > start；时长上限 24h（防误填）
  all_day: bool, optional, default false
         all_day=true 时 start/end 按本地日界解释（实现注明）

errors (前缀码，Denied≠empty):
  calendar_disabled / calendar_write_disabled
  calendar_denied / calendar_write_only / calendar_restricted
  calendar_bad_args / calendar_duration_too_long
  calendar_save_failed
```

**冲突预览**（非错误）：create 前对 `[start,end)` 读缓存/EventKit，`conflict_count=N` 写入 tool summary 与 Ask 可见文案；N≥1 仍允许批准写入。

### 4.2 EventKit 要点

- 仅 `CalendarAccess::Full` 继续；`request_access` 路径不变（Full）。
- `EKEvent::new` → 设 title / startDate / endDate / calendar（默认 `defaultCalendarForNewEvents`）→ `saveEvent:span:error:`。
- **主线程**：与现有 `requestFullAccess` 一样，save 若要求主线程则走 `run_on_main_thread`。
- 非 macOS：Mock 可写内存 list；生产非 mac 返回 `calendar_unavailable`（与只读一致）。

### 4.3 办事入口（M0）交互草图

```text
[本地 + 用户「约个会」]
    → honesty：「办事需要云端工具模式」
    → [切换云端并设为做] ──有云端条目──► provider=cloud, run_mode=do
                         └无条目──► 打开 settings 云端段

[云端 + 做 + 写开]
    → FC calendar_create → Ask 卡 → 批准 → EventKit
```

不新增 `run_mode=work`。不修改默认 `run_mode=do` 的会话默认值语义（已是 do）。

### 4.4 文件触达清单（实施时按此改，禁止顺手重构）

| 区域 | 文件（预期） |
|---|---|
| 日历核心 | `calendar/mod.rs`（修订 No writes 注释）、`types.rs`、`bridge.rs`、`runtime.rs`、`tests.rs` |
| 工具 | `tools.rs`（descriptor + execute 分支） |
| 挂载/说明 | `mount/inventory.rs` 或 assemble、`dialogue/cloud_util.rs` |
| 设置命令 | `calendar/commands.rs` 或 settings KV 读写既有路径 |
| 前端 | `sessionPolicy.ts`、诚实条组件、工具日历卡、可选空态 |
| 测 | `tools` / `calendar` 单测；前端 vitest 仅 CTA 状态机如有纯函数 |

行数：触及超限文件时同 PR 遵守 AGENTS §12，禁止为本方案开纯重构 sprint。

---

## 5. 验收矩阵（机检优先）

| ID | Given / When / Then |
|---|---|
| **R1** | write=0 → descriptors / kit **无** `calendar_create` |
| **R2** | write=1, enabled=0 → 无 create（或不挂日历 provider） |
| **R3** | Full + 合法 args → Mock 列表 +1；返回含 external_id 或成功摘要 |
| **R4** | WriteOnly → `calendar_write_only`，列表不变 |
| **R5** | Denied → `calendar_denied`，非空成功 |
| **R6** | end≤start 或 title 空 → `calendar_bad_args` |
| **R7** | 成功后 agenda 同窗可见新事件（缓存失效） |
| **R8** | Ask 未批准 → 不调用 save（gate 单测或 execute 未达） |
| **R9** | `run_mode=ask` 挂载 → 无 create（read_only） |
| **R10** | 审计 detail **不含** title 子串 |

前端（最小）：

| ID | Then |
|---|---|
| **F1** | 「做」hint 含批准/日历或文件语义 |
| **F2** | CTA：无云端配置不假装切换成功 |
| **F3** | 写开关默认关；enabled 关时写开关不可开 |

---

## 6. 风险与缓解

| 风险 | 缓解 |
|---|---|
| 模型乱填时间/时区 | 严格解析；失败 `calendar_bad_args`；Ask 人话预览把关 |
| 用户以为 WriteOnly 也能办 | D4 + 设置文案「创建日程需要完全访问」 |
| 标题进云端引发隐私顾虑 | 与只读 FC 同级：仅当次、不进 facts；设置可关日历 |
| 范围蔓延到改删/邀请 | §0.3；PR 拒绝顺带 |
| 与 plan-calendar「永不出云」旧句冲突 | 以 cloud-fc v1 + 本页 D6 为准；plan-calendar 文首指针 |

---

## 7. 工时粗估（1 人）

| 块 | 人日 |
|---|---|
| M0 | 1–2 |
| M1 | 3–5（含 EK 主线程与单测） |
| M2 真机 | 0.5–1 |
| **合计** | **约 5–8** |

推荐 PR 切片：`PR1 M0` → `PR2 M1 核心+测` → `PR3` 文案/空态与 L3 勾选说明。

---

## 8. 后续衔接（非本方案范围）

| Sprint | 内容 |
|---|---|
| **S2** | 邮件发送 Ask +「办完汇报」气泡范式 → [`plan-personal-agent-s2/v1`](../../plan-personal-agent-s2/v1/index.md) |
| **S3** | proactive：Remind/Digest 进 `action_rank` → [`plan-personal-agent-s3/v1`](../../plan-personal-agent-s3/v1/index.md) |
| **S4** | 换机 L3 + 用户 Job 模板 → [`plan-personal-agent-s4/v1`](../../plan-personal-agent-s4/v1/index.md) |

S1 完成后更新：[`docs/zh/index.md`](../../index.md) 本条状态；能力矩阵 G-06 邻行或日历写注记；R2「停新垂直」下本页算**写闭环补齐**而非新垂直生态。

---

## 9. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-12-16 | **L2 实施**：M0（做 hint / 诚实 CTA / 空态 tip / 写开关）+ M1（`calendar_create` Ask、Full 才写、Ask 预览、挂载裁剪）；M2 真机待 |
| v1 | 2026-12-16 | 初稿：S1 = 办事入口 UX + `calendar_create` Ask；修订 plan-calendar「不做写」仅对本页开放 create |
