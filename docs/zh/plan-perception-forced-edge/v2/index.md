# 感知强制边 + 可选 Multi-Agent 调度（Perception Forced Edge）

| 文档信息 | 内容 |
|---|---|
| 版本 | v2 |
| 日期 | 2026-11-30 |
| 状态 | **历史**（全域 Force/Auto 与接受 act=auto 见 [v3](../v3/index.md)；相对 [v1](../v1/index.md) 曾开放 multi-agent） |
| 上游 | v1；[`plan-perception-tool`](../../plan-perception-tool.md)；[`plan-cloud-forced-recall/v2`](../../plan-cloud-forced-recall/v2/index.md)；[`plan-planning`](../../plan-planning.md)；真机 turn 188/189 |
| 对标 | LangGraph：**条件边 + 无绕过强制节点**；可选 **supervisor → specialist**（只借语义，不引入 LangGraph/CrewAI 依赖） |
| 定位约束 | 本地零 `tools[]`；能力单份权威（检索仍只走 `memory_search` / `perception_search`）；DeepSeek 恒 `auto`；人格权威不分裂；multi-agent **若做则仅云端、可关闭** |
| 一句话 | **P0 先把感知检索画成不可跳过的强制边（修挂载）；P1 可选引入轻量 router/specialist multi-agent，用结构化路由补词表长尾，而不是用 system 散文催工具** |

---

## 0. 相对 v1 的变更

| 项 | v1 | v2 |
|---|---|---|
| multi-agent | 明确否决 | **开放为 P1 可选相位（方案 F）** |
| P0 主路径 | 方案 A 扩 `might_perceive` | **不变：A 仍为阻断修复，与是否上 multi-agent 正交** |
| 调度权威 | 仅 Rust 词表 | P0 仍是 Rust 边；P1 可增加 **结构化路由轮**（类 LangGraph supervisor），结果仍须落到挂载/强制执行，禁止「只建议不执行」 |
| 一句话 | 只修门控 | 门控必修 + 可选 multi-agent 补长尾 |

---

## 1. 问题（同 v1，摘要）

| 层 | 状态 |
|---|---|
| `perception_search` 实现 / `cloud_forced` / `local_legs` | 已有；强制腿依赖 kit 已挂载 |
| **`might_perceive` 入口边** | **断点**（「昨日事件」/ 字面工具名未命中） |

强制召回解决「挂上了不点」；本缺陷是「边没连上节点」。Multi-agent **不能替代** P0 修边：若 router 选出 `perception` 但 kit 未挂载，仍无工具可调。

---

## 2. 对标映射（含 multi-agent）

```text
LangGraph / Crew 概念              bonsai 映射
──────────────────────────────────────────────────────────────
条件边 → 检索节点                  might_perceive E0–E3 → 挂载 Provider
无绕过边 = 必执行                  挂载 ⇒ cloud_forced / local_legs
supervisor / manager Agent         P1：云端 router 轮（结构化输出，非散文）
specialist workers                 P1：逻辑 specialist（共享同一人格外壳可选）
                                   实际干活仍 execute_audited 单能力
Crew 多角色长期人设分裂            否：人格权威仍一份；worker 不另立人设库
LangGraph crate / CrewAI 依赖      否：自研最小路由，对齐现有 submit_plan 协议轮
```

| 流行做法 | bonsai 态度 |
|---|---|
| Crew hierarchical：经理用自然语言委派 | **弱采纳**：易空转；若做 router 必须 **结构化 + 引擎执行** |
| LangGraph supervisor 图 | **语义采纳**：router 节点 → specialist 节点；实现落在现有 `cloud_*` 同层，不引框架 |
| AutoGen 群聊选 speaker | **否**：对话噪声大，难审计 |

---

## 3. 方案取舍

| # | 方案 | 做法 | 优点 | 缺点 | 裁决 |
|---|---|---|---|---|---|
| **A** | **强制边扩入口** | E2 字面工具名 + E3 日期∧环境名词；吃现有 forced | 小改动；立刻修真机 | 词表仍有长尾 | **P0 采纳（阻断）** |
| B | 感知工具常开 | 每轮挂载 | 不漏挂 | 噪声 / 误强制 | 否 |
| C | system 散文催调度 | 「你是调度中心…」 | 像 Crew 默认 | 目录缺失无效；有目录仍可能 `[]` | 否（主路径） |
| D | 引入 LangGraph/Crew 依赖 | 外置编排 runtime | 生态现成 | 违反 §6；信任边界/本地零工具难嵌 | 否 |
| E | 仅补死字符串 | 「昨日事件」 | 最快 | 变体漏；无工具名旁路 | A 的子集 |
| **F** | **轻量 multi-agent（router + specialists）** | 云端可选路由轮：结构化选出领域 → 引擎挂载/强制对应腿 → 再进现有 FC 或 specialist 收束轮 | 补词表长尾；对齐 LangGraph supervisor；可关 | 多一轮 LLM；要协议/审计/行数预算；本地仍不能 FC | **P1 可选采纳** |

