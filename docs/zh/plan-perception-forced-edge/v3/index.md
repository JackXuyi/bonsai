# 能力域强制边（Capability Domain Forced Edges）

| 文档信息 | 内容 |
|---|---|
| 版本 | v3 |
| 日期 | 2026-11-30 |
| 状态 | **P0 + P1 Router 已实施**（2026-11-30：E2/E3/R2；Router 默认关、`route_domains` F1）；相对 [v2](../v2/index.md) |
| 上游 | v2；强制召回行为权威 [`plan-cloud-forced-recall/v3`](../../plan-cloud-forced-recall/v3/index.md)（[v2](../../plan-cloud-forced-recall/v2/index.md) 历史）；[`plan-perception-tool`](../../plan-perception-tool.md)；[`plan-planning`](../../plan-planning.md)；真机 turn 188/189 |
| 对标 | LangGraph：按域分节点；**检索域无绕过强制边**；**行动域保留 auto 环** |
| 定位约束 | 本地零 `tools[]`；能力单份权威；DeepSeek 恒 `auto`；人格一份；不引入 LangGraph/Crew 依赖；multi-agent router 仅云端、可关 |
| 一句话 | **把能力划成域：检索域（recall / perceive）一律「挂载边 + 引擎强制」；行动域（act）只挂载、接受模型 auto 调度——从根上消灭「该查却不调」类故障，不假装保证每一次写文件/点日历** |

---

## 0. 相对 v2 的变更

| 项 | v2 | v3 |
|---|---|---|
| 范围 | 感知门控 + 可选 multi-agent | **全能力域模型**：每域定义挂载边 + 强制策略 |
| act | 仅作 router 的一个 domain | **正式裁决：act 永不引擎强制单工具**；只挂载 + `tool_choice: auto` |
| recall | 假定 forced-recall 已够 | **纳入同一框架**：补齐与感知对称的挂载边缺口（含字面工具名） |
| 目标句 | 修 perception 漏挂 | **解决「检索类不调用」**；act 漏调为可接受残差 |

---

## 1. 问题重述

| 故障类 | 根因 | 本方案 |
|---|---|---|
| 检索工具不在 kit | 挂载边漏词 / 无字面旁路 | **修挂载边** |
| 检索在 kit 但模型 `[]` | DeepSeek 仅 `auto` | **引擎强制**（已有 forced-recall；感知同构） |
| 行动工具模型不点 | auto 固有残差 | **接受**；不强制 `fs_write` / `calendar_*` 等 |
| 靠 system 催调度 | 目录缺失或空调同失败类 | **否决为主路径** |

真机 turn 189 属第一类（感知未挂载），不是 act 问题。

---

## 2. 能力域模型（核心）

### 2.1 域表

| 域 ID | 能力权威（工具名） | 挂载边（谁决定进 kit） | 强制策略 | 本地 | 云端 |
|---|---|---|---|---|---|
| **recall** | `memory_search` | `might_recall` + **字面名旁路**（本版对称补齐） | **Force**：`cloud_forced` / `local_legs` | 强制腿 | 强制注入后 FC |
| **perceive** | `perception_search` | `might_perceive` E0–E3（见 §4） | **Force**（同上） | 强制腿 | 同上 |
| **act** | 日历 / 邮件 / fs / web / MCP 等 | 开关、roots、cloud 位（**现有**） | **Auto**：只进 `tools[]`，模型点名才执行 | 日历邮件不代答；fs/web 随开关（本地仍零 FC 则仅强制检索域） | `cloud_tool_loop` auto |
| **voice** | （无独立工具） | — | 人格生成 | 有 | 有 |
| **plan** | 协议 `submit_plan` | `plan_intent` | 特判协议轮（非能力域 Force） | 无 | 可选，在强制检索之后 |

**Skill**：仍 prompt-only，不进域 Force，不进 `tools[]`。

### 2.2 强制策略定义

```text
Force 域：
  mount_edge(user_text) == true
    ⇒ 挂载对应 Provider
    ⇒ 引擎 execute_audited（云端注入 msgs / 本地人格轮）
    ⇒ 不可被模型跳过

Auto 域（act）：
  开关/授权满足 ⇒ 挂载 Provider
  ⇒ 仅出现在 tools[]
  ⇒ 模型 auto 决定是否调用；空 [] 合法
```

对齐 LangGraph：Force = 无绕过边进入的检索节点；Act = 可选工具环节点。

### 2.3 控制流（云端）

```text
用户输入
  → 按域评估挂载边
       recall / perceive：词表 ∪ 字面工具名 ∪（可选）Router 补边
       act：设置/授权（不变）
  → 对所有已挂载的 Force 域工具：引擎强制执行并注入
  →（可选）plan_intent / submit_plan
  → cloud_tool_loop：act ∪（Force 工具可留在目录，靠 cache 去重）
       tool_choice = auto
  → 人格收束
```

本地：仅 Force 域走 `local_legs`；**无** act FC；**无** Router。

---

## 3. 方案取舍（更新）

| # | 方案 | 裁决 |
|---|---|---|
| **A** | perceive 扩挂载边 E2/E3 | **P0 采纳** |
| **G** | **全域 Force/Auto 策略表**（§2） | **采纳为架构裁决** |
| **H** | 对 act 也引擎强制「猜一个工具执行」 | **否**（写操作/多工具歧义；与 ask 门冲突） |
| **F** | 轻量 multi-agent Router 补 Force 域长尾 | **P1 可选**；Router 对 Force 域必须触发挂载+强制；对 act 只保证目录已挂，**不**代调具体工具 |
| B/C/D | 常开感知 / system 调度 / 外置框架 | 否（同 v2） |

