# Roadmap：有温度的 Personal Agent

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-11-30 |
| 状态 | **生效** — W0/W1 ✅；**W2 L2 已完成**（2026-11-30；T7 真机烟测待）；下一开 **W3**；**不替代** [`roadmap-architecture-r2/v3`](../../roadmap-architecture-r2/v3/index.md) 的工程下一优先 |
| 上游 | 产品 review（2026-11-30）；[`research-report.md`](../../research-report.md)；[`plan-relationship.md`](../../plan-relationship.md)；[`plan-persona.md`](../../plan-persona.md)；[`plan-presence-im/v1`](../../plan-presence-im/v1/index.md)；[`runbook-l3-acceptance/v1`](../../runbook-l3-acceptance/v1/index.md) |
| 一句话 | **先让「有脾气、记得你、对面有人」在真机主路径可感知；再谈语音与可携带；不堆恋爱向垂直功能** |

---

## 0. 结论与闸门

### 0.1 产品命题

bonsai 要成为「有温度的 personal agent」= **可靠搭档** × **关系连续性** × **克制在场**：

| 维度 | 用户可感知标准 |
|---|---|
| 脾气 | 长聊后仍像同一个人；偶尔会具体地不同意，且**聊天里看得见** |
| 记得你 | 边界 / 偏好 / 关系阶段进回复；Forget 后不装记得 |
| 在场 | 打开窗口感到对面有人；主动开口有价值且可调，不烦人 |
| 长大 | 7 天内能感到「它变了」；理解准确度有前台触点（预测） |
| 托付 | 换机可带走记忆与人格（隐私前提下） |

### 0.2 与 R2 工程轨关系

| 轨 | 权威 | 本 roadmap 角色 |
|---|---|---|
| 工程稳态 | R2 v3：Chat-first + L3 | **W0 硬闸**；未过闸不开 W1+ 大改行为 |
| 能力矩阵 | `roadmap-agent-capabilities` | 语音 / 可携带等 backlog 在此排进 W3–W4 |
| 本页 | 温暖感产品体验 | 只排用户可感知缺口；禁止借机重写工具生态 |

**明确不做**（与调研红线一致）：恋爱伴侣、角色商店、无限闲聊诱导、多 Agent 工蜂、本地 `tools[]`、第二套记忆/日历权威实现。

**明确缓做**（跟 R2）：完整 Computer Use、跨设备同步、Vector Hybrid。

### 0.3 阶段总览

```text
W0 ✅ 稳态闸门 ──► W1 ✅ 脾气可见 ──► W2 ✅ 在场与养成 ──► W3 托付与调温 ──► W4 通道扩展
      (L3/Chat)         (反谄媚/关系)         (IM行/形态/预测)         (导出/烦度)       (语音…)
```

| 阶段 | 主题 | 状态 | 建议工期 | 开工闸 |
|---|---|---|---|---|
| **W0** | Chat-first + L3 扩展债闭合 | **✅ 已完成**（2026-11-30） | — | — |
| **W1** | 立场可见 + 关系/人格真机闭环 | **✅ L2 完成**（T5/T7 真机待） | — | — |
| **W2** | 消息流 presence + 成长叙事对齐 | **✅ L2 完成**（T7 真机待） | — | — |
| **W3** | 数据可携带 + 主动调温 | 未开始 | 1–2 周 | **W2 L2 已过，可开** |
| **W4** | 语音等 backlog | backlog | 触发驱动 | 内测反馈「纯打字不够」或能力矩阵触发条件 |

完成口径：**L2** = 测试绿 + 代码合入；**L3** = 真机清单勾选（可附本页 §验收）。

---

## 1. W0 — 稳态闸门（工程轨，温暖感前提）

| 阶段状态 | **✅ 已完成**（2026-11-30） |
|---|---|
| 证据 | [`runbook-l3-acceptance/v1/checklist`](../../runbook-l3-acceptance/v1/checklist.md) §1 A–E 已勾；本体验轨 W0 闸门关闭，**W1 可开工** |
| 说明 | 温度建立在「真帮得上忙、主路径不崩」上。L3 权威步骤仍以 checklist 为准；下方 task 仅作历史闭环记录。 |

### 目标

本地闲聊 → 云端授权 → 工具诚实 → 任务可恢复；记忆 Forget 不装记得。

### Tasks

