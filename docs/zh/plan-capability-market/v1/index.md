# plan-capability-market v1 — MCP / Skill 能力目录与自主安装

| 文档信息 | 内容 |
|---|---|
| 版本 | **v1** |
| 日期 | 2026-12-02 |
| 状态 | **已实施**（M0–M4 代码落地；真机 L3 待勾） |
| 上游 | [`plan-agent-mcp-skill.md`](../../plan-agent-mcp-skill.md)；[`plan-agent-seams/v1`](../../plan-agent-seams/v1/index.md)；[`roadmap-agent-capabilities.md`](../../roadmap-agent-capabilities.md)（RK-04 / 「不做」清单）；[`plan-external-content/v1`](../../plan-external-content/v1/index.md)；[`plan-chat-first-ui/v2`](../../plan-chat-first-ui/v2/index.md)；[`ui-design-system/v1`](../../../ui-design-system/v1/index.md)；[`AGENTS.md`](../../../../AGENTS.md) |
| 一句话 | **策展能力目录（非角色商店）+ 设置内合并展示；装≠启；对话 Ask 安装；主聊天侧栏不钉能力列表** |

---

## 0. 结论

bonsai 已有 MCP 手动配置 / 本机扫描导入、Skill 本地导入 / 远端 URL / 自动提取草稿。缺口是**可浏览的策展目录**、**对话内可审批的安装路径**，以及**本机已装与目录条目的统一展示**。

本方案引入 **Capability Market（能力目录）**：

1. **目录面**：内置种子 + 可选在线刷新；设置 → 能力 →「目录」为发现主表面。
2. **本机面**：目录页 join 本机 MCP/Skill；管理细节仍在 MCP / Skill 子页。
3. **自主面**：云端 `market_search` / `market_install`（Ask）；落盘一律未启用。
4. **启用面**：安装 ≠ 启用（RK-04）。
5. **导航面**：主聊天 `SessionDrawer` **不**钉 MCP/Skill；快捷入口仅设置深链（D10）。

UI 按 Companion Garden + UX 审查收敛：**一页一个主动作、列表分行非卡片墙、一行一主按钮、装完就地提示启用**（§6.0）。

**修订旧裁决**：[`plan-agent-mcp-skill.md`](../../plan-agent-mcp-skill.md)「无社区、无商店」收窄为「**无角色商店 / 无开放投稿社区**」。

---

## 1. 现状锚点

| 现状 | 位置 | 对方案的约束 |
|---|---|---|
| MCP CRUD + 默认 disabled | `mcp_admin/servers.rs`；`mcp_servers.enabled` | 安装只写行，不得 `enabled=1` |
| 本机 mcp.json 扫描导入 | `mcp_discover.rs` | 市场安装与本机发现并列，去重复用 `row_signature` |
| Skill 包校验 + `install_pack_files` | `skill/` | 市场 skill 必须走同一校验器，禁止第二套 |
| 远端 skill URL（用户点击才 fetch） | `skill_remote.rs` | 市场条目实质是「已知 URL/模板」；无后台 fetch |
| Skill 来源多样 | 手动导入 / 远端 / 自动提取 / 内置引擎包 | 目录页须能区分来源，内置引擎包只读展示 |
| 工具 / skill 仅云端挂载 | `mount/inventory.rs`；AGENTS | 推荐/安装工具只挂云端；本地对话不可装包 |
| Ask-first 写/外发 | `ApprovalGate`；roadmap §八.3 | `market_install` 为 Ask，且不可 `session_allow` |
| 外部内容 untrusted | `injection.rs` | 目录元数据与包正文均 untrusted |
| 「角色商店」红线 | roadmap 「明确不做」 | 只列工具/技能包，不列人格/角色卡 |
| 空能力 inert | plan-agent-mcp-skill §8.3 | 仅安装未启用时 kit 与今天一致 |

---

## 2. 目标与非目标

### 2.1 目标

