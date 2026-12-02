# plan-memory-layers v1 — 记忆分层 + 会话压缩（X / Y / Z）

| 文档信息 | 内容 |
|---|---|
| 版本 | v1.1（评审回填） |
| 日期 | 2026-12-02 |
| 状态 | **已实施** M0–M4（SCHEMA 26；X=24 / digest 字与 token 上限 1200） |
| 上游 | [`plan-memory.md`](../../plan-memory.md)（三层记忆已实施）；[`plan-context.md`](../../plan-context.md) v0.8（L0/L1/L2 压缩已实施）；[`plan-context/v1`](../../plan-context/v1/index.md)（软预算 / 目录，并行）；[`plan-user-profile.md`](../../plan-user-profile.md)；[`plan-intelligence-phase2/v1`](../../plan-intelligence-phase2/v1/index.md) |
| 定位约束 | 真值不删；本地零 `tools[]`；能力一份权威；压缩只改投影；热路径不调模型摘要；不新建平行记忆库 |
| 一句话 | **长期记忆仍是 events→facts→偏好/边界（+画像）；会话内用 X 原文 / 超 Y 一次压缩 / 超 Z 二次压缩，并把「窗口裁掉但不进 digest」的洞补上** |

---

## 0. 为何要写这份

现状其实已经有两套「分层」词汇，容易混：

| 词 | 实际指什么 | 权威（本版后） |
|---|---|---|
| 记忆三层 | `events` → `facts` → `preferences`/`boundaries` | `plan-memory`；出口收紧见本文 §2 |
| 上下文压缩阶梯 | 装配裁剪 → 抽取式 digest → 模型重写 digest | **本文 C0/C1/C2**（`plan-context` 的 L0/L1/L2 为同义历史名） |
| 人格 L1/L2/L3 | 宪法 / 表达 / 状态 | `persona`（与压缩无关） |

会话压缩已落地大半（`context::build` + `sessions.digest` + 可选夜间模型重写），但仍有已知缺口与语义漂移：

1. **窗口上限单独裁掉的轮不进 digest**（`plan-context` §6.4 已知取舍）：`HISTORY_MAX_TURNS` 挡掉的更早历史在预算充足时长会话里会「静默失忆」。
2. **触发条件绑在「预算装不下」**，而不是「轮数超过阈值」——本地小窗与云端大窗手感不一致。
3. **第三层记忆出口过多**：同一次抽取可同时写 fact、preference、`user_profile`；`preferences.category` 仍含 `boundary`，但真正常驻的是 `boundaries` 表。
4. 产品需要一套可叙述的规则：**最近 X 轮原文；超过 Y 轮开始压；摘要覆盖超过 Z 轮再二次压**——本文把这套与长期记忆放在同一张图里，避免再平行发明一层。

---

## 1. 总览：两轴分层（不要合成一层）

```text
时间轴（会话内投影，可逆）                 语义轴（跨会话真值，可遗忘）
─────────────────────────────           ─────────────────────────────
  本轮用户原文（永不截）                    Layer-3b  boundaries（每轮常驻）
  最近 X 轮原文 messages                   Layer-3a  preferences（召回/隐式）
  session digest（一次 / 二次压缩）         Layer-3p  user_profile（每轮常驻）
  （隐式 retrieved：跨会话联想，非本会话）   Layer-2   facts（可追溯断言）
                                           Layer-1   events（唯一 ground truth）
```

**裁决 D1**：会话压缩 **不是** 记忆第四层。digest 只服务「这一会话喂给模型的投影」；跨会话长期知识仍只经 consolidate → facts / preferences / boundaries / profile，经 `memory_search` / `implicit` 召回。

**裁决 D2**：命名统一——本文用 **Layer-1/2/3** 专指长期记忆；会话压缩阶梯用 **C0 / C1 / C2**（Compress），避免再与人格 L1/L2 撞名。代码里可继续叫 `digest` / `HISTORY_MAX_TURNS`；**压缩触发与阶梯语义以本文为准**，`plan-context` 文首应注明「L0/L1/L2 = C0/C1/C2」。

---

## 2. 长期记忆分层（语义轴，沿用并收紧）

### 2.1 定义（不变式仍强制）