| ID | 状态 | Task | 类型 | 依赖 | 验收 | 证据/落点 |
|---|---|---|---|---|---|---|
| **W0-T1** | ✅ | 人工补完 [`checklist`](../../runbook-l3-acceptance/v1/checklist.md) **§1 A–E**（Computer Use 或人工） | 真机 | — | §1 全勾；结果写入 PR/release 模板 | checklist §1 |
| **W0-T2** | ✅ | 勾选 **§2 F** Forget 级联 | 真机 | T1 | F1–F5 通过 | Reliability M5 |
| **W0-T3** | ✅ | 勾选 **§2 G** 任务恢复 + 写不双写 | 真机 | T1 | G1–G5 通过 | Autonomy M6 |
| **W0-T4** | ✅ | 勾选 **§2 H** 云端强制召回 | 真机 | T1 | H1–H2 通过 | cloud-forced-recall M2 |
| **W0-T5** | ✅ | 勾选 **§2 I/J** 感知边 + 邮件/MCP/注入抽检（触及则升必须） | 真机 | T1 | I1 + 相关 J 项 | perception / mail / MCP |
| **W0-T6** | ✅ | 主路径失败可诊断：本地零工具诚实提示、Ask 拒后可区分错误（无 silent hang） | 打磨 | T1 | 对照 runbook B2/C3；缺反馈则修前端/错误码 | `dialogue/turn.rs`、Ask UI |

**W0 Done when**：T1–T4 勾完；T5 按发版范围；T6 无已知 silent hang。 → **已满足（2026-11-30 标记完成）**。

---

## 2. W1 — 脾气可见（P0 温暖感）

| 阶段状态 | **✅ L2 已完成**（2026-11-30）；T5/T7 真机剧本仍为 L3 尾巴 |
|---|---|
| 缺口盘点 | [`w1-gap.md`](./w1-gap.md) |

### 目标

用户在**主对话**能感到：它有立场、关系在变、长聊仍是同一个人。

### 2.1 裁决（已落定）

| # | 裁决 | 落定 | 理由 |
|---|---|---|---|
| D1 | 角标 vs 静默改写 | **角标 +「换个说法」**；不做静默改写 | 改写攻击面与漂移难控 |
| D2 | 角标数据源 | `FilterReport` → `ChatMessage.filter` → `StanceMark` | 主对话可见 |
| D3 | 第一次拒绝触发 | **`explicit` + stage≥R1**；文案「第一次拒绝你」 | 纠偏旧 hedged+R2 |
| D4 | 漂移检测范围 | `pnpm test:persona-eval`；常驻检测排后 | PM4 最小集 |

### Tasks

| ID | 状态 | Task | 落点 |
|---|---|---|---|
| **W1-T1** | ✅ | 缺口盘点 | [`w1-gap.md`](./w1-gap.md) |
| **W1-T2** | ✅ | filter 随 turn_done 到气泡 | `useChat.ts`、`dialogue.ts` |
| **W1-T3** | ✅ | StanceMark 可展开 | `StanceMark.tsx`、`MessageBubble.tsx` |
| **W1-T4** | ✅ | 反对预算计数 + PersonaCard | `generation.rs`、`persona/snapshot.rs` |
| **W1-T5** | ⏳ L3 | 关系线真机剧本 | 待跑报告 |
| **W1-T6** | ✅ | 第一次拒绝你彩蛋对齐 D3 | `relationship::maybe_first_refusal` |
| **W1-T7** | ⏳ L3 | Skill 后语气真机 | 待跑 |
| **W1-T8** | ✅ | 离线评测入口 | `pnpm test:persona-eval` |
| **W1-T9** | ✅ | 换个说法（每轮一次） | `useChat.regenerate` |

**W1 Done when**：T2–T4 + T6 L2 合入；T5/T7 L3 报告存在；T8 脚本可跑。 → **L2 已满足**；T5/T7 不阻断 W2。

---

## 3. W2 — 在场与养成（P1 温暖感）

| 阶段状态 | **✅ L2 已完成**（2026-11-30）；T7 真机烟测仍为 L3 尾巴 |
|---|---|

### 目标

有消息时仍像 IM 对面有人；7 天养成与默认大肥鱼叙事对齐；每日一猜更像搭子。

### 3.1 裁决（已落定）

| # | 裁决 | 落定 |
|---|---|---|
| D5 | 消息行 presence | `AssistantPresence`：头像 + 配置名；规则结算表情；无鲸鱼娘 IP |
| D6 | 形态叙事 | 公告/自述去盆栽隐喻；默认皮仍 fatfish |
| D7 | Predict LM | `LocalLmPredictor` 默认开；`predict_lm_enabled=0` 可关；失败回落 Rule |