| # | 目标 | 完成判据 |
|---|---|---|
| G1 | 可缓存策展索引（MCP + Skill） | 内置种子必可用；在线刷新失败显式报错，回退种子/缓存 |
| G2 | 设置页「能力目录」可浏览 / 筛选 / 一键安装 | 装完出现在本机列表且 **未启用** |
| G3 | 目录页合并展示本机已装 MCP/Skill | 策展命中标状态；非目录来源进「本机」分区；启用态可读 |
| G4 | 云端对话可推荐并请求安装 | `market_search`（Read）+ `market_install`（Ask） |
| G5 | 供应链最小可控 | 种子发版冻结；在线 host 白名单；stdio 命令白名单；密钥不下发前端 |
| G6 | 审计可查 | 安装留痕；来源标 `market:<id>` 或本机来源枚举 |

### 2.2 非目标

- 开放投稿社区、评分、评论、用户上传包、角色/人格商店。
- 后台静默刷新安装、定时自动更新、自动启用、会话级「以后都同意安装」。
- 本地对话挂 `tools[]` / 注入 skill / 执行市场工具。
- 通用包管理器；OS 沙箱；v1 索引签名。
- 替代本机 `mcp_discover`；替代 Skill 自动提取草稿线。
- 在目录页重做完整 MCP/Skill 编辑器（深链到现有卡片即可）。

---

## 3. 裁决（已拍板）

### D1 市场定位 = 策展能力目录

- **做**：官方策展 MCP 模板与 Skill 包索引。
- **不做**：角色商店、UGC 社区、付费货架。
- roadmap「不做」改为：**无角色商店 / 无开放能力投稿社区**；策展目录允许。

### D2 「自主安装」= 推荐 + Ask，不是静默装

| 阶 | 谁发起 | 行为 | 启用 |
|---|---|---|---|
| 浏览安装 | 用户在目录页点「安装」 | Rust fetch/落盘 | 否 |
| 对话推荐 | 模型调 `market_search` | 只返回目录摘要（含本机状态） | — |
| 对话安装 | 模型调 `market_install` | Ask 卡确认 → 落盘 | 否 |
| 启用 | 用户 toggle / 设置 | 现有路径 | 是 |

**禁止**：无确认安装；装完自动启用；会话级自动同意安装（Q3）。

### D3 索引 = 内置种子 + 可选在线刷新（Q1）；v1 不上签名（Q2）

- **权威种子**：仓库 `src-tauri/resources/market/index.json`，随发版冻结（Q6）。
- **可选刷新**：`GET https://<whitelist-host>/bonsai-market/v1/index.json`；失败保留种子或未过期缓存，错误码 `market_unreachable`，**不**静默空目录。
- 缓存：`$APPDATA/market/cache/`；TTL 默认 6h；仅打开目录页 / 显式「刷新」 / 对话工具触发时联网。
- **D3a**：Ed25519 签名 → **M5**，v1 不做。

### D4 MCP 安装 = 配置模板落库（Q4）

| 形态 | 落点 | 说明 |
|---|---|---|
| `stdio_template` | `mcp_servers` 行 | `command` ∈ **`npx` / `uvx` / `docker`** |
| `http_endpoint` | `mcp_servers` 行 | URL 模板；headers 仅键名占位 |
| `discover_hint` | 不落库 | 导流「本机扫描」 |

**不做**：下载裸二进制；`npm install -g`；白名单外 command（`market_blocked_command`）。

### D5 Skill 安装 = 复用 `skill_remote` + `install_pack_files`

- 策展 URL 与今日远端加载同构；校验零分叉。
- 安装后 **不**写入 `skill_enabled`。

### D6 能力一份权威

- 新模块 `market/` 只做索引与安装编排；MCP/Skill 落盘走既有 API。
- **禁止**第二套连接器或解析器。

### D7 AI 优先 + 目录页统一浏览

- 云端工具完成「找 → 确认装」。
- UI「目录」页同时承担：**发现策展** + **综览本机已装**（见 §6）。

### D8 隐私与出站

