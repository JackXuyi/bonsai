# 云端强制召回 v3 — 资料注入（不伪造 tool_call）

| 文档信息 | 内容 |
|---|---|
| 版本 | v3 |
| 日期 | 2026-12-01 |
| 状态 | **已落地（代码）**；行为权威覆盖 [v2](../v2/index.md) 中「合成 assistant(tool_calls)+tool」条款 |
| 上游 | [v2](../v2/index.md)（M1 已实施）；配套预算与目录见 [`plan-context/v1`](../../plan-context/v1/index.md) |
| 定位约束 | 与 v2 相同：本地零 `tools[]`；DeepSeek 恒 `auto`；**不取消**引擎强制执行 |
| 一句话 | **该查仍由引擎先查；结果改成 untrusted 用户资料，不再假装模型自己调了工具** |

---

## 0. 相对 v2 的变更

| 项 | v2 | v3 |
|---|---|---|
| 云端挂载 memory / perception | `might_*` 才进 kit | **云端始终挂载**（目录稳定；见 plan-context v1） |
| 强制执行条件 | catalog 有名即跑 | **仅 `might_*` 命中才 `execute_audited`** |
| 注入形态 | 伪造 `assistant(tool_calls)` + `tool` | **一条用户角色资料消息** |
| 强制后留在 `tools[]` | 是（Q4） | **仍是** |
| 参数 | `memory_search_args` | **不变** |
| 失败是否阻断 FC | 否（Q3） | **不变** |
| 本地 `local_legs` | 强制腿 | **不变** |
| 主方案 A（引擎先执行） | 采纳 | **仍采纳**；只改投影形态 |

v2 §0 真机结论（`auto` 下可空跳召回）**仍然成立** → 禁止回退成「只靠模型点 memory_search」。

---

## 1. 注入契约

```text
对 name in [memory_search, perception_search]:
  if cloud and not might_*(user_text): skip execute（工具仍可在 tools[]）
  if not cloud: 不走本文件（本地 local_legs）
  if might_* and kit 有工具:
      execute_audited + 开卡/审计/trace（同 v2）
      msgs.push(user, 资料文案)   // 非 assistant tool_calls
```

资料文案必须含：`untrusted`、非模型发起、可继续调行动工具 / 同名二次检索。

禁止：为「协议好看」再写假 `tool_call_id` 进 msgs。

---

## 2. 与 plan-context v1 的分工

| 职责 | 文档 |
|---|---|
| soft 128k / 窗 1M / 目录免裁 MCP | `plan-context/v1` |
| 强制腿执行与注入形态 | **本文** |
| 域 Router | `plan-perception-forced-edge/v3`（默认关；本版不强制打开） |

实施可同一 PR：先改 `cloud_forced.rs` + `build_agent_kit` 挂载，再改预算常量。

---

## 3. 验收（增量）

1. 召回句：有 `cloud:forced-memory_search`（或等价 trace）与审计行；msgs **无** `forced_memory_search_` 形式的 assistant tool_call。
2. 闲聊：tools 含 `memory_search`，无强制执行。
3. 召回+日历同句：强制资料注入后主循环仍能点 `calendar_*`。
4. v2 单测迁移：断言从「协议成对 tool 消息」改为「用户资料段含摘要」。

---

## 4. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v3 | 2026-12-01 | 挂载与注入形态修正；不取消 Force |
| v2 | 2026-11-26 | 引擎强制 + 伪造协议注入；M1 落地 |
| v1 | 2026-11-26 | 初稿 |