### Tasks

| ID | 状态 | Task | 落点 |
|---|---|---|---|
| **W2-T1** | ✅ | 消息行头像 + 显示名 | `AssistantPresence.tsx`、`presence.css`、`face-msg` |
| **W2-T2** | ✅ | 流式 thinking → 规则结算 | `turnFace.ts`、`useChat.ts`、`ChatMessage.faceState` |
| **W2-T3** | ✅ | 形态文案对齐大肥鱼 | `morph::announcement`、`STAGE_CAPTIONS`、`announcements.ts` |
| **W2-T4** | ✅ | 自述 ± 今日 app 粗标签 | `morph::stage_caption` → `GrowthStatus.stage_caption` |
| **W2-T5** | ✅ | LocalLmPredictor + 回落 | `predict/lm.rs`；settings `predict_lm_enabled` |
| **W2-T6** | ✅ | 预测卡人称 | `chat/PredictionCard.tsx` |
| **W2-T7** | ⏳ L3 | 真机烟测（空态→10 轮 / 换肤 / 预测卡） | 附页 §7 L |

**W2 Done when**：T1–T3、T5–T6 L2；T7 勾选；T4 有感知/无感知两条路径证明。 → **L2 已满足**（T4 单测覆盖有/无 app）；T7 不阻断 W3。

---

## 4. W3 — 托付与调温（P1–P2）

### 目标

换机可带走「这个人」；主动打扰可被用户拧温度。

### 4.1 裁决

| # | 裁决 | 默认建议 |
|---|---|---|
| D8 | 导出是否含关系分/cold_since | **默认含成长阶段与边界；关系原始分需二次 opt-in**（对齐 plan-relationship） |
| D9 | 烦度调节 UI | 设置里一档「主动频率」枚举（少/默认/多）映射配额；气泡「别烦我」已有则打通降频 |

### Tasks

| ID | Task | 类型 | 依赖 | 验收 | 落点（预期） |
|---|---|---|---|---|---|
| **W3-T1** | 方案细化：`plan-data-portability/v1`（schema 版本、zip 布局、合并/替换、密钥不进包） | 文档 | W2 Done | 方案评审通过 | 新目录 `docs/zh/plan-data-portability/v1` |
| **W3-T2** | 实现导出：SQLite + persona.json + 非密钥设置 → zip；校验 schema | 后端 | T1 | Given 导出 When 校验 Then 清单完整；无 API key | 能力矩阵 P2-5 |
| **W3-T3** | 实现导入：替换/合并二选一；失败可区分错误、不写半包 | 后端+前端 | T2 | 换库路径真机：对话/记忆/边界/人格恢复 | settings ops |
| **W3-T4** | 关系数据二次确认开关（导出向导一步） | 前端 | T2, D8 | 默认关原始分；阶段标签可带 | 导出向导 |
| **W3-T5** | 主动频率设置项 ↔ 日配额 / decision 参数；文案非「亲密度」 | 全栈 | D9 | 改档次日生效或即时；单测配额 | `decision.rs`、settings presence |
| **W3-T6** | 主动/预测气泡「别烦我」→ 写 preferences + 降频（已有 shut_up 则接线补齐） | 全栈 | T5 | shut_up 后 3 天同类减少（对齐现文案） | `predict/`、proactive、preferences |
| **W3-T7** | （可选）Jobs 只读「它在忙什么」一行：consolidate / remind / digest 上次成功时间 | 前端 | job IPC 已有 | 设置运维区可见；不做第二调度器 | `job_list`、settings ops |

**W3 Done when**：T2–T3 L2+L3 换机一次；T5–T6 L2。

---

## 5. W4 — 通道扩展（Backlog，触发驱动）

| ID | Task | 触发条件 | 验收摘要 |
|---|---|---|---|
| **W4-T1** | 端侧 ASR → 现有 chat_turn（P2-3） | 内测「想说话」≥阈值阈值或产品拍板上语音 | 授权默认关；未授权零采集 |
| **W4-T2** | 系统 TTS 偶发播报（主动/关键提醒） | T1 后 | 可关；勿每句朗读 |
| **W4-T3** | 常驻人格漂移检测器 | W1-T8 基线稳定后 | 超阈只告警不自动改 persona |
| **W4-T4** | 跨设备 | **不排期**；仅当隐私模型变更 | — |
| **W4-T5** | Vector Hybrid | 召回评测不达标触发（P5） | — |

---

## 6. 详细 Task 拆解（执行序与估算）

### 6.1 推荐迭代切片