**关系**：A 与 F **叠加**。无 A 则 F 选出感知仍可能调不到；无 F 则 A 已修当前真机，长尾靠词表迭代。

---

## 4. P0 设计：强制边扩入口（方案 A，同 v1 精炼）

### 4.1 入口边（OR）

| 边 | 条件 | 作用 |
|---|---|---|
| E0 | `PERCEIVE_MARKERS` | 既有 |
| E1 | `parse_window` ∧ `PERCEIVE_VERBS` | 既有 |
| E2 | 含 `perception_search`（normalise 后） | 显式点名旁路 |
| E3 | `parse_window` ∧ `PERCEIVE_EVENT_NOUNS` | 「列出昨日事件」 |

`PERCEIVE_EVENT_NOUNS` 初值：`事件, 感知, 轨迹, 环境, 活动记录, 使用记录, 应用记录`。

- 裸「事件」无日期 → 不挂。
- 「昨天我做了啥」→ 默认仍不挂感知（Q4）；另案再议。

### 4.2 挂载 ⇒ 执行

```text
might_perceive
  → kit 挂 PerceptionSearchProvider
  → 云端 inject_recall_legs / 本地 local_perception_answer
```

落点：`perception_search/mod.rs` + tests；forced / kit **默认零改**。

---

## 5. P1 设计：轻量 Multi-Agent（方案 F）

### 5.1 目标与非目标

| 目标 | 非目标 |
|---|---|
| 云端对模糊意图（「昨日事件」「翻翻我电脑上发生了什么」）用 **结构化路由** 选领域 | 多人格 / 多记忆体并行养成 |
| Router 结果 **驱动挂载与强制执行**（硬边），不是只写进 prompt | 引入 CrewAI/LangGraph 依赖 |
| Specialist 共享能力权威（同一 `execute_audited`） | 本地 Ollama 挂 `tools[]` |
| 可设置关闭，回退到纯 A + 现 FC | 每个 MCP 工具一个 Agent 进程 |

### 5.2 角色划分（逻辑 Agent，非 OS 进程）

| 逻辑角色 | 职责 | 实现形态 |
|---|---|---|
| **Router** | 输入用户话（+ 可选短上下文）→ 输出结构化 `domains[]` | 云端 **一轮** 结构化输出（优先 Ollama/云端 `response_format` / 类 `submit_plan` 的单工具协议）；**禁止**靠自由散文 |
| **Recall worker** | 对话记忆检索 | 引擎：`memory_search`（挂载+强制） |
| **Perceive worker** | 环境感知检索 | 引擎：`perception_search`（挂载+强制） |
| **Act worker** | 日历/文件/邮件/MCP | 现有 `cloud_tool_loop` auto FC（工具目录按开关） |
| **Voice（人格）** | 最终措辞 | 现有人格 system；**不**为每个 worker 复制人设 |

对齐 LangGraph supervisor：Router = 监督节点；Workers = 专科节点；Voice = 汇合生成节点。

### 5.3 推荐控制流（云端）

```text
用户输入
  →（P0）词表边 E0–E3 预挂载      【确定性，零 LLM】
  → 若开启 multi-agent router 且（词表未覆盖感知/召回 或 产品选 always）
       → Router 结构化轮
            domains ⊆ { recall, perceive, act, none }
       → 引擎：按 domains **补挂载** + 对 recall/perceive **强制执行**
            （与 cloud_forced 合并，禁止第二套执行器）
  → 可选 plan_intent / submit_plan   【既有，强制检索之后】
  → cloud_tool_loop（act + 残余）
  → 人格收束（若需单独 voice 轮：仅当 worker 已写入 msgs）
```

| 不变式 | 说明 |
|---|---|
| Router **不能**直接调工具 | 只产出域名；执行只在 Rust |
| Router 选 `perceive` 但能力未实现 | 不可能：只能选已知 domain → 映射到已有 builtin |
| 词表已挂载 | Router 可跳过（省一轮）或校验加固；默认 **词表命中则跳过 Router**（Q8） |
| 本地模式 | **不跑 Router**；仅 E0–E3 + local_legs（本地零工具硬约束） |

### 5.4 Router 协议草图（实施时定稿）

二选一（实施前锁定一种，禁止两套并行）：

| 选项 | 形状 | 备注 |
|---|---|---|
| **F1** 单协议工具 `route_domains` | 类 `submit_plan`：本轮 tools 仅此工具，特判不进 provider catalog | 与规划轮同构，复用「收窄决策空间」经验 |
| **F2** `response_format` JSON schema | `{ "domains": ["perceive", ...], "reason": "…" }` | 无 tool_call 往返；须云端模型支持 |

`reason` 仅审计/trace，不注入用户可见主答复（避免解释腔）。

### 5.5 与现有规划轮关系

