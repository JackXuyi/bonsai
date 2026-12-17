# 方案：数据可携带（P2-5 / W3）

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-11-30 |
| 状态 | **已实施**（W3-T1–T4 L2；导入为「暂存 + 重启应用」；换机 L3 勾选见 [`runbook-l3-acceptance/v1/checklist`](../../runbook-l3-acceptance/v1/checklist.md) §K / [`plan-personal-agent-s4/v1`](../../plan-personal-agent-s4/v1/index.md)） |
| 上游 | [`roadmap-warm-personal-agent/v1`](../../roadmap-warm-personal-agent/v1/index.md) §4；[`roadmap-agent-capabilities`](../../roadmap-agent-capabilities.md) P2-5 |
| 一句话 | **本地 zip 带走记忆与人格称呼；密钥永不进包；关系逐日分默认不导出** |

---

## 0. 裁决

| # | 裁决 |
|---|---|
| D1 | 包格式 `portability_version=1`，与 SQLite `user_version`（当前 21）分离 |
| D2 | **密钥零容忍**：不导出 `llm_cloud_entries`；MCP `headers`/`env` 清空；导入前扫描泄漏则拒写 |
| D3 | **D8**：默认导出成长/关系**阶段**与边界；`relationship_progress`（逐日分）需 wizard 二次勾选 |
| D4 | 导入 **replace** 为主：校验→暂存→启动时替换；**merge** 仅 preferences + allowlist settings |
| D5 | 主题等 `localStorage` 不进包（v1.1） |

---

## 1. Zip 布局

```text
bonsai-portable-v1.zip
├── manifest.json
├── data.sqlite              # 脱敏副本
├── settings_export.json     # allowlist KV
├── persona_name.txt         # 可选
└── perception.json          # 可选
```

### manifest.json（摘要）

```json
{
  "portability_version": 1,
  "db_schema": 21,
  "db_schema_min": 18,
  "db_schema_max": 21,
  "exported_at": "ISO-8601",
  "includes": {
    "relationship_scores": false,
    "persona_name": true,
    "perception": true
  },
  "secrets_policy": "none"
}
```

导入：`db_schema` 须落在 `[min,max]`（随 App 放宽 max）；否则 `portability_schema_mismatch`。

---

## 2. 命令

| Command | 作用 |
|---|---|
| `portability_export` | rfd 存 zip；options: `relationshipScores` |
| `portability_import` | rfd 选 zip；mode `replace` \| `merge`；replace → 暂存并 `needsRestart` |
| `portability_pending_status` | 是否有待应用的导入 |

---

## 3. 验收

- 导出 zip 无 API key / 无非空 MCP 密钥
- 默认无 `relationship_progress` 行；勾选后可有
- replace：重启后人格名 + 边界/对话可恢复
- merge：只合并偏好与白名单设置，不碰 events

---

## 4. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-11-30 | 初稿并随 W3 L2 实施 |
