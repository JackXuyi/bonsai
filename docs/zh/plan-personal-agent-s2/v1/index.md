# 方案：Personal Agent S2 — 邮件发送 Ask + 办完汇报

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-16 |
| 状态 | **L2 已实施**（M2 真机待：Mail.app 发信 + Ask 确认） |
| 上游 | [`plan-personal-agent-s1/v1`](../../plan-personal-agent-s1/v1/index.md)；[`plan-mail/v1`](../../plan-mail/v1/index.md) / [`v2`](../../plan-mail/v2/index.md)；[`plan-task-delivery/v1`](../../plan-task-delivery/v1/index.md) |
| 定位约束 | 本地零 `tools[]`；Ask-first；Denied ≠ empty；主题/正文不进长期记忆；仅 Mail.app |
| 一句话 | **`mail_send` 经 Ask 真发出去；副作用工具成功后聊天里出现「办完汇报」一行清单** |

---

## 0. 范围

| 做 | 不做 |
|---|---|
| `mail_send`（Ask）：to / subject / body → Mail.app `send` | IMAP、附件、抄送密送、HTML 正文 |
| `tools.mail.send` 默认关；须 `tools.mail.enabled` | 静默发送、一揽子免 Ask |
| 办完汇报：`DialogueOutcome.delivery` + 气泡清单 | 新任务引擎 / 第二套审计表 |
| Ask 预览：收件人+主题+正文摘要 | 改 `mail_draft` 为发送 |

修订：`plan-mail`「永不 send」→ 本页显式开放 **仅** `mail_send`；`mail_draft` 仍禁止 send。

---

## 1. 裁决

| ID | 推荐 |
|---|---|
| D1 | 独立键 `tools.mail.send`（默认 0），不跟 enabled 捆绑自动开 |
| D2 | `mail_send` = 新建 outgoing + send（不依赖先 draft） |
| D3 | 办完汇报只收录白名单副作用工具成功项（含 calendar_create / mail_send / mail_draft / mail_mark_read / fs 写家族） |
| D4 | 汇报行剥 untrusted 前缀；审计 detail 仍无主题/正文 |

---

## 2. Tasks

| ID | Task |
|---|---|
| M0 | 本文 + index / plan-mail 指针 |
| M1 | `MailSource::send` + Mock/AppleScript；`mail_send` Ask；开关与 MailCard |
| M2 | Ask 预览 + 挂载（ask/plan 隐藏）+ 本地诚实「发信」措辞 |
| M3 | cloud_loop 收集 delivery → DialogueOutcome；前端气泡清单 |
| M4 | 单测 |

---

## 3. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-12-16 | 初稿；M0–M4 L2 合入；M2 真机待；后续 S3 见 [`plan-personal-agent-s3/v1`](../../plan-personal-agent-s3/v1/index.md) |