- host 白名单；可选 `market_catalog_url` 覆盖须 UI 明示。
- 无默认遥测回传；远程 MCP 复用隐私文案。

### D9 目录页合并本机库存

目录 = **策展索引 ⋈ 本机库存**：

1. 策展行带本机状态；本机有、策展无的进「本机」折叠区。
2. 目录页可启停；编辑/删除走「管理」深链，不复制表单。

### D10 主聊天侧栏不钉 MCP/Skill（UI 审查拍板）

对齐 [`plan-chat-first-ui/v2`](../../plan-chat-first-ui/v2/index.md)「侧栏只放会话史」：

- **不做**：在 `SessionDrawer` 顶部嵌 MCP/Skill 列表或功能 Tab。
- **可做**：设置 `⚙` → `/settings?section=agent&tab=catalog`；Composer `/` 技能不变。
- 理由：避免第二管理面、窄窗挤占会话、本地零工具误导。

---

## 4. 索引、本机投影与数据模型

### 4.1 目录条目（wire schema）

```json
{
  "schema": 1,
  "updated_at": "2026-12-02T00:00:00Z",
  "items": [
    {
      "id": "mcp.filesystem",
      "kind": "mcp",
      "name": "Filesystem",
      "summary": "读写用户授权目录",
      "tags": ["files", "local"],
      "risk": "ask_write",
      "version": "1.0.0",
      "publisher": "bonsai-curated",
      "homepage": "https://…",
      "install": {
        "transport": "stdio",
        "command": "npx",
        "args": ["-y", "@modelcontextprotocol/server-filesystem@1.2.3", "{{roots}}"],
        "env_keys": [],
        "requires_user_fields": ["roots"]
      }
    },
    {
      "id": "skill.gmp-sop",
      "kind": "skill",
      "name": "GMP SOP",
      "summary": "药品质量体系问答口径",
      "tags": ["domain"],
      "risk": "prompt_only",
      "version": "2026.11.20",
      "publisher": "bonsai-curated",
      "install": {
        "url": "https://github.com/org/repo/tree/main/skills/gmp-sop"
      }
    }
  ]
}
```

### 4.2 本机状态存储

| 存储 | 用途 |
|---|---|
| `resources/market/index.json` | 发版种子 |
| `$APPDATA/market/cache/index.json` + `fetched_at` | 在线缓存 |
| `mcp_servers.market_id` / `market_version`（可空） | 目录来源去重与版本比较 |
| skill 旁路 `market.json` 或 frontmatter 扩展 | `market_id` + `market_version` |
| settings：`market_catalog_url`、`market_cache_ttl_secs` | 出站可控 |

密钥禁止写入市场缓存。

### 4.3 本机投影（`LocalCapability`）

`market_catalog` / `market_search` 在返回前由 Rust **合并**本机库存，前端不自己猜状态。

```text
LocalOrigin =
  | market          — 经目录安装（有 market_id）
  | manual          — 设置页表单 / 本地文件夹导入
  | discover        — mcp_discover 导入
  | remote_url      — skill_load_remote（非策展 id）
  | auto_extract    — skill_auto 草稿或已启用自动包
  | builtin         — 引擎包（daily/weekly-summary 等）

InstallState =
  | not_installed
  | installed_disabled
  | installed_enabled
  | update_available   — 仅当 market_id 命中且 catalog.version > local
```

合并规则：

| 本机对象 | 与策展关系 | 目录页落点 |
|---|---|---|
| `mcp_servers` 且 `market_id` 命中条目 | 匹配 | 策展行上展示 `InstallState` + 启停 |
| `mcp_servers` 无 `market_id`，但 `row_signature` / name 与某模板等价 | 弱匹配 | 策展行标「本机已有（手动/扫描）」；安装按钮改为「关联」或隐藏（v1：**标已有，禁用重复安装**） |
| `mcp_servers` 完全无匹配 | 仅本机 | 「本机 · MCP」分区 |
| skill 目录有 `market.json` / 同源 id | 匹配 | 策展行状态 |
| skill 无 market 元数据 | 仅本机 | 「本机 · Skill」分区 |
| 内置引擎包 | 只读 | 「本机 · Skill」分区，标签 `内置`，无卸载/安装 |
| auto_extract 未启用草稿 | 仅本机 | 「本机 · Skill」分区，标签 `草稿`；可深链到 Skill 卡清理 |

