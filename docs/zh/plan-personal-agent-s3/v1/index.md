# 方案：Personal Agent S3 — Remind / Digest 进 action_rank

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-16 |
| 状态 | **L2 已实施**（真机：会前提醒窗口 + 日报/明日议程催办待勾） |
| 上游 | [`plan-personal-agent-s1/v1`](../../plan-personal-agent-s1/v1/index.md)；[`plan-personal-agent-s2/v1`](../../plan-personal-agent-s2/v1/index.md)；[`plan-autonomy-phase3/v1`](../../plan-autonomy-phase3/v1/index.md) §7；[`plan-jobs/v1`](../../plan-jobs/v1/index.md) |
| 定位约束 | Decision 只答「能不能开口」；提醒权威仍在 `calendar::tick`；Ranking 只产说明书；本地零 `tools[]`；D6 不降级强行说 |
| 一句话 | **闲置开口优先会前提醒 / 日报催办，Ambient 闲聊降为兜底** |

---

## 0. 范围

| 做 | 不做 |
|---|---|
| `generate_remind`：缓存 peek → Remind 候选 | 重写 EventKit / 第二套提醒闸 |
| `generate_digest`：`daily_digest:日` 就绪或明日议程 → DigestNudge | 用户自定义 Job（S4）；PredictVerify / JobReport 全开 |
| Ambient 降权；proactive tick `pick_top` 后按 kind 开口 | 新 Speak 通道；改 Decision 打扰语义 |
| Remind 胜出 → `tick` + `calendar:remind`（与 job 幂等） | 静默期强行降级第二名 |
| Digest 胜出 → `proactive:message` 短催办（无 LLM） | 把日报正文塞进长期记忆 |

修订：`action_rank`「日历提醒权威仍在既有 lane」不变；本页只让 **候选描述符** 进入竞争。

---

## 1. 裁决

| ID | 推荐 |
|---|---|
| D1 | 价值：Remind ≫ Digest ≫ Ambient；Ambient `value` 下调 |
| D2 | `calendar_remind` job 仍可 tick+emit；与 proactive Remind 共用 `mark` 幂等，双发自然消掉 |
| D3 | Digest 优先读 settings `daily_digest:YYYY-MM-DD`；无则用明日议程条数催办 |
| D4 | 已开口 `dedupe_key` 写入 `action_spoken:{key}`，进 `already_spoken_keys` |
| D5 | Digest / Remind 开口不跑 Ambient LLM |

---

## 2. Tasks

| ID | Task |
|---|---|
| M0 | 本文 + index / S1·S2 指针 |
| M1 | `peek_reminder` + `generate_remind` / `generate_digest` / Ambient 降权 + 单测 |
| M2 | proactive：收集候选 → 按 kind 开口 + spoken 持久化 |
| M3 | 文档状态 L2 |

---

## 3. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-12-16 | 初稿；M0–M3 L2 合入；真机待 |