| 顺序 | 理由 |
|---|---|
| 词表边 →（可选）Router → **强制 recall/perceive** → `plan_intent` → FC | 与 forced-recall v2「先检索再计划」一致；计划步可引用已注入事实 |
| Router ≠ 规划轮 | Router 选 **领域**；`submit_plan` 选 **多步意图**；勿合并成一个巨工具 |

### 5.6 代码落点（P1，确认后再做）

| 落点 | 变更 |
|---|---|
| 新 `dialogue/cloud_router.rs`（或 `agent_router.rs`） | Router 轮 + domain→挂载/强制映射；文件 ≤700 |
| `cloud_loop.rs` | 入口接 Router（feature/设置门控） |
| `settings` / 能力开关 | `cloud_multi_agent_router: bool`（默认 **关**，Q7） |
| `cloud_forced.rs` | 抽「按名强制腿」供 Router 补跑；避免复制 execute |
| 审计 / trace | `cloud:router:{domains}`；任务卡可记 router 步 |
| 人格 / skill | 不复制；skill 仍 prompt-only |

### 5.7 明确不做（multi-agent 范围）

| 不做 | 原因 |
|---|---|
| 每工具一个长期 Agent 人设 | 人格分裂；违反「换模型不换人设权威」 |
| Router 散文委派（Crew 默认） | 不可机检；易空转 |
| 本地 multi-agent FC | `AGENTS.md` 本地零 `tools[]` |
| worker 平行实现检索 SQL | 能力单权威 |
| 为 multi-agent 引入 Python 编排服务 | 桌面 local-first / 信任边界 |

---

## 6. 验收

### 6.1 P0（MUST）

| 用例 | 期望 |
|---|---|
| `调用 perception_search 工具获取昨日事件` | `might_perceive` true（E2）→ forced-perception |
| `列出昨日事件` | true（E3）→ forced-perception |
| `我昨天在用什么应用` | 回归 true |
| `这件事怎么办` / `昨天我做了啥` | 感知门 false（除非 Q4 改判） |

### 6.2 P1（若采纳 F）

| 用例 | 期望 |
|---|---|
| 开关关 | 行为 = 仅 P0 + 现网 |
| 开关开 + 模糊「翻翻昨天电脑上发生了什么」 | Router⊇`perceive` → 挂载+强制；trace 有 router |
| Router 超时/解析失败 | **不阻断**；回退词表边 + 现 FC（对齐 forced 失败策略） |
| 本地模式 | 永不打 Router HTTP |

---

## 7. 里程碑

| 里程碑 | 内容 | 验收 |
|---|---|---|
| **M1** | P0：E2+E3 + 单测 | 门控用例全绿 |
| **M2** | P0：真机/集成冒烟 turn 189 | 无「没有这个工具」；有 forced-perception |
| **M3** | 文档：P0 标已实施；本页保留 P1 待做 | 索引指向 v2 |
| **M4**（可选） | P1：Router 协议 + 设置开关 + `cloud_router` + 单测 | 开关开关行为测全绿 |
| **M5**（可选） | P1：真机模糊问句 + 审计 | router trace + 感知结果入答 |

预估：M1+M2 ≤ 0.5 人日；M4+M5 ≈ 1.5–2.5 人日（含设置/拆文件/协议选定）。

---

## 8. 风险

| 风险 | 应对 |
|---|---|
| E3「事件」与日历口语冲突 | 日期合取；双挂时 forced note 允许续调日历 |
| Multi-agent 变成第二套 Intent 状态机 | Router 只产出 domain 枚举；无 Waiting-For-Parameters 生命周期 |
| Router 多一轮延迟/费用 | 默认关；词表命中跳过；失败快回退 |
| 行数超限 | 新文件承载；禁往 `cloud_loop` 堆逻辑（§12） |
| 产品期望「做了啥」含感知 | Q4 另案；勿暗塞进 E3 |

---

## 9. 待确认裁决（默认建议）

| # | 问题 | 建议默认 |
|---|---|---|
| Q1 | P0 采纳方案 A（E2+E3）？ | **是**（阻断，先做） |
| Q2 | E2 字面工具名无条件旁路？ | **是** |
| Q3 | E3 日期∧环境名词？ | **是** |
| Q4 | 「昨天我做了啥」挂感知？ | **否**（另案） |
| Q5 | system 散文调度主路径？ | **否** |
| **Q6** | **P1 采纳轻量 multi-agent（方案 F）？** | **是（可选相位；默认开关关）** |
| **Q7** | Router 默认开还是关？ | **关**（开给想试调度的用户） |
| **Q8** | 词表已命中感知/召回时是否仍跑 Router？ | **跳过**（省延迟） |
| **Q9** | Router 协议 F1（`route_domains` 工具）还是 F2（JSON schema）？ | **F1**（对齐 `submit_plan` 特判经验） |

确认 Q1–Q5 即可开工 M1；Q6–Q9 可随后定，不影响 P0 合入。
