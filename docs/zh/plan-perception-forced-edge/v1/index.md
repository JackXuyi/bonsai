# 感知强制边（Perception Forced Edge）

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-11-30 |
| 状态 | **历史**（裁决与开放 multi-agent 见 [v2](../v2/index.md)） |
| 上游 | [`plan-perception-tool`](../../plan-perception-tool.md)；[`plan-cloud-forced-recall/v2`](../../plan-cloud-forced-recall/v2/index.md)；真机 turn 188/189（2026-11-29） |
| 对标 | LangGraph：**条件边进节点 + 无绕过边 = 强制执行**（只借语义，不引入框架） |
| 定位约束 | 本地零 `tools[]`；能力单份权威（仍只走 `perception_search`）；DeepSeek 恒 `auto`；**不**新建第二套 Intent/ReAct；**不**靠 system 当调度中心 |
| 一句话 | **把「进入感知检索节点」的路由写成不可跳过的强制边：门控命中 ⇒ 挂载 ⇒（云端/本地既有）强制执行；补齐真机漏边，而不是催模型点工具** |

---

## 0. 问题

### 0.1 真机样本

| 用户话 | 观察 |
|---|---|
| 「列出昨日事件」 | kit 无 `perception_search`；云端轮 `[]`；误走日历口径 |
| 「调用 perception_search 工具获取昨日事件」 | 同上；模型答「我没有这个工具」；UI skill 回退假象 |
| 全库 `tool_calls` / log | **从未**出现 `perception_search` / `cloud:forced-perception_search` |
| 感知落库 | 正常（数千条 app/clipboard/download） |

### 0.2 根因分层

| 层 | 状态 | 说明 |
|---|---|---|
| 执行实现 `perception_search` | 已有 | SQL 聚合 / 隐私裁剪正常 |
| 云端强制执行 `cloud_forced` | 已有 | **仅当 kit 已挂载该名** |
| 本地强制腿 `local_legs` | 已有 | 同上 |
| **挂载门控 `might_perceive`** | **断点** | 词表未覆盖「事件 / 字面工具名」→ 强制边的入口边不存在 |

`plan-cloud-forced-recall` 解决的是「挂上了但模型不点」；本缺陷是更上游的 **「边没连上节点」**。

### 0.3 与 LangGraph 的映射（借语义，不借依赖）

```text
LangGraph                         bonsai（本方案）
─────────────────────────────────────────────────────────────
条件边 route(state) → node        might_perceive / 扩展边 → 挂载 Provider
节点内 tool 调用                  execute_audited(perception_search)
无绕过边 = 必经                    挂载成功 ⇒ 既有 forced leg 必跑
system prompt 催工具              否决为调度权威（同 forced-recall 否决 C）
另起多 Agent Crew                 否决（无 multi-agent 产品目标）
```

| LangGraph 做法 | bonsai 对应 | 本方案动作 |
|---|---|---|
| 显式画出「检索节点」 | `PerceptionSearchProvider` + forced leg | **保留** |
| 条件边决定能否进入该节点 | `might_perceive` | **加边 / 修边**（主改动） |
| 校验失败走 retry 边 | 强制失败不阻断 FC（已有 Q3） | 不变 |
| checkpoint / 多 Agent | 无 | **不做** |

---

## 1. 现状锚点（改动必须落在此上）

```text
用户输入
  → build_agent_kit
       ├─ might_recall?  → MemorySearchProvider      【不变】
       └─ might_perceive? → PerceptionSearchProvider 【本方案加宽入口】
  → 云端 cloud_tool_loop
       └─ inject_recall_legs（catalog 有则强制执行）【不变；吃挂载结果】
  → 本地 local_perception_answer                    【不变；吃挂载结果】
```

| 组件 | 本方案关系 |
|---|---|
| `might_perceive` | **唯一挂载权威**；扩展边条件写在这里（或同文件私有 helper） |
| `cloud_forced` / `local_legs` | 不改协议；挂上即强制 |
| system / skill | **不**增加「请调用 perception_search」调度文案作主路径 |
| `memory_search` | 与感知门独立；「昨日事件」可双挂（先 recall 后 perceive，既有序） |