匹配键优先级：`market_id` →（MCP）`row_signature` →（Skill）包目录 id / name 大小写不敏感精确匹配。

### 4.4 去重与安装冲突

- 同 `market_id` 已存在 → `already_installed`。
- Skill 同目录 id 已存在 → v1 **拒装**，提示先卸载。
- 弱匹配本机 MCP → v1 **不写第二行**，UI 提示「本机已有，可直接启用」。

---

## 5. 模块与 IPC

### 5.1 新 Rust 模块

| 模块 | 职责 | 行数预算 |
|---|---|---|
| `market/mod.rs` | 类型、错误码、再导出 | ≤120 |
| `market/catalog.rs` | 种子 / fetch / 校验 / 缓存 | ≤400 |
| `market/local.rs` | 扫描本机 MCP+Skill → `LocalCapability`；与索引 join | ≤400 |
| `market/install.rs` | 安装编排 | ≤350 |
| `market/cmds.rs` | Tauri 命令 | ≤250 |
| `market/tools.rs` | `market_search` / `market_install` | ≤280 |
| `market/tests.rs` | fixture + join / 安装单测 | ≤550 |

`MountSource`：仅 `cloud==true` 挂市场工具。

### 5.2 Tauri 命令

| 命令 | 语义 |
|---|---|
| `market_catalog` | `{ force? }` → `{ catalog_items: MergedItem[], local_only: LocalCapability[], source: seed\|cache\|network, fetched_at }` |
| `market_search` | query/tags/kind/scope；`scope=catalog\|local\|all`（默认 `all`） |
| `market_install` | `{ id }` → 落盘 disabled（UI 手势=已确认） |
| `market_installed` | 已装 `market_id` + 本机 origin 摘要（给轻量 badge） |

`MergedItem` = 策展字段 + `state` + `local`（本地 id、enabled、origin、version）。

错误码：`market_unreachable` / `market_bad_schema` / `market_unknown_id` / `market_blocked_command` / `already_installed` / `skill_injection` 等。

### 5.3 内置工具

| 工具 | Access | 行为 |
|---|---|---|
| `market_search` | Read | ≤10 条；含 `state` / `origin`，避免推荐已启用重复项 |
| `market_install` | **Ask**（不可 session_allow） | 确认后安装；文案固定提示「未启用」 |

本地 kit 不挂上述工具。

---

## 6. UI

> 设计依据：[`ui-design-system/v1`](../../../ui-design-system/v1/index.md)（Companion Garden）；`ui-ux-pro-max`（导航层级 / 空态 / 确认 / 徽章语义 / 触控焦点）；`design-engineer` interaction-language（一行一主动作、装完就地反馈、启停可逆不弹确认）。

### 6.0 设计优化原则（相对初稿）

| # | 问题（初稿） | 优化 |
|---|---|---|
| U1 | 策展 + 两大本机分区同屏，像仪表盘 | **本机默认折叠**（`<details>`）；目录页主动作=发现与安装 |
| U2 | 行上多按钮并列（启用+管理+删除） | **一行一主按钮**；次要进 `…` 菜单 |
| U3 | 装完无就地反馈 | 安装成功：**行内**「已安装（停用）· [启用]」，可辅以 polite toast |
| U4 | 启停也像危险操作 | **启停立即生效**，不弹确认；删除才具名确认 |
| U5 | 状态靠彩色 pill | **文字状态**（+ 可选 muted 前缀符号）；不单靠颜色 |
| U6 | 筛选像营销 chip 墙 | `aria-pressed` 分段按钮；可换行，不裁切 |
| U7 | 主聊天侧栏钉能力 | **D10 禁止**；设置深链即可 |
| U8 | 缺 loading/error 布局预留 | 列表骨架等高；刷新失败横幅不顶走行按钮 |

