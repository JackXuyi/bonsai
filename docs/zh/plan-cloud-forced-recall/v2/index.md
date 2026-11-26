# 云端强制召回技术方案（Cloud Forced Recall）

| 文档信息 | 内容 |
|---|---|
| 版本 | v2 |
| 日期 | 2026-11-26 |
| 状态 | **已实施**（M1：强制注入 + `cloud_loop` 拆分 + 单测；相对 [v1](../v1/index.md)） |
| 上游 | v1；`plan-task-card.md`；`plan-perception-tool.md`；`plan-planning.md`；真机 trace（召回问句云端 `tool_calls: []`） |
| 定位约束 | 本地零 `tools[]`；能力单份权威；DeepSeek 恒 `tool_choice: auto`；不新建第二套 Intent/ReAct 引擎 |
| 一句话 | **在现有「规则分流 + 云端 ReAct」上，把召回/感知从「模型可选」改成「引擎先执行再注入」，对齐本地强制腿与其它 agent 的检索先行** |

---

## 0. 背景与问题

### 0.1 真机现象

用户：「我是否说过奇怪的话，如 哈哈哈，1111 等」

| 观察 | 含义 |
|---|---|
| 含「说过」 | `might_recall` 命中 → kit 已挂 `memory_search` |
| 云端工具轮 #1 输出 `[]` | `tool_choice: auto` 下模型选择直答 |
| 组合栏显示无关 skill | 无工具执行时 UI 回退 `skill:首包名`，非因果 |
| 答复称「只有三份摘要 / 没有回溯工具」 | 仅有 12 轮 + digest + implicit；未跑 `memory_search` |

### 0.2 根因（架构空洞）

| 路径 | 召回谁决定执行 |
|---|---|
| 本地 | 代码强制（`local_legs`） |
| 总结线 | 引擎代调（`summary_turn`） |
| **云端普通轮（现状）** | **模型 optional** → 可空跳过 |

`plan-task-card` 曾假设「云端 FC 更强」可替代代码腿；对 DeepSeek `auto` **不成立**。

### 0.3 本方案要解决 / 不解决

| 要解决 | 不在范围 |
|---|---|
| 云端召回问句必落 `memory_search`（及对称的感知腿） | 检索质量（FTS/同义/窗宽）——属 `eval_recall` / 记忆线 |
| 与本地行为对称；多工具同句不丢 FC | Intent 全生命周期状态机 |
| 审计 / trace / 任务卡与现循环一致 | `tool_choice: required`；本地挂 `tools[]` |

---

## 1. 现有架构锚点（改动必须落在此上）

```text
用户输入
  → 危机拦截
  → context 装配（历史 / digest / implicit）
  → summary::intent？ → summary_turn（引擎代调 memory_search）【不变】
  → kit 有能力？
       ├─ 云端 tool_client → cloud_tool_loop          【本方案只改这里入口】
       └─ 本地 → local_recall → local_perceive → 直答 【不变】
```

| 组件 | 职责 | 本方案关系 |
|---|---|---|
| `might_recall` / `might_perceive` | 是否把工具挂进 kit | **闸门权威不变** |
| `execute_audited` | 唯一执行口 | 强制腿必须走它 |
| `cloud_tool_loop` | ReAct：auto FC + 规划轮 + 审批 | 前插强制注入；不替换循环 |
| `local_legs::memory_search_args` | 原话 + 显式日期窗 | **强制腿共用** |
| Skill | prompt-only，不进 `tools[]` | 不变 |
| 计划轮 `submit_plan` | 多步目标外壳 | 强制召回**之后**再跑 |

权威约束：`AGENTS.md` 模型调用 / 能力单份；`plan-planning`「不重造第二套 ReAct」。

---

## 2. 方案取舍（闭合）

### 2.1 主方案对比

| # | 方案 | 裁决 |
|---|---|---|
| **A** | 引擎强制执行 → 协议注入 msgs → 继续 auto FC | **采纳** |
| B | 云端召回整轮短路=本地 `summarize_tool_result` | 否（召回+日历同句丢能力） |
| C | 仅首轮单工具 + system/user 强指令 | 否（仍 `auto`，同失败类；可作 A 的可选辅句） |
| D | `tool_choice: required` | 否（DeepSeek 约束；`plan-task-card` 已排除） |

### 2.2 明确否决：全量 Intent 状态机

外部常见流水线：

```text
Intent Created → Identified → Waiting For Parameters
  → Ready → Waiting For Confirmation → Executing → Completed/Failed
```

