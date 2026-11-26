# 云端强制召回（Cloud Forced Recall）

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-11-26 |
| 状态 | **历史**（裁决与落地规格见 [v2](../v2/index.md)） |
| 上游 | `plan-task-card.md` §2/§5/§10；`plan-perception-tool.md` §5；真机 trace：召回问句云端轮 `tool_calls: []` |
| 定位约束 | 本地零工具调用不变；能力单份权威（仍走 `memory_search` / `perception_search`）；DeepSeek 恒 `tool_choice: auto`（不启用 `required`） |
| 一句话 | **云端在 FC 循环前由引擎代调召回腿，结果按协议注入消息，再继续 auto 循环——与其它 agent「检索先跑、模型后答」对齐** |

---

## 0. 问题

真机样本：「我是否说过奇怪的话，如 哈哈哈，1111 等」

| 观察 | 含义 |
|---|---|
| 用户话含「说过」 | `might_recall` 命中，kit 已挂 `memory_search` |
| 云端工具轮 #1 输出 `[]` | 模型在 `tool_choice: auto` 下选择直答 |
| 组合栏显示无关 skill | 无工具执行时 UI 回退 `skill:首包名`，非因果 |
| 答复称「只有三份摘要」 | 无 `memory_search` 时仅有 12 轮 + digest + implicit facts |

根因：**云端召回把「该不该查」交给模型；本地 / 总结线则由引擎强制查。**  
`plan-task-card` 曾假设「云端原生 FC 更强」可替代代码腿——对 DeepSeek `auto` 不成立。

---

## 1. 对标（其它 agent + 本仓库已准路径）

| 来源 | 做法 | 可靠性 |
|---|---|---|
| Cursor / 桌面 coding agent | 读文件、检索常先由宿主执行，再把结果塞进后续轮 | 高 |
| ChatGPT 类记忆 | 相关记忆独立检索后注入上下文，不赌模型点 tool | 高 |
| OpenAI `tool_choice: required` | 协议强制 | 高；**DeepSeek 思考模式 400，本项目恒 auto**（见 `plan-task-card` §1） |
| bonsai **本地** | `local_recall_answer` / `local_perception_answer` 代码强制 | 高 |
| bonsai **总结线** | `summary_turn` 引擎代调 `memory_search` | 高 |
| bonsai **规划轮** | 目录收成 `submit_plan` + 系统指令 | 中高（仍依赖模型，但决策空间=1） |
| bonsai **云端普通轮（现状）** | 挂 `tools[]` + `auto`，空调用即终答 | **低（本缺陷）** |

结论：修复应对齐「引擎先执行关键检索」，而不是加长 tool description 或加 skill 提示。

---

## 2. 方案对比

| # | 方案 | 做法 | 优点 | 缺点 | 裁决 |
|---|---|---|---|---|---|
| A | **引擎强制注入后继续 FC**（推荐） | 循环前对 kit 内 `memory_search` / `perception_search` `execute_audited`；合成 `assistant(tool_calls)` + `tool` 消息；再进现有 auto 循环 | 与其它 agent 同构；多工具轮仍可调日历/MCP；审计/任务卡/trace 一致；不碰 `required` | 多一次本地检索成本；需合成合法 `tool_call_id` | **推荐** |
| B | 云端召回短路=本地 | `might_recall` 时整轮走 `summarize_tool_result`，不进 FC | 改动面小、与本地完全对称 | 召回+日历/邮件同句会丢后半能力 | 否 |
| C | 首轮单工具 + 强指令 | 仿规划轮：首轮只挂 `memory_search` +「必须调用」 | 少写注入逻辑 | 仍是 `auto`，可再次空 `[]`；同失败类 | 否（可作 A 的加强，不作主路径） |
| D | `tool_choice: required` | 协议强制 | 最干净 | 与现网 DeepSeek 约束冲突；`plan-task-card` 已排除 | 否 |

---

## 3. 推荐设计（方案 A）

### 3.1 触发条件

在 `cloud_tool_loop` 组装完首轮 `msgs`（含本轮 user）之后、规划轮 / 主循环之前：

1. 若 `kit.catalog_all()` 含 `memory_search` → 强制执行一腿（kit 挂载时已过 `might_recall`，此处不再复判词表）。
2. 若含 `perception_search` → 再强制一腿（与本地「先 recall 后 perceive」同序）。
3. 两腿皆无 → 零改动，直接现有循环。

闸门权威仍在 `build_agent_kit`（`might_recall` / `might_perceive`），本方案只补「云端有工具却不执行」的空洞。

### 3.2 执行与注入

对每一强制腿：

1. `args = memory_search_args(user_text)`（与本地共用，禁止复制解析）。
2. `execute_audited(store, kit, name, args)`。
3. 失败：落审计 + `rec.tool_call(..., "error", ...)` + `kit.trace("cloud:forced-{name}:error")`；**不阻断**后续 FC（模型仍可直答或调其它工具）。
4. 成功：
   - 生成稳定唯一 `call_id`（如 `forced_{name}_{nanos}`）。
   - `msgs.push(assistant_tool_calls([{id, name, arguments}]))`；
   - `msgs.push(tool(call_id, summary))`（摘要规则与循环内一致：`ToolOutput.summary`）。
   - `rec.tool_call` + `kit.trace("cloud:forced-{name}")`。
   - 惰性开任务卡逻辑与循环内「首次工具执行」对齐（强制腿算第 1 次执行，避免「有检索无卡」）。
   - `executed` / `summaries` / `label`（`builtin:…`）与正常循环记账一致。