视觉：列表用分隔行，**不做**嵌套卡片墙；吃现有 `--ink/--muted/--line` token。

### 6.1 信息架构

```text
设置索引
  └─ 能力  →  tab=catalog|mcp|skill
                ├─ 目录（默认）：发现 + 折叠本机综览
                ├─ MCP：接入 / 扫描 / 编辑 / 测试
                └─ Skill：添加 / 自动提取 / 编辑

聊天主表面
  ├─ SessionDrawer：仅会话（不钉 MCP/Skill）
  ├─ ChatChrome ⚙ → settings?section=agent&tab=catalog
  └─ Composer `/`：对话内技能（既有）
```

`settingsSections.agent.blurb`：「能力目录、MCP、Skill 与可扩展能力包。」

深链：`/settings?section=agent&tab=catalog|mcp|skill&highlight=<id>`（tab 切换 `scroll={false}`）。

### 6.2 文字版 UI wireframe

#### 6.2.1 设置索引

```text
设置
────────────────────────────────
我与它
  形象 / 人格与关系 / 记忆

智能
  模型
  能力  ▸   能力目录、MCP、Skill…     ← 默认进「目录」

系统
  权限与工具 / 工具审计 / 运维
```

#### 6.2.2 能力顶栏 + 子页签

```text
← 返回设置
能力
发现、安装与管理可扩展能力。安装后默认停用。

  [ 目录 ]  [ MCP ]  [ Skill ]
    ═══
```

页签：键盘左右可达；当前页签文字对比 + 底边标记（不只靠颜色）。

#### 6.2.3 目录页（优化后）

```text
┌─ 能力目录 ─────────────────────────────────────┐
│ 搜索能力…                              [刷新]  │
│ 数据源：种子 · 发版内置                         │
│ （刷新失败时）⚠ 在线更新失败，仍显示发版种子。  │
│                        [重试]                  │
│                                                │
│ 类型  [全部▾] [MCP] [Skill]     ← aria-pressed │
│ 状态  [全部▾] [未安装] [已装] [已启用]          │
│                                                │
│ ── 可安装 ─────────────────────────────────── │
│                                                │
│ Filesystem                          MCP        │
│ 读写用户授权目录 · 写入需询问 · v1.0.0          │
│ 未安装                                         │
│                              [ 安装 ]          │
│ ───────────────────────────────────────────── │
│ GitHub Issues                       MCP        │
│ 查询与评论 issue · 远程出站 · v0.4.1            │
│ 已安装 · 未启用                                │
│   刚装好？可直接启用。                          │
│                    [ 启用 ]   [ … ]            │
│                    … → 管理 · 卸载              │
│ ───────────────────────────────────────────── │
│ Brave Search                        MCP        │
│ 网页检索 · 远程出站 · v1.2.0                    │
│ 已启用                                         │
│                    [ 停用 ]   [ … ]            │
│ ───────────────────────────────────────────── │
│ Weather                             MCP        │
│ 天气 · 本机已有（扫描）· 未启用                 │
│ （不提供安装，避免重复）                        │
│                    [ 启用 ]   [ … ]            │
│ ───────────────────────────────────────────── │
│ GMP SOP                            Skill       │
│ 药品质量问答口径 · 仅提示 · 2026.11.20          │
│ 未安装                                         │
│                              [ 安装 ]          │
│ ───────────────────────────────────────────── │
│ 周报口径                           Skill       │
│ 周报语气 · 已启用 · 有新版本（请卸载后重装）     │
│                    [ 停用 ]   [ … ]            │
│                                                │
│ ▸ 本机另有 4 项（策展未收录）          [展开]   │
│   （折叠默认；展开后：）                         │
│   my-company-crm · MCP · 手动 · 未启用          │
│                      [启用] [ …→管理/删除 ]     │
│   cursor-docs · MCP · 扫描 · 远程 · 已启用      │
│   onboarding-notes · Skill · 手动 · 未启用      │
│   task-habit-draft · Skill · 草稿 · 12 天后清理 │
│                      [去 Skill] [清理]          │
│   daily-summary · 内置引擎包 · 只读             │
│                                                │
└────────────────────────────────────────────────┘

加载中：保留搜索+筛选壳，下列 4 行等高骨架（aria-busy）。
搜索无命中：
  没有匹配「xxx」。试试 MCP / Skill，或清除筛选。
  [清除筛选]   [去 MCP 手动接入]
本机折叠计数为 0：不渲染「本机另有」行。
```