---

## 2. 方案取舍

| # | 方案 | 做法 | 优点 | 缺点 | 裁决 |
|---|---|---|---|---|---|
| **A** | **强制边扩入口**（推荐） | 扩展 `might_perceive`：字面工具名旁路 + 日期∧环境名词边；命中即挂载，吃现有 forced leg | 对齐 LangGraph「进节点不可跳」；改动面小；不碰 FC/协议 | 词表仍需迭代 | **采纳** |
| B | 感知工具常开（无门控） | 每轮挂 `perception_search` | 永不再漏挂 | tools[] 噪声；闲聊误强制成本；违背现门控哲学 | 否 |
| C | system / skill 催调度 | prompt「有感知工具请调用」 | 像 Crew | 目录没有仍调不了；有目录仍可能 `[]`（已否决类） | 否 |
| D | 引入 LangGraph / 状态图 crate | 真图画边 | 表达力强 | 与现 ReAct+规则分流重复；违反变更最小化 | 否 |
| E | 仅补几条 MARKERS 字符串 | 加「昨日事件」等 | 最快 | 易漏变体（「列出昨天的事件」）；缺工具名旁路 | 可作 A 的子集，不作完整方案 |

---

## 3. 推荐设计（方案 A）

### 3.1 三条强制入口边（OR）

在 `might_perceive` 内保持单一函数出口，内部拆边便于单测与 trace：

| 边 ID | 条件（对 `normalise(text)`） | 动机 |
|---|---|---|
| **E0** 既有标记边 | `PERCEIVE_MARKERS` 任一子串 | 现状保留 |
| **E1** 既有日期∧动词边 | `parse_window` 有值 **且** `PERCEIVE_VERBS` 命中 | 现状保留 |
| **E2** 字面工具名旁路 | 含 `perception_search` / `perceptionsearch`（normalise 去空格后） | 用户显式点名 = LangGraph 直接指向节点；**不依赖中文词表** |
| **E3** 日期∧环境事件边 | `parse_window` 有值 **且** `PERCEIVE_EVENT_NOUNS` 命中 | 覆盖「列出昨日事件 / 获取昨天的事件」 |

建议 `PERCEIVE_EVENT_NOUNS`（初值，真机驱动可增）：

```text
事件, 感知, 轨迹, 环境, 活动记录, 使用记录, 应用记录
```

注意：

- **裸「事件」无日期**不挂载（避免「这件事怎么办」误挂）。
- **E3 与 E1 可同时真**：有「昨天在用」仍走 E1。
- 「昨天我做了啥」：无 E3 名词、无感知动词 → **仍不**挂感知（继续只走 `might_recall`）。若产品要把「做了啥」默认含环境轨迹，另开产品裁决，**不**塞进本 PR 默认可选项。

### 3.2 挂载 ⇒ 执行（沿用强制边语义）

```text
might_perceive == true
  ⇒ build_agent_kit 挂 PerceptionSearchProvider
  ⇒ 云端：inject_recall_legs 见名即 execute + 注入 msgs
  ⇒ 本地：local_perception_answer 见名即 execute + 人格轮
```

**不**在 `cloud_forced` 再复判词表（权威仍在挂载层，与 v2 一致）。

### 3.3 可选观测（SHOULD，可同 PR 或紧随）

强制腿已有 `cloud:forced-perception_search`。挂载侧可加 debug trace（若 kit 有早期 trace 钩子）：

- `gate:perceive:E2` / `gate:perceive:E3`  

便于区分「词表命中哪条边」。无钩子则单测断言 `might_perceive` 即可，不强制改 runtime。

### 3.4 明确不做