### 3.3 与后续 FC 的关系

- 强制注入后 **仍走** `tool_choice: auto` 主循环；模型可基于已注入结果直接作答，或再调日历 / MCP / 文件等。
- **保留** `memory_search` / `perception_search` 在后续 `tools[]`（允许追问式二次检索）；同参命中 `TurnToolCache` 则不重复重算。
- **不**因强制腿改 skill 注入、危机拦截、总结线前置（`summary::intent` 仍优先于本路径）。

### 3.4 明确不做

- 不把 skill 写进 `tools[]`。
- 不恢复三级 JSON / 本地 `tools[]`。
- 不启用 DeepSeek `tool_choice: required`。
- 不在 command / 前端平行实现检索。
- 不靠加长 system「请记得调用 memory_search」作为主修复。

---

## 4. 代码落点与 §12

| 项 | 要求 |
|---|---|
| 共享参数 | 继续用 `local_legs::memory_search_args` |
| 新模块 | 新建 `dialogue/cloud_forced.rs`（强制执行 + 协议注入）；**禁止**向已超限的 `cloud_loop.rs`（当前 ~890 行）净增逻辑 |
| `cloud_loop` | 同 PR **拆分**至各文件 ≤700：至少抽出强制召回调用点；宜顺带抽出规划轮或护栏块到 colocated 文件（同层、不加抽象层） |
| 接线 | `cloud_tool_loop` 在 `msgs` 就绪后调用 `cloud_forced::inject_recall_legs(...)` |
| 单测 | `dialogue/tests.rs` 或 `cloud_forced` 旁测：见 §6 |

---

## 5. 待裁决（建议默认）

| # | 问题 | 建议 | 备选 |
|---|---|---|---|
| Q1 | 主方案 | **A 强制注入后继续 FC** | B 短路；C 仅强指令 |
| Q2 | 感知是否同强制 | **是**（与本地对称） | 仅 memory |
| Q3 | 强制失败是否阻断循环 | **否**（审计后继续） | 失败则模板提示并结束 |
| Q4 | 强制后是否移出 `tools[]` | **否**（缓存去重） | 是（省目录 token） |
| Q5 | 强制腿是否开任务卡 | **是**（与「有工具执行」语义一致） | 否（减少 UI 噪音） |

未确认前按建议默认实施；偏离须在 PR 写明。

---

## 6. 验收

### 6.1 单测（MUST）

1. 召回话术 + Mock 云端首轮返回空 `tool_calls` → trace 仍有 `cloud:forced-memory-search`，且 `msgs` 在首个 HTTP 前已含 tool 结果；最终答复消费摘要（Mock 第二轮或解读断言）。
2. 无召回信号 → kit 无 `memory_search` → 零强制腿、行为与今一致。
3. `perception` 信号 → `cloud:forced-perception-search`。
4. 强制执行失败 → 有 error 审计，循环仍可直答（不 panic / 不静默吞）。
5. 标签：强制成功且模型未再调其它工具 → `tool` 为 `builtin:memory_search`（或等价），**不再**仅因 skill 回退成 `skill:…` 掩盖召回。

### 6.2 真机（SHOULD，发版前）

- 复现原句「我是否说过…哈哈哈 / 1111」：trace 有 `memory_search` 工具步；答复基于检索而非「没有工具」。
- 召回 + 日历同句：强制召回后仍能 FC 调日历（若开关开）。
- `pnpm check`；相关 `cargo test`；不删测、不关 lint。

---

## 7. 里程碑

| # | 交付 | 依赖 |
|---|---|---|
| M0 | 本文裁决闭合（Q1–Q5） | — |
| M1 | `cloud_forced.rs` + `cloud_loop` 拆分接线 + §6.1 单测 | M0 |
| M2 | 真机样本 + 必要时补 `RECALL_MARKERS`（仅当闸门假阴性，与本缺陷正交） | M1 |

---

## 8. 风险

| 风险 | 档 | 对策 |
|---|---|---|
| 误召回（`might_recall` 假阳性） | 中 | 沿既有「假阳只多一轮成本」哲学；强制腿本地 SQL，不出云端原文以外的额外隐私面（参数仍可能随后续 FC 出设备——与今日 FC 一致） |
| `cloud_loop` 超限加剧 | 高 | §4 同 PR 拆分，硬门禁 |
| 合成 tool 消息被模型忽略 | 低 | 协议合法；单测锁注入顺序；真机看首轮是否仍胡答 |
| 与规划轮顺序 | 低 | **先强制召回注入，再 `plan_intent`**——计划步可引用已召回事实 |

---

## 9. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-11-26 | 初稿：对标其它 agent / 本地强制腿；推荐方案 A；待 Q1–Q5 |