| 评价 | 说明 |
|---|---|
| 与现架构重叠且冲突 | 项目已有规则分流 + ReAct + ask 门 + tasks 状态；再造 Intent 实体违反「能力不重复 / 不重造执行引擎」 |
| **解决不了本缺陷** | 若 Identified 后仍等模型点工具 → 同空 `[]`；若 Identified 后引擎 Execute → 即方案 A，无需中间态 |
| Waiting For Parameters 不适配召回 | `memory_search` 契约是「query=用户原话，解析在服务端」；无槽可填 |
| Waiting For Confirmation 与「先干活」冲突 | 读档召回不应打断；写操作已有 `AskFirstGate` |
| 本地路径无法套用 | 本地零 `tools[]`，不能走「Intent → 模型选参 → FC」 |

**本方案只采用压缩语义**：`might_*` 已 Identified → **跳过等参/等模型 → 直接 Execute**。不引入 Intent 表或状态机。

### 2.3 明确否决：仅靠 system prompt 引导

- 仓库内 prompt 已用于规划轮 / 收尾「勿再调工具」——适合**收窄决策**，不适合**保证召回执行**。
- 主修复必须是引擎执行；可选在注入成功后追加一条短 user 辅句（§3.4），**不得**替代强制腿。

### 2.4 参数准确性（模糊指令）

强制腿使用 `memory_search_args(user_text)`，与本地一致：

- Descriptor 已声明：query 为用户原话，日期/关键词由系统解析。
- 模糊话术 → 脚手架剥除 → 关键词可空 → **整窗扫描** + 无日期时 `beyond` 事实腿（设计如此，非 bug）。
- 模型自编窄 query 反而可能漏召回；强制原话对召回类工具更稳。

风险在「闸门假阳性多一次宽窗检索」，不在「参数语法错」——沿既有假阳成本哲学，失败不阻断 FC。

### 2.5 裁决表（Q1–Q5 闭合）

| # | 问题 | 裁决 |
|---|---|---|
| Q1 | 主方案 | **A** |
| Q2 | 感知是否同强制 | **是**（先 memory 后 perception，同本地序） |
| Q3 | 强制失败是否阻断 | **否**（审计后继续 FC） |
| Q4 | 强制后是否移出 `tools[]` | **否**（二次检索靠 `TurnToolCache` 去重） |
| Q5 | 强制腿是否开任务卡 | **是**（算首次工具执行） |

---

## 3. 目标行为与时序

### 3.1 目标流程（云端）

```text
用户输入（含召回信号）
  → build_agent_kit 挂 memory_search
  → cloud_tool_loop
       → 装配 msgs（system + history + user）
       → 【新增】inject_recall_legs：
            execute_audited(memory_search)
            [可选] execute_audited(perception_search)
            合成 assistant(tool_calls) + tool 写入 msgs
            开任务卡 / 记账 / trace
       →（可选）plan_intent → submit_plan 轮
       → 主循环 tool_choice=auto
            模型可直接作答，或再调日历/MCP/…
       → Completed / Failed / canceled（既有）
```

无召回信号：inject 空操作，行为与今一致。

### 3.2 与本地对称性

| | 本地 | 云端（本方案后） |
|---|---|---|
| 是否执行 | 引擎强制 | 引擎强制 |
| 参数 | `memory_search_args` | 同左 |
| 之后 | 人格轮解读即终答 | **注入后继续 FC**（可多工具） |

---

## 4. 详细设计

### 4.1 模块与 §12

| 文件 | 动作 |
|---|---|
| **新建** `dialogue/cloud_forced.rs` | `inject_recall_legs(...)`：执行 + 注入 + 开卡记账；目标 ≤300 行 |
| `dialogue/cloud_loop.rs`（~890，已超限） | **同 PR 拆分净减行**：入口调用 inject；宜抽出 `cloud_plan.rs`（规划轮相关）或 `cloud_loop_util.rs`（label/specs/budget 辅助），使各文件 ≤700 |
| `dialogue/local_legs.rs` | 导出/复用 `memory_search_args`；不复制解析 |
| `dialogue/mod.rs` | `mod cloud_forced;` |
| `dialogue/tests.rs` | §6 用例（可按域拆测文件若本文件再胀） |

禁止：向 `cloud_loop.rs` 净增大段逻辑而不拆分。

### 4.2 `inject_recall_legs` 契约（逻辑规格）