| 层 | 载体 | 写入 | 改写规则 | 读出 |
|---|---|---|---|---|
| Layer-1 事件 | `events` | 对话落库、感知等（**consolidate 阶段①「会话纪要写回 events」未启用，禁止把 digest 写回本表**） | **只增不改** | 会话历史 / consolidate 原料 / forget 起点 |
| Layer-2 事实 | `facts` | consolidate 抽取 | 推翻只打 `invalid_at`；重复提及 bump confidence（受 `independence_group` 约束） | `memory_search`、`implicit`（fact） |
| Layer-3a 偏好 | `preferences` | fact 升格（confidence ≥ 0.8） | 同 content 合并；不静默改 content | 检索；**不**每轮全文注入 |
| Layer-3b 边界 | `boundaries` | 抽取 category=boundary 直写 | 归一化去重；检索免衰减 | **每轮**进 system（安全） |
| Layer-3p 画像 | `user_profile` | 抽取双出口 / 手工 | **可覆盖**；`manual` 不被自动盖 | **每轮**固定注入（身份常量） |

溯源统一走 `memory_evidence`（fact / preference / boundary / profile → event）。用户「忘掉」走 `memory::forget`，投影（digest + C2 水位列）随 session 级联清。

### 2.2 本版对第三层的收紧（D3）

| 项 | 现状问题 | 本版裁决 |
|---|---|---|
| `preferences.category = boundary` | 与 `boundaries` 表语义重叠 | **新写入禁止**：boundary 只进 `boundaries`；存量可读，升格路径保持 `continue` 不写 preference |
| 同一句话三出口 | fact + profile + preference 可能并存 | **允许短期并存**（fact 留痕、profile 当前值）。装配**不做** content/key 级去重（facts 无 profile key，不可测）；只保证 **段序**：画像/边界在 system 前部，implicit / digest 在后——模型先读到常驻身份 |
| `importance` | 默认恒为 3，却参与排序 | **本版不修公式**；文档降级为「未成熟字段」；删除/精排另案，禁止宣传为质量指标 |

### 2.3 与会话压缩的边界

| 允许 | 禁止 |
|---|---|
| digest 引用「用户说过在用 Rust」作为会话背景 | 因 C1/C2 压缩而 `INSERT`/`UPDATE` facts |
| 夜间 consolidate 读 **events 原文** 抽事实 | 夜间把 digest 当抽取唯一原料（digest 非 ground truth） |
| forget_session 清 events + 派生 + 该 session digest + C2 水位 | 压缩失败时假装 events 已 consumed |

---

## 3. 会话压缩阶梯（时间轴）：X / Y / Z

### 3.1 三个阈值（产品叙述 = 实现常量）

| 符号 | 常量（建议名） | 默认 | 含义 |
|---|---|---|---|
| **X** | `KEEP_RAW_TURNS` | **24**（= `HISTORY_MAX_TURNS`） | 每轮装配尽量保留的**最近原文轮数**上限 |
| **Y** | `COMPRESS_AFTER_TURNS` | **24（绑死 X）** | 会话内「已落库对话轮」计数 **> Y** 时，必须对「早于最近 X 轮」的旧轮执行 **C1** |
| **Z** | `DIGEST_SECONDARY_AFTER_TURNS` | **48（= 2Y）** | **`covered_turns ≥ Z`** 时触发 **C2** |

**关系约束（MUST）**：

- `X ≥ MIN_KEEP_TURNS`（现为 2）；`Y = X`（本版不单独暴露 Y）；`Z = 2Y`。
- 滑动窗口：总轮数超过保留窗，溢出部分进 digest；digest 大约再吞下一整窗后二次压。

**`covered_turns`（唯一权威定义）**：

```text
covered_turns = 本会话中，对话轮（user/assistant 配对）里
                「该轮用于水位的 event id ≤ sessions.digest_upto_event_id」
                的轮数。

语义：已经进入（或已被 C1 合并过的）digest 覆盖范围的旧轮数。
      与「当前仍以原文注入的最近 ≤X 轮」互斥计数——原文窗内的轮
      尚未（也不应）计入 covered，直到它们滑出 X 并被 C1 合并。
```

触发 C2 的完整条件：

```text
covered_turns ≥ Z
  AND ctx_digest_model != off
  AND digest_upto_event_id > COALESCE(digest_secondary_upto, 0)   // 防抖：同 upto 不重复 C2
  AND 自上次成功 C2 以来又发生过至少一次 C1 追加（upto 前进）
```