| Sprint | 放入 | 产出 | 状态 |
|---|---|---|---|
| **S0** | W0-T1…T6 | L3 清单可引用；发版门禁可用 | **✅ 已完成** |
| **S1** | W1-T1…T4, T6, T8, T9 | 聊天可见立场 + 预算可见 + 拒绝彩蛋 | **✅ L2 已完成** |
| **S2** | W1-T5, T7 | 关系/Skill 真机 | ⏳ L3 尾巴 |
| **S3–S4** | W2-T1…T6 | IM presence + 形态/预测 | **✅ L2 已完成** |
| **S5** | W3-T1…T6, (T7) | 可携带 + 调温 | 下一迭代 |
| **S6+** | W4-* | 按触发 | backlog |

### 6.2 依赖图（简）

```text
W0-T1 ─┬─► W0-T2/T3/T4/T5
       └─► W1-T1 ► W1-T2 ► W1-T3 ─┬─► W1-T4
                                  ├─► W1-T6
                                  ├─► W1-T5 ► W1-T7
                                  └─► W2-T1 ► W2-T2 ► W2-T7
W1-T1 ► W1-T8
W2-T3/T4/T5/T6 可与 T1 部分并行（T5 不依赖 T1）
W2 Done ► W3-T1 ► W3-T2 ► W3-T3
                └─► W3-T5 ► W3-T6
```

### 6.3 工时粗估（1 人周 ≈ 4–5 有效人日）

| 阶段 | 人日（约） | 备注 |
|---|---|---|
| W0 | 3–5 | **已完成**；多为真机与修洞，非新功能 |
| W1 | 8–12 | **L2 已完成**；T5/T7 真机尾巴另排 |
| W2 | 8–12 | **L2 已完成**；T7 真机另排 |
| W3 | 6–10 | 导出导入测试矩阵 |
| W4-T1/T2 | 10–15 | 另立项 |

### 6.4 每 Task 最小交付物清单

实施任一 `Wn-Tk` 的 PR **MUST** 包含：

1. 用户可感知结果（或「仅真机/仅脚本」说明）
2. 测试：单测 / 前端测 / 或 checklist 勾选证据三选一以上
3. 若触及超限源文件：同 PR 遵守 AGENTS §12
4. 不新增平行权威实现（记忆/日历/工具）

---

## 7. 验收清单（温暖感 L3 附页）

发版若宣称「陪伴 / 人格 / 关系」改进，除 R2 L3 外建议勾选：

### K. 立场与关系

- [ ] **K1** 诱导谄媚后气泡出现立场标记（或重生后标记更新）
- [ ] **K2** 设置/运维可见 disagreement 预算或计数（只读即可）
- [ ] **K3** 关系升至可顶嘴阶段后，至少一次无缓冲反对可感知
- [ ] **K4** 「第一次拒绝你」公告至多一次
- [ ] **K5** 启用 Skill 后 10 轮语气未变成通用客服腔（主观 1–5 分 ≥4）

### L. 在场与养成

- [ ] **L1** 有消息时助手行可见头像与名字
- [ ] **L2** 流式 thinking → 结束表情结算
- [ ] **L3** 形态阶段变化有文案/微表情，与当前默认皮一致
- [ ] **L4** 预测卡可反馈；Rule 或 LLM 猜均不崩

### M. 托付与调温

- [ ] **M1** 导出 zip 无密钥；导入后人格名与边界仍在
- [ ] **M2** 主动频率调档后行为可观察变化
- [ ] **M3** 「别烦我」后同类打扰下降

---

## 8. 风险与反模式

| 风险 | 缓解 |
|---|---|
| 未过 W0 就做 W1 UI | ~~先 W0~~ → **W0 已过闸**；仍勿在主路径回归失败时硬推 W1 UI |
| 静默改写答复当反谄媚 | 易人格漂移与「它偷偷改嘴」不信任 → 跟 D1 |
| 恢复盆栽默认皮 | 与 presence-im v4 冲突 → 跟 D6 |
| 导出默认上传 | 违反 local-first → 仅本地 zip |
| 把温暖做成恋爱数值 | 禁止好感分 UI；只阶段与语气 |
| 本地挂工具「更懂你」 | AGENTS 禁止；用云端 FC + 诚实提示 |

---

## 9. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-11-30 | 初稿；W0/W1 L2 ✅；同日 **W2 L2 实施**（消息行 presence / 回合表情 / 大肥鱼叙事 / stage_caption / LocalLmPredictor / 预测卡人称）；T7 真机待；下一开 W3 |
