# plan-capability-market v2 — 设置索引拆分 MCP / Skill

| 文档信息 | 内容 |
|---|---|
| 版本 | **v2** |
| 日期 | 2026-12-03 |
| 状态 | **已实施**（前端 IA；装≠启 / Ask / D10 沿用 v1） |
| 前序 | [`v1`](../v1/index.md)（能力一入口 + 目录\|MCP\|Skill 子页签；装≠启 / Ask 安装 / D10 仍有效） |
| 一句话 | **设置索引去掉「能力」；改为 MCP、Skill 两个满宽入口；目录按 kind 嵌进各自分区页顶** |

---

## 0. 结论（已拍板）

1. 索引「智能」组：**模型 / MCP / Skill**（均为满宽行；不再出现「能力」）。
2. **目录方案 A**：不设「能力目录」索引项；目录发现面 **嵌进 MCP / Skill 详情页顶部**，并 **按 `kind` 过滤**（MCP 页只见 mcp，Skill 页只见 skill）。
3. 旧深链 **`section=agent`（无 `tab`）默认落到 `mcp`**。
4. 业务不变：装≠启、Ask 安装、Composer `/`、主聊天侧栏不钉能力（D10）、Rust 挂载权威。

---

## 1. 目标 IA

```text
设置索引
  我与它 · 形象 / 人格与关系 / 记忆
  智能   · 模型 / MCP / Skill
  系统   · 权限与工具 / 工具审计 / 运维

详情
  /settings?section=mcp[&highlight=<id>][&catalog=1]
  /settings?section=skill[&highlight=<id>][&catalog=1]
```

### 1.1 详情页结构

```text
← 返回设置                         MCP
接入、扫描、启用与测试本机 MCP。

┌─ 从目录安装（可折叠，默认展开或记住）─────────────┐
│  MarketSection（filter=mcp）                      │
│  安装后「去管理」→ 同页 highlight / 滚到本机列表    │
└──────────────────────────────────────────────────┘

┌─ 本机 MCP ───────────────────────────────────────┐
│  McpSection（既有：接入 / 扫描 / 编辑 / 测试）     │
└──────────────────────────────────────────────────┘
```

Skill 页同构：`MarketSection(filter=skill)` + `SkillSection`。

文案建议：

| id | label | group | blurb |
|---|---|---|---|
| `mcp` | MCP | 智能 | 接入、扫描、启用与测试本机 MCP。 |
| `skill` | Skill | 智能 | 添加、提取、启用与编辑本机 Skill。 |

---

## 2. 深链与兼容

| 旧 URL | 行为 |
|---|---|
| `/settings?section=agent` | **→ `section=mcp`**（已拍板默认） |
| `/settings?section=agent&tab=mcp` | → `section=mcp`（保留 `highlight`） |
| `/settings?section=agent&tab=skill` | → `section=skill`（保留 `highlight`） |
| `/settings?section=agent&tab=catalog` | → `section=mcp&catalog=1`（目录锚在 MCP 页顶；无独立 catalog section） |
| `/settings?section=agent&tab=catalog&highlight=` | → `mcp` + `catalog=1`；highlight 若可解析为已装 id 则带到管理区 |

实现要点：

- `SettingsSectionId`：删除索引用的 `agent`，新增 `mcp` | `skill`。
- `LEGACY_SECTION_REDIRECT`（或等价）：在 `settings/page` / `sectionById` 旁路，**`router.replace` 一次**，避免「能力」壳残留。
- 新助手例如 `settingsCapabilityHref(kind: "mcp" \| "skill", opts?: { highlight?: string; catalog?: boolean })`。
- 所有 `settingsHref("agent")` 调用点改为明确 kind（权限卡等默认 **mcp**）。

---

## 3. 组件与代码落点

| 项 | 动作 |
|---|---|
| `settingsSections.ts` + 单测 | 九分区；智能组顺序 `model → mcp → skill`；legacy 映射测全 |
| `SettingsSectionView` | `case "mcp" \| "skill"`：壳层 + 过滤目录 + 管理段；**不再挂** `AgentCapabilityPanel` 顶栏 |
| `AgentCapabilityPanel` | **删除或改为纯 redirect 薄封装**（优先删，逻辑进 page/section view） |
| `MarketSection` | 增 `kindFilter?: "mcp" \| "skill"`；`onManage` 改为跳 `settingsHref(kind)`（已在对应页时可只 `highlight`） |
| `McpSection` / `SkillSection` | 保持权威管理 UI；高亮深链行为不变 |
| `PermissionTiersCard` 等 | 更新链接 |
| 索引状态（可选 P1） | `MCP · N` / `Skill · N`（有本机列表数据才显示） |
| 线框 `design/settings-wireframe.html` | 索引行同步（SHOULD） |

**不做**：新依赖、双栏设置、主聊天钉能力列表、改 market Rust schema / Ask 工具语义。

---

## 4. 目录嵌入交互细则（方案 A）

1. MCP/Skill 页顶部各嵌一块「从目录安装」；列表 **只含本 kind**。
2. 空目录：沿用 `StatePanel` empty + 刷新/稍后。
3. 安装成功：toast + 就地「去启用/管理」；`onManage` 滚到本页本机列表并 `highlight`（不必再跳 section）。
4. `catalog=1`：首次进入时展开并 `scrollIntoView` 目录块（服务旧 `tab=catalog`）。
5. 本机综览若与 `McpSection`/`SkillSection` 重复：目录块 **只做发现/安装**，本机启停细节以下方管理段为准（避免双份权威控件）。

---

## 5. 里程碑

| 步 | 内容 |
|---|---|
| M1 | `settingsSections` + legacy redirect + Index 两行 |
| M2 | 详情页组装（过滤目录 + 管理段）；拆掉能力顶栏 |
| M3 | 引用点 / Ask·Chat 深链回归；单测与 lint |
| M4 | 文档交叉引用（本 v2）；可选索引计数摘要 |

---

## 6. 验收

1. 索引「智能」仅三行：模型、MCP、Skill；满宽；无「能力」。
2. MCP/Skill 详情顶有本 kind 目录，下有既有管理段；无「目录\|MCP\|Skill」顶栏。
3. `section=agent` → 落在 **mcp**；`tab=skill|mcp|catalog` 按 §2 映射且 `highlight` 不丢。
4. 目录安装后可在同页管理/高亮；装≠启仍成立。
5. `settingsSections` 与相关前端测绿。

---

## 7. 相对 v1 的变更摘要

| v1 | v2 |
|---|---|
| 索引「能力」+ 子页签 catalog/mcp/skill | 索引 MCP + Skill；目录嵌页内 |
| 默认进能力且 tab 默认 catalog | 无「能力」；旧 agent 无 tab → **mcp** |
| `AgentCapabilityPanel` 为壳 | 壳退役；section 直达 |

v1 中 market 数据面、Ask 安装、种子与 Rust 路径 **不因本 v2 作废**。