单测只断言上述定义；**禁止**再使用「covered − X」或「digest 行数」作为硬闸（行数仅作观测，见 §9）。

### 3.2 三级压缩（C0 / C1 / C2）

```text
每轮 context::build
  │
  ├─ C0 装配裁剪（热路径，零模型）
  │     从最旧丢；最近 min(X, 预算能装下的) 轮原文进 messages
  │     最近 MIN_KEEP_TURNS=2 硬保底
  │
  ├─ 触发 C1？（满足任一）
  │     (a) 本轮 C0 的 dropped > 0
  │     (b) session_turn_count > Y 且存在尚未进 digest 的旧轮
  │         → 【读库】单独查询 (digest_upto, pivot] 上的对话轮
  │            pivot = 最近 X 轮之前的最大 event id
  │            不得复用 dialogue_turns_meta(..., LIMIT=X) 当作旧轮来源
  │         → 抽取式短行，merge 进 digest；更新 digest_upto
  │         → 同轮二次 build，带上新 digest
  │
  └─ 触发 C2？（非热路径）
        covered_turns ≥ Z 且开关允许且防抖通过
        → 本地模型把 digest 重写成 ≤ SECONDARY_MAX_CHARS 人话
        → CAS 写回；成功则写入 digest_secondary_upto；失败保留原文
```

| 级 | 时机 | 手段 | 成本 | 落库 |
|---|---|---|---|---|
| **C0** | 每轮 | 按 token 预算丢最旧原文轮 | 零 | 否 |
| **C1** | 超 Y 或 C0 丢轮 | 抽取式一行一事（诉求→结果），≤60 字/行，总长 ≤ `DIGEST_MAX_CHARS` | 零 | `sessions.digest` |
| **C2** | `covered_turns ≥ Z` | 模型重写为短文；失败回退 | 一次本地推理（默认可关） | 覆盖同一 `digest` + 更新 `digest_secondary_upto` |

**裁决 D4**：C1 触发 = **预算丢轮 ∨ 轮数超过 Y**。修复「窗口裁掉但不摘要」的洞。

**裁决 D5（C2 与后续 C1）**：

- C2 与 C1 共用同一 `digest` 字段（覆盖关系，不是堆叠「摘要的摘要」）。
- C2 成功后正文视为 **一个受保护块**（可用单行散文或显式首行标记实现；实现选一种并单测锁定）。
- 之后 C1 只**追加**新短行；当总长将超 `DIGEST_MAX_CHARS` 时：
  - **先丢最旧的 C1 短行**；
  - **不得丢弃尚未被下一次成功 C2 替换的 C2 块**；
  - 若只剩 C2 块仍超限 → 截断 C2 块尾部至上限（保开头），并打 trace `digest_c2_truncated`。
- 防抖：同一 `digest_upto` 不重复 C2；upto 相对 `digest_secondary_upto` 前进且 `covered_turns ≥ Z` 才可再跑。

### 3.3 注入形状（模型每轮看见什么）

摘要 **只进 system，不进 Messages**（避免污染 user/assistant 配对）。

```text
system =
  env
  + 人格 / 边界 / 画像 / 关系 …
  + [可选] implicit 检索块（跨会话；空则无）     ← 与 assemble.rs 一致：在 digest 之前
  + [可选] # 较早对话摘要 …   ← C1 或 C2 文本
messages =
  最近 ≤ X 轮原文（再受 C0 预算裁剪）
  + 本轮用户原文
```

| 段 | 上限 | 谁负责 |
|---|---|---|
| 最近原文 | ≤ X 轮，且 ≤ `history_room` | C0 |
| implicit | ≤ ~500 字 | `memory::implicit` |
| digest | ≤ 1200 字（M4）；C2 目标 ≤ 300 字后可再被 C1 短行追加 | C1/C2 |
| 本轮用户 | **不截** | — |

### 3.4 参数表

| 键 | 默认 | 可配？ | 说明 |
|---|---|---|---|
| `KEEP_RAW_TURNS` (X) | 24 | SHOULD：可后续接 `settings.ctx_keep_raw_turns` | 与读库装配上限同一数字 |
| `COMPRESS_AFTER_TURNS` (Y) | = X | **否**（绑死 X） | 不单独暴露 |
| `DIGEST_SECONDARY_AFTER_TURNS` (Z) | 48 | SHOULD：与 `ctx_digest_model` 同区 | 仅 C2 开时有意义 |
| `DIGEST_MAX_CHARS` | 1200 | 否 | C1/合并后总长（对齐 `CAP_DIGEST`） |
| `DIGEST_LINE_MAX_CHARS` | 60 | 否 | C1 单行 |
| `DIGEST_SECONDARY_MAX_CHARS` | 300 | 否 | C2 输出上限 |
| `ctx_digest_model` | `off` | 已有 | **仅** `off` \| `local` |