#### 6.2.4 安装确认（模态）

```text
┌─ 安装「Filesystem」─────────────────────┐
│ MCP · bonsai-curated · v1.0.0           │
│                                         │
│ 将写入本机并保持停用，启用前不会调用。    │
│                                         │
│ 传输  stdio                             │
│ 命令  npx                               │
│ 参数  -y @modelcontextprotocol/…@1.2.3  │
│                                         │
│ 授权目录 roots *                        │
│ [ /Users/me/Projects              ]     │
│                                         │
│ 风险：写入操作需询问（Ask）。             │
│ （http 时）参数会发往 <url>。            │
│                                         │
│ 焦点：开层进首字段；Esc 关；关后回「安装」│
│                                         │
│        [ 取消 ]     [ 确认安装 ]         │
│                     （pending 防重复点）  │
└─────────────────────────────────────────┘
```

成功：关层 → 该行变「已安装 · 未启用」+ 主按钮改「启用」；`role=status`：「已安装 Filesystem，仍为停用。」

#### 6.2.5 MCP 管理页（tab=mcp）

```text
┌─ MCP 工具 ──────────────────────────────────┐
│ 新接入默认停用。策展项请优先在「目录」安装。  │
│                                             │
│ [ ＋ 接入 ]              [ 扫描本机 ]        │
│                                             │
│ GitHub Issues                               │
│ stdio · 目录 · v0.4.1 · 缓存 6 工具 · 未启用 │
│              [启用]  [测试]  [ …编辑/删除 ]  │
│ ─────────────────────────────────────────── │
│ Brave Search                                │
│ http · 目录 · 远程 · 已启用                  │
│              [停用]  [测试]  [ … ]           │
│ ─────────────────────────────────────────── │
│ my-company-crm                              │
│ stdio · 手动 · 未启用                        │
│              [启用]  [测试]  [ … ]           │
│                                             │
│ （空）还没有 MCP。                           │
│ [去目录安装]  或  [＋ 接入] / [扫描本机]     │
│                                             │
│ 审批  ( 自动放行 · 每次询问 )                │
└─────────────────────────────────────────────┘
```

`highlight` 深链：目标行 `scroll-margin` + 短暂 `accent-wash` 高亮，不抢焦点陷阱。

删除确认（具名）：

```text
删除 MCP「my-company-crm」？
配置将移除；可稍后再接入。
        [ 保留 ]     [ 删除配置 ]
```

#### 6.2.6 Skill 管理页（tab=skill）

```text
┌─ 技能包（Skill）────────────────────────────┐
│ 已启用 2 个 · 云端注入名+简介，正文按需加载。 │
│                                             │
│ [ ＋ 添加技能 ]                              │
│                                             │
│ 自动提取  [关→开]     [清理过期草稿]         │
│ 夜间从成功任务生成草稿；默认停用。            │
│                                             │
│ GMP SOP · 目录 · 已启用 · 已用 3 次           │
│              [停用]  [ …编辑/删除 ]          │
│ onboarding-notes · 手动 · 未启用             │
│              [启用]  [ … ]                   │
│ task-habit-draft · 自动提取草稿 · 未启用     │
│              [启用]  [ … ]                   │
│ daily-summary · 内置引擎包 · 只读            │
│                                             │
│ （空）还没有技能包。                         │
│ [去目录安装]  或  [＋ 添加技能]              │
└─────────────────────────────────────────────┘
```

