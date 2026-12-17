# 方案：Personal Agent S4 — 换机 L3 + 未读汇总 Job 模板

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-16 |
| 状态 | **L2 已实施**（换机真机勾选 §K 待；未读汇总需人工开 Mail + 模板） |
| 上游 | [`plan-personal-agent-s3/v1`](../../plan-personal-agent-s3/v1/index.md)；[`plan-data-portability/v1`](../../plan-data-portability/v1/index.md)；[`plan-jobs/v1`](../../plan-jobs/v1/index.md)；[`plan-mail/v1`](../../plan-mail/v1/index.md) |
| 定位约束 | 密钥零导出；Denied ≠ empty；主题不进 facts；Job 无内嵌脚本；用户模板默认关 |
| 一句话 | **换机 checklist 可勾；用户可打开「每日未读汇总」常驻作业** |

---

## 0. 范围

| 做 | 不做 |
|---|---|
| L3 换机勾选写入 runbook；可携带白名单补邮件/日历非密钥键 | 真机双机代勾（仍须人工） |
| 单测：脱敏后边界行仍在；人格名进包标志 | 通用 NL→job 编译器 |
| 种子 job `mail_unread_digest`（默认关 · `daily@09:00`） | 下载整理 / 会前提醒第二模板 |
| MailCard 开关 + Jobs 只读行展示 | 静默开邮件总开关 |
| 到期：读未读 → `proactive:message` 汇总（计数+发件人主题） | 把主题写入 facts / 长期 consolidation |

---

## 1. 裁决

| ID | 推荐 |
|---|---|
| D1 | 模板默认 **关**；须 `tools.mail.enabled` 才真正拉信，否则本 tick 记 ok 沉默 |
| D2 | 调度 `daily@09:00`；与 `daily_digest` 分立 |
| D3 | 可携带 allowlist += `tools.mail.*` / `tools.calendar.*` 非密钥开关 |
| D4 | Denied 时气泡诚实一句，不装「零未读」 |

---

## 2. Tasks

| ID | Task |
|---|---|
| M0 | 本文 + index / S1 指针 + runbook §2 K 换机 |
| M1 | allowlist + 边界保留单测 |
| M2 | `mail_unread_digest` 种子 / scheduler / MailCard / JobsBusy |
| M3 | 单测与文档 L2 |

---

## 3. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-12-16 | 初稿；M0–M3 L2 合入；换机 §K / 未读汇总真机待 |