本地 `NUM_CTX=8192` 时 X=24 仍常被 C0 再裁短——预算优先，不硬塞满 24（见 `local_ctx_tests`）。

---

## 4. 数据与水位

### 4.1 沿用字段

```text
sessions.digest                 — C1/C2 唯一正文
sessions.digest_upto_event_id   — 已合并进 digest 的最大 events.id
```

### 4.2 C2 防抖水位（采纳 sessions 列，M2 bump SCHEMA）

**不**用 `settings` 塞 `digest_c2_upto:{session_id}`（forget 易漏、全局 KV 混会话态）。

```sql
ALTER TABLE sessions ADD COLUMN digest_secondary_upto INTEGER;
-- 上次成功 C2 时的 digest_upto_event_id；NULL = 从未成功二次压缩
-- 可选观测：digest_kind TEXT  -- 'extractive' | 'model'（非必须，trace 可替代）
```

`forget_session` / `forget_all`：**MUST** 清 `digest`、`digest_upto_event_id`、`digest_secondary_upto`（随 sessions 行删除即满足时在 forget 路径断言）。

### 4.3 幂等

- C1：只合并 `event_id > digest_upto` 且 `≤ pivot` 的轮；重复装配不加行。
- C2：CAS（`session_set_digest_if`）；并发 C1 追加则跳过覆盖。
- C2 防抖：`digest_upto <= digest_secondary_upto`（把 NULL 当 0）则不再跑。

---

## 5. 与夜间巩固的关系

```text
夜间 job
  ├─ consolidate（Layer-1 → 2 → 3）：只读 events，抽 facts / 升格 / 边界 / 画像
  └─ digest_pass（C2 批处理）：候选 = covered_turns≥Z 且防抖通过
        最多 N 个会话（现 DIGEST_L2_MAX_SESSIONS=3）
```

**热路径**：对话轮内只做 C0 + C1（零模型）。  
**冷路径**：C2 默认跟 consolidate 同线程；本版不另开空闲调度。

consolidate **不得**把 digest / C2 人话当作事实来源；抽取原料永远是 events。

---

## 6. 读写全景（装配契约）

段序与「谁让路」对齐 **现网 `context::assemble`**：system 内 retrieved 在 digest 前；Messages 与 system 分段预算见 plan-context。

| 顺序 | 内容 | 门控 |
|---|---|---|
| S1 | 环境 | 永不裁 |
| S2 | 用户画像 | 每轮；字符预算截断 |
| S3 | 人格宪法 / 表达 / 关系 / 状态 | 永不裁（过胖只告警） |
| S4 | 用户边界 | 永不裁 |
| S5 | implicit 跨会话记忆 | 无 token 零注入；位于 digest **前** |
| S6 | 本会话 digest（C1/C2） | 有则注入；标「系统压缩，非用户原话」；**仅 system** |
| M1 | 最近 ≤X 轮原文 | C0 预算；最近 2 轮硬留 |
| M2 | 本轮用户原文 | 不截 |
| （云端） | `tools[]` / skill / tool 结果 / 强制召回结果 | 另见 plan-context；结果进 messages，不进 digest |

**能力一份权威**：检索只在 `memory_search` / `memory::db::search`；压缩只在 `context::{build,digest_*}` + consolidate `digest_pass`；dialogue 只调、不复制。

---

## 7. 里程碑