添加技能（三通道不变：目录导入 / 远端链接 / 手写）。

#### 6.2.7 对话 Ask（`market_install`）

```text
┌─ 需要确认 · 安装能力 ───────────────────┐
│ 安装 MCP「Filesystem」并保持停用。         │
│ 启用：设置 → 能力 → 目录 / MCP。           │
│ npx -y @modelcontextprotocol/…           │
│                                          │
│      [ 拒绝 ]           [ 允许安装 ]      │
└──────────────────────────────────────────┘
```

不可「本会话不再询问」。允许后可 toast + 链到目录高亮行。

### 6.3 状态与操作矩阵

| 状态 | 主按钮 | `…` / 次要 | 确认？ |
|---|---|---|---|
| 未安装 | 安装 | — | 安装层（出站/落盘成本） |
| 已装·未启用 | 启用 | 管理、卸载 | 否 / 卸载要 |
| 已启用 | 停用 | 管理 | 否 |
| 可更新 | 停用或启用 | 文案指引重装 | — |
| 弱匹配本机 | 启停 | 管理；无安装 | 否 |
| 本机折叠项 | 启停 | 管理/删除 | 删除要 |
| 内置 | — | 说明 | — |
| 草稿 | 去 Skill | 清理 | 清理要 |

### 6.4 交互与无障碍细则

1. 触控目标 ≥44px；行主按钮与 `…` 间距 ≥8px。
2. 模态：开层移焦、Tab 陷阱、Esc 关、关闭归焦触发控件。
3. 筛选按钮：`aria-pressed`；状态变化不挪走主按钮占位（防 CLS）。
4. 成功/计数：`role=status` 完整短句，不只报数字。
5. 启停失败：行下或 `humanizeAgentError`，不 silent。
6. 从设置索引进能力 → 默认 `catalog`；分区内记住 tab。
7. 窄窗 Companion：单列；筛选换行；本机默认折叠。

### 6.5 前端约束

- `commands.ts` 封装；`MarketSection.tsx` 新建；MCP/Skill 只加徽章 / `…` / 高亮。
- 复用既有 `card-title` / 列表分隔节奏；禁止新造彩色 pill 体系与卡片墙。
- 单测：默认折叠本机、装完就地「启用」、深链高亮、D10 无 SessionDrawer 入口、空态 CTA。

---

## 7. 安全清单

| # | 条款 | 落点 |
|---|---|---|
| S1 | 永不自动启用 | install 断言 disabled |
| S2 | Ask 且不可 session_allow | `market_install` |
| S3 | stdio ∈ npx/uvx/docker | `install.rs` |
| S4 | host 白名单；覆盖明示 | `catalog.rs` |
| S5 | skill 走 injection + 大小上限 | 既有校验器 |
| S6 | 密钥不进前端/缓存 | 仅键名 |
| S7 | 无安装遥测回传 | — |
| S8 | 出站 host 变更写 PR 攻击面 | 若有 |
| S9 | 远程 MCP 隐私提示 | 确认层 |
| S10 | 本机分区不泄露 headers/env 明文 | 列表脱敏 API |

---

## 8. 里程碑

| # | 事项 | 交付 | 依赖 |
|---|---|---|---|
| M0 | schema 冻结 + 种子 fixture + join 类型 | `resources/market/index.json`；`LocalCapability` 单测夹具 | — |
| M1 | catalog 种子/缓存/刷新 + `market_catalog`（含 join） | 断网回退种子；本机状态正确 | M0 |
| M2 | 目录 UI（§6.0 原则：折叠本机、一行一主按钮、装完就地启用）+ 启停 | G2+G3；U1–U8 | M1 |
| M3 | 云端 `market_search` / `market_install` + Ask | 摘要含 state | M2 |
| M4 | 首批 ≥5 MCP + ≥5 Skill 策展 + L3 勾选 | runbook 增项 | M3 |
| M5 | 可选：索引签名 / 真更新安装 | D3a | 需求触发 |