---

## 4. P0：堵住 Force 域挂载边（阻断）

### 4.1 perceive（真机断点）

| 边 | 条件 |
|---|---|
| E0/E1 | 既有 MARKERS / 日期∧动词 |
| E2 | 字面 `perception_search` |
| E3 | `parse_window` ∧ `PERCEIVE_EVENT_NOUNS`（事件/感知/轨迹…） |

### 4.2 recall（对称补齐，小改）

| 边 | 条件 |
|---|---|
| 既有 | `might_recall` |
| **R2** | 字面 `memory_search`（normalise 后）→ 挂载 |

避免「调用 memory_search…」却未挂载的同构洞。不改变「昨天我做了啥」等既有召回语义。

### 4.3 act

无 P0 代码变更。文档与产品口径：**允许**模型不调日历/文件；用户可改口更明确或开规划轮。

### 4.4 落点

| 文件 | 变更 |
|---|---|
| `perception_search/mod.rs` + tests | E2/E3 |
| `memory_search/gate.rs` + tests | R2 字面旁路 |
| `cloud_forced` / `local_legs` | 默认零改（已 Force 已挂载名） |
| act providers | 零改 |

---

## 5. P1：Router（可选 multi-agent）与域策略对齐

### 5.1 Router 输出

```json
{ "domains": ["recall", "perceive", "act"] }
```

| Router 选出 | 引擎动作 |
|---|---|
| `recall` / `perceive` | **补挂载 + Force 执行**（与 `inject_recall_legs` 合并） |
| `act` | 确保 act providers 已按开关挂载；**不** execute 任一 act 工具 |
| `none` / 解析失败 | 回退纯词表边；不阻断 |

### 5.2 默认策略（建议）

| 项 | 默认 |
|---|---|
| Router 开关 | **关** |
| Force 域词表已命中 | **跳过** Router |
| 协议 | F1：`route_domains` 类 `submit_plan` 特判 |
| 人格 | 不按 worker 分裂 |

细节同 v2 §5；以本页域表为准。

---

## 6. 「能否解决不调用 tool」——验收口径

| 承诺 | 不承诺 |
|---|---|
| Force 域（recall/perceive）在挂载边命中后 **必执行** | act 工具每次都被调用 |
| P0 后 turn 189 类问句出现 `forced-perception_search`，不再「没有这个工具」 | `tool_choice: required` |
| Router（若开）选中 Force 域 ⇒ 同样强制 | 靠 prompt 保证 act |

残差唯一合法来源：**act + auto**。

---

## 7. 验收

### 7.1 P0 MUST

| 用例 | 期望 |
|---|---|
| `调用 perception_search…昨日事件` | perceive 挂载 + forced |
| `列出昨日事件` | 同上（E3） |
| `调用 memory_search 查上周` | recall 挂载（R2）+ forced |
| `我昨天在用什么应用` | perceive 回归 |
| `列出今天日程` 且模型不点日历 | **可接受**（act）；不得因此判 P0 失败 |
| `昨天我做了啥` | 默认仅 recall Force（Q4 不改感知） |

### 7.2 P1 SHOULD（若采纳 F）

| 用例 | 期望 |
|---|---|
| Router⊇`perceive` | forced-perception；非仅 prompt |
| Router⊇`act` only | 无强制 fs/calendar；进入 auto FC |
| 开关关 | = 仅 P0 |

---

## 8. 里程碑

| 里程碑 | 内容 | 预估 |
|---|---|---|
| **M1** | perceive E2/E3 + 单测 | **已做**（`might_perceive` + `gate_hits_literal_tool_name_and_date_event_nouns`） |
| **M2** | recall R2 + 门控冒烟 | **已做**（`might_recall` 字面旁路；集成 forced 路径沿用既有测） |
| **M3** | 文档回填；真机 turn 189（`pnpm app`） | 文档已回填；**真机 SHOULD 待验** |
| **M4** | P1：`cloud_router` + `route_domains` + settings 开关（默认关）+ 单测 | **已做**（2026-11-30） |
| **M5** | P1：真机模糊问句 + 审计 | **真机 SHOULD 待验** |

---

## 9. 风险

| 风险 | 应对 |
|---|---|
| 用户期望「所有工具必调」 | 产品文案区分「记忆/感知必查」vs「行动需模型点名」 |
| E3「事件」撞日历 | 日期合取；Force 感知 + act 日历并存，auto 续调 |
| Force 域假阳多检索 | 本地 SQL 成本可接受；与 forced-recall 相同 |
| 把 act 误做成 Force | Q10 钉死否决；评审拦 |

---

## 10. 待确认裁决（默认建议）

| # | 问题 | 建议默认 |
|---|---|---|
| Q1 | P0：perceive E2/E3？ | **是** |
| Q2 | E2 字面 perception_search？ | **是** |
| Q3 | E3 日期∧环境名词？ | **是** |
| Q4 | 「昨天我做了啥」挂感知？ | **否** |
| Q5 | system 散文调度主路径？ | **否** |
| Q6 | P1 Router multi-agent？ | **已采纳；默认关**（M4） |
| Q7 | Router 默认关？ | **是** |
| Q8 | Force 词表命中跳过 Router？ | **是** |
| Q9 | Router 协议 F1？ | **是** |
| **Q10** | **act 永不引擎强制具体工具，只 auto？** | **是（本版钉死）** |
| **Q11** | **recall 补 R2 字面 `memory_search`？** | **是** |
| **Q12** | 采纳 §2 全域 Force/Auto 表为长期架构？ | **是** |

确认 Q1–Q5、Q10–Q12 即可开工 M1；Q6–Q9 不阻塞 P0。