| 不做 | 原因 |
|---|---|
| system 写「你是调度中心，请调用…」 | 目录缺失时无效；目录存在时 forced leg 已够 |
| 感知工具无条件常开 | 噪声与误强制 |
| 引入图执行引擎 / multi-agent | AGENTS §6；与现架构重复 |
| 改 `tool_choice: required` | DeepSeek 约束 |
| 在 command / 前端平行查 perception | 能力单权威 |

---

## 4. 接口与代码落点

| 落点 | 变更 |
|---|---|
| `src-tauri/src/perception_search/mod.rs` | `PERCEIVE_EVENT_NOUNS`；`might_perceive` 并入 E2/E3；脚手架表按需剥「事件」等（避免关键词腿被脏词占满） |
| `src-tauri/src/perception_search/tests.rs` | 正例：真机两句 + 变体；负例：裸「事件」、闲聊、「昨天我做了啥」仍 false（除非产品改判） |
| `dialogue/tests/local_builtin.rs` / `cloud_loop.rs` | 若有门控集成测：显式工具名 → catalog 含名 + forced trace |
| `docs/zh/plan-perception-tool.md` | 文首链到本方案；§4 / §8 漏词风险回指 v1 |
| `build_agent_kit` / `cloud_forced` / `local_legs` | **默认零改** |

行数：`perception_search/mod.rs` 改后仍须 ≤700（AGENTS §12）。

---

## 5. 验收

### 5.1 单测（MUST）

| 用例 | 期望 |
|---|---|
| `调用 perception_search 工具获取昨日事件` | `might_perceive` true（E2） |
| `列出昨日事件` | true（E3） |
| `昨天的感知事件` / `列出昨天的事件` | true（E3） |
| `我昨天在用什么应用` | true（E0/E1，回归） |
| `这件事怎么办` / `事件驱动架构` | false |
| `昨天我做了啥` | false（感知门；recall 另测） |
| `天气怎么样` | false |

### 5.2 集成 / 真机（SHOULD）

| 路径 | 期望 |
|---|---|
| 云端重复 turn 189 问句 | trace 含 `cloud:forced-perception_search`；答复基于聚合感知，而非「没有这个工具」 |
| 本地同问句 | `local:forced-perception-search` + 人格轮 |
| 「昨天我做了啥」 | 仍可只强制 `memory_search`（行为不变） |

---

## 6. 里程碑

| 里程碑 | 内容 | 验收 |
|---|---|---|
| **M1** | E2+E3 门控 + 单测 + 脚手架剥离 | `cargo test` 感知门控相关全绿 |
| **M2** | 既有 forced 路径冒烟（本地/云端各 1 测或真机） | turn 189 类问句出现 forced-perception；无「没有这个工具」 |
| **M3** | 文档回填：本页状态→已实施；`plan-perception-tool` 链回 | 索引可点 |

预估 M1+M2 ≤ 0.5 人日（门控级改动）。

---

## 7. 风险

| 风险 | 应对 |
|---|---|
| E3「事件」过宽（「昨天开会的事件」） | 必须与 `parse_window` 合取；过宽再收窄名词表，不改架构 |
| 与日历「日程/事件」口语冲突 | 日历已是 FC 可选；双挂时模型+强制感知结果并存，forced note 已允许续调日历 |
| 字面英文工具名被闲聊提到 | 成本=一次挂载+一次强制检索；可接受；若嫌吵可改为仅当含「调用/用一下」等祈使再旁路（P1） |
| 只修词表不修产品语义「做了啥」 | 文档写明；避免本 PR 偷改 recall 边界 |

---

## 8. 待确认裁决（默认建议）

| # | 问题 | 建议默认 |
|---|---|---|
| Q1 | 主方案 A（强制边扩入口）？ | **是** |
| Q2 | E2 字面 `perception_search` 无条件旁路？ | **是**（用户点名即进节点） |
| Q3 | E3 日期∧环境名词？ | **是**；初值含「事件/感知/…」 |
| Q4 | 「昨天我做了啥」是否改挂感知？ | **否**（本版不改；另案） |
| Q5 | 是否加 system 调度句？ | **否** |

确认后按 M1 直接改 `might_perceive`。
