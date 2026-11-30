# W1-T1 缺口盘点：FilterReport → 前端

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 附页 |
| 日期 | 2026-11-30 |
| 上游 | [`index.md`](./index.md) W1 |

## 链路

| 阶段 | 位置 | W1 前 | W1 后 |
|---|---|---|---|
| 检测 | `generation::filter` | 三态齐全 | 同左 + budget 计数 |
| 落库 | `dialogue/persist` | events + `filter_report` JSON；hedged 触发 first_refusal | explicit → disagreement + first_refusal；budget 写入 settings |
| IPC | `turn_done` → `DialogueOutcome.filter` | 已下发 | 同左 |
| 前端消息 | `ChatMessage` | **未存 filter**；立场塞进 `note` | `filter` 字段 + `StanceMark` |
| 历史回放 | `dialogue_history` | 无 filter | **仍无**（实时轮可见即可；JOIN turn_trace 排后） |
| 设置 | `persona_snapshot` | 无预算 | `disagreementBudget` 只读行 |

## 可展示 vs 仅 Trace

| 信号 | 主对话 | Trace |
|---|---|---|
| explicit / hedged / affirmation | ✅ StanceMark | ✅ `filter_report` |
| 反对预算 overdue | 设置 PersonaCard | ✅ filter 步 `overdue` |
| 第一次拒绝你 | 公告气泡 | relationship_log |