每里程碑：`pnpm check` + 相关单测 + 前端 tsc/测试；安装未启用与 join 徽章为必测。

---

## 9. 风险

| 风险 | 档 | 对策 |
|---|---|---|
| 「角色商店」误读 | 高 | 文案统一「能力目录」；禁人格类条目 |
| 恶意 stdio 模板 | 高 | 白名单 + 禁用默认 + Ask + RK-04 |
| 静默安装 | 高 | D2；无 session_allow |
| 目录与本机双列表认知分裂 | 中 | D9 + 本机默认折叠（U1） |
| 主聊天侧栏钉能力破坏 Chat-first | 中 | D10；仅设置深链 |
| 弱匹配误伤（同名不同 server） | 中 | 优先 `market_id`；弱匹配只只读提示不覆盖配置 |
| 在线索引投毒 | 中 | 白名单 host；失败回退种子；M5 签名 |
| npx/uvx 供应链 | 中 | pin 版本；启用前 test |
| 范围蔓延成包管理器 | 中 | §2.2；RK-05 |

---

## 10. 验收

| ID | Given / When / Then |
|---|---|
| A1 | 无网首次启动 → 目录展示种子条目，非空、无伪造成功 |
| A2 | 安装 MCP → DB `enabled=0` 且带 `market_id`；策展行变「已安装·未启用」 |
| A3 | 安装 Skill → 未进 `skill_enabled`；徽章「已安装·未启用」 |
| A4 | 启用后刷新目录 → 徽章「已启用」；本机分区不重复出现该条 |
| A5 | 手动添加的 MCP（无 market_id）→ 仅出现在「本机 · MCP」或弱匹配提示 |
| A6 | 自动提取草稿 skill → 「本机 · Skill」且标签 `草稿` |
| A7 | 内置引擎包 → 本机分区只读，无卸载 |
| A8 | 云端 `market_install` 拒绝 → 无落盘 |
| A9 | 本地对话 → 无 `market_*` |
| A10 | 重复 `market_id` → `already_installed` |
| A11 | 白名单外 command → `market_blocked_command` |
| A12 | 注入句式 skill → 拒装 |
| A13 | 目录页本机区默认折叠；计数为 0 不展示 |
| A14 | 安装成功后同行主按钮变为「启用」，有 `role=status` 完整句 |
| A15 | `SessionDrawer` 无 MCP/Skill 入口（D10） |
| A16 | 启停无确认框；删除弹具名确认 |

---

## 11. 已拍板清单（原 Q1–Q6）

| # | 裁决 |
|---|---|
| Q1 | **内置种子 + 可选在线刷新**（local-first） |
| Q2 | **v1 不上** Ed25519；签名留 M5 |
| Q3 | **不允许**会话级自动同意安装 |
| Q4 | stdio 白名单 = **`npx` / `uvx` / `docker`**；其余走 `http_endpoint` |
| Q5 | **接受**修订：无角色/UGC 商店；策展目录可做 |
| Q6 | 首批策展维护于 **`resources/market/index.json`**，发版冻结 |
| D10 | 主聊天侧栏**不**钉 MCP/Skill；设置深链 |

---

## 12. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-12-02 | 初稿 |
| v1 | 2026-12-02 | 拍板 Q1–Q6；D9 本机合并展示；§6 wireframe |
| v1 | 2026-12-02 | UX 优化回写：§6.0 U1–U8；D10；折叠本机、一行一主按钮、装完就地启用 |
| v1 | 2026-12-02 | **实施**：`market/`、schema v27、种子 6 MCP+5 Skill、设置三页签、云端 `market_*` 工具 |
| v1 | 2026-12-03 | **策展扩充**：对照 GitHub MCP Registry / anthropics/skills / obra/superpowers，种子约 17 MCP + 20 Skill；安装对话框支持通用 `requiresUserFields`（含 `databaseUrl`） |