```text
输入: store, kit, msgs, user_text, session_id, rec,
      task / task_open / executed / summaries / label / on_task（与循环共享可变状态）
输出: 就地改 msgs 与记账；无独立返回值（或返回强制成功条数供测）

对 name in ["memory_search", "perception_search"]:
  if !kit.catalog_all().any(|d| d.name == name): continue
  args = memory_search_args(user_text)
  kit.trace("cloud:forced-{name}")  // 例：cloud:forced-memory_search
  match execute_audited(...):
    Err(e) → rec.tool_call(error); kit.trace("cloud:forced-{name}:error"); continue
    Ok(out) →
      ensure_task_open(...)   // 执行前开卡，审计带 task_id
      call_id = format!("forced_{name}_{seq}_{nanos}")
      msgs.push(assistant_tool_calls([{id, name, arguments: args}]))
      msgs.push(tool(call_id, out.summary))
      rec.tool_call(ok, full)
      executed += 1
      summaries.push(...)
      if label.is_none() { label = tool_label(kit, name) }
```

`seq` + `nanos` 保证同轮两腿 id 不碰撞。

### 4.3 与规划轮 / 主循环顺序

1. **先** `inject_recall_legs`  
2. **再** `plan_intent`（计划可引用已召回摘要）  
3. **再** 主 FC 循环  

强制腿计入 `executed`；是否计入 `CLOUD_TOOL_CALL_CAP`：**计入**（与真实执行一致，防双强制+多 FC 撑爆）。若担心召回挤占预算：本版不特批豁免；真机过紧再议。

### 4.4 可选辅句（非主路径）

注入至少一腿成功后，可向 `msgs` 追加一条短 user（仿规划轮风格）：

> （系统：上方已是 memory_search / perception_search 的工具结果。请依据结果回答；若还需日历或其他工具可继续调用。）

- 默认：**做**（降低模型假装「没有工具」的概率）  
- 单测：断言辅句存在即可；**不**断言模型必服从  

### 4.5 标签与 UI

强制成功后 `label` 优先 `builtin:memory_search`（或 perception），避免无后续工具时回退成 `skill:…` 掩盖召回（修真机误导）。

### 4.6 不变式

1. 强制腿 **只**经 `execute_audited`（审批/缓存/审计）。  
2. `memory_search` / `perception_search` 实现仍只在各自模块。  
3. 总结线、危机、本地路径、skill 注入规则不改。  
4. 不把 skill 写入 `tools[]`；不恢复 JSON 管线。  
5. 读档强制腿不弹确认；写档工具仍走既有 ask。

---

## 5. 测试与验收

### 5.1 单测 MUST

1. 召回语 + Mock 首轮空 `tool_calls` → 仍有 `cloud:forced-memory_search`；首个 HTTP 的 msgs 已含 tool 结果；`label` 为 builtin 召回而非仅 skill。  
2. 无召回信号 → kit 无 memory_search → inject 零副作用。  
3. 感知信号 → `cloud:forced-perception_search`。  
4. `execute_audited` 失败 → error 审计 + 循环仍可直答。  
5. 召回后 Mock 再调其它工具（如 weather）→ 仍可执行（证明未短路整轮）。  
6. §12：改动后相关 `.rs` `wc -l` ≤700（`tests.rs` 除外可按存量规则，新增测文件优先独立）。

### 5.2 真机 SHOULD

- 复现原句：trace 有 memory_search；答复基于检索。  
- 「上次说的会 + 查日历」：强制召回后仍能 FC 日历。  
- `pnpm check` + 相关 `cargo test`。

---

## 6. 里程碑

| # | 交付 | 验收 |
|---|---|---|
| M0 | 本文 v2（裁决闭合） | 评审通过即可开工 |
| M1 | `cloud_forced` + `cloud_loop` 拆分接线 + §5.1 | CI 绿 |
| M2 | 真机样本勾选 + 必要时补 `RECALL_MARKERS`（闸门假阴，正交） | L3 短清单相关项 |

---

## 7. 风险

| 风险 | 档 | 对策 |
|---|---|---|
| `might_recall` 假阳性多检索 | 中 | 本地 SQL；不阻断；假阳成本可接受 |
| `cloud_loop` 再胀超限 | 高 | M1 强制拆分 |
| 模型忽略已注入结果仍胡答 | 低 | 辅句 + 真机；必要时后续再收紧解读轮（本版不做） |
| 强制腿占满 tool cap | 低 | 计入 cap；极端多工具轮真机观察 |
| 文档与 `plan-task-card`「云端 FC 更强」表述过时 | 低 | 本文件为准；task-card 不在本 PR 改史 |

---

## 8. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v2 | 2026-11-26 | 综合规格；**同日 M1 落地**：`cloud_forced` + util/plan 拆分 + 单测 |
| v1 | 2026-11-26 | 初稿与方案 A 推荐；待裁决 |