| 里程碑 | 内容 | 验收 |
|---|---|---|
| **M0** | 本文定稿（含评审回填）；`plan-context.md` 文首加一行「压缩阶梯以 plan-memory-layers C0/C1/C2 为准」；常量名写入 `context` 注释 | 开放问题已勾选 |
| **M1** | C1 轮数腿：另查 `(digest_upto, pivot]`，**禁止**只用 `LIMIT=X` 的 meta；`session_turn_count > Y` 或 `dropped>0` 时合并；两遍装配；单测「预算充足且总轮 >Y → digest 含窗口外旧轮」 | 窗口洞关闭；误记率不升 |
| **M2** | SCHEMA 增 `digest_secondary_upto`；C2 按 `covered_turns ≥ Z` + 防抖；D5 保护块单测；`ctx_digest_model` 总闸 | 关=零推理；开且超 Z=一次重写；CAS / 保护块测绿 |
| **M3**（**已落地**） | Layer-3：`add_preference`/`promote_fact` 拒 boundary；consolidate 本就 `continue`；记忆页/画像卡文案区分 | boundary 种子测 + API 拒测；无新 `category=boundary` preference |
| **M4**（**已落地**） | `DIGEST_MAX_CHARS`→1200；X 已与 `HISTORY_MAX_TURNS=24` 同源；`local_ctx_tests` 锁定本地 8192 仍裁剪 | 常量断言 + 本地长轮 `kept < 24` |

---

## 8. 明确不做

- 用 embedding / 相关性重排历史。
- 热路径为 C1/C2 调云端模型；C2 不提供 cloud 选项。
- 把 digest 升格为 Layer-2 facts；digest 写回 `events`。
- 多会话共享一份 digest。
- 在 `memory` 模块再实现第二套裁剪。
- 装配期按「与画像同 key」过滤 implicit（不可测）。
- 本方案范围内拆走 tasks/MCP 表。

---

## 9. 风险

| 风险 | 应对 |
|---|---|
| Y=X 时每轮过窗都写库 | C1 只追加增量 + upto；无新旧轮零写 |
| C2 人话被后续 C1 挤掉 | D5 保护块；不得先丢 C2 |
| 轮数腿误用 LIMIT=X | M1 强制 `(upto, pivot]` API；单测卡假绿 |
| 超长会话每轮扫库 | 只扫 `(upto, pivot]` |
| C1 行远少于 covered | 观测 `digest_line_count`；本版不加行数硬闸 |
| 与 plan-context/v1 双改 X | 已合并：X=`HISTORY_MAX_TURNS` |

---

## 10. 开放问题（已勾选）

| # | 问题 | 裁决 |
|---|---|---|
| 1 | X 默认 12 还是 24？ | **已选 24**（M4；与 plan-context/v1 同源） |
| 2 | C2 是否允许云端摘要？ | **否**；仅 `off \| local` |
| 3 | Y 是否暴露设置？ | **否**；`Y = X` |
| 4 | Z 用覆盖轮数还是行数？ | **硬闸只用 `covered_turns`**；行数仅观测，不加硬闸 |

---

## 11. 与既有文档关系

| 文档 | 关系 |
|---|---|
| `plan-memory.md` | Layer-1/2/3 权威；本文 §2 收紧第三层出口，不改三不变式 |
| `plan-context.md` | 历史 L0/L1/L2 = 本文 C0/C1/C2；**压缩触发以本文为准**（M0 文首互指） |
| `plan-context/v1` | 预算/目录并行；X 上调并入 M4 |
| `plan-user-profile.md` | Layer-3p；段序见 §6 |
| `plan-intelligence-phase2` | implicit 仍非 tools[]；位于 digest 前 |

实施时：行为变更以本文 D1–D5 + M1/M2 验收为准；预算数字冲突时 **软预算以 plan-context/v1 为准，压缩触发以本文为准**。

---

## 12. 变更记录

| 日期 | 说明 |
|---|---|
| 2026-12-02 | v1 初稿 |
| 2026-12-02 | v1.1 评审回填：统一 `covered_turns`；段序对齐 assemble；M1 强制 `(upto,pivot]`；D3 去掉不可测 key 冲突；D5 C2 保护块；C2 水位改 sessions 列；开放问题勾选；M3 独立 PR；禁止 digest→events |
| 2026-12-02 | M1/M2 落地：`KEEP_RAW_*` 常量；`dialogue_turns_pending_compress`；turn C1 双腿；`digest_merge` D5；SCHEMA 26 `digest_secondary_upto`；`digest_pass` 按 covered≥Z + 防抖 |
| 2026-12-02 | M3：preference API 拒 boundary；consolidate 断言无 preference.boundary；UI 区分偏好/边界/画像 |
| 2026-12-02 | M4：`DIGEST_MAX_CHARS=1200`；文档 X/Y/Z=24/24/48；本地 NUM_CTX 回归测 |
