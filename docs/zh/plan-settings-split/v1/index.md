# plan-settings-split v1 — 设置双栏（WorkBuddy 式 L2 + 右栏 L3）

| 文档信息 | 内容 |
|---|---|
| 版本 | **v1** |
| 日期 | 2026-12-10 |
| 状态 | **已实施**（M0–M4 壳与挂载；设置内搜索未做） |
| 上游 | [`plan-chat-first-ui/v2`](../../plan-chat-first-ui/v2/index.md)（索引钻取）；设计稿 [`design/settings-split-wireframe.html`](../../../../design/settings-split-wireframe.html) |
| 一句话 | 设置改为左栏扁平二级（约 14 项）+ 右栏页内三级 Segment；`/settings` 默认进形象 |

---

## 0. 结论

覆盖 chat-first v2「设置只用索引钻取」的**呈现**裁决（能力权威仍在原卡片 / 工具，不平行实现）：

1. 宽屏：左导航 + 右内容；窄屏：顶栏二级 chips + 右栏三级 Segment  
2. URL：`/settings?section=<L2>&tab=<L3>`；无参默认 `presence` / `look`  
3. 主题迁到 **系统 · 外观**；旧 `access` / `ops` 兼容落到 `policy` / `about`  
4. 动效：L2 侧栏 marker 滑动 + 内容 6px/220ms 入场；L3 仅 pill 滑动（`prefers-reduced-motion` 关位移）  
5. 设置内搜索：**不做**（可选另 PR）

---

## 1. IA（权威）

| 分组 | 二级 `section` | 三级 `tab`（默认标 *） |
|---|---|---|
| 我与它 | `presence` | `look`* · `skin` |
| | `persona` | `rules`* · `bond` · `portrait` |
| | `memory` | `browse`* · `maintain` |
| 智能 | `model` | `local`* · `pull` · `cloud` |
| | `skill` | `installed`* · `catalog` · `inbox` |
| | `mcp` | `installed`* · `catalog` · `logs` |
| 权限与安全 | `policy` | `tiers`* · `ask` |
| | `connectors` | `calendar`* · `mail` · `files` · `web` |
| | `sense` | `perception`* · `boundary` · `plan` |
| | `audit` | `timeline`* |
| 系统 | `appearance` | `theme`* |
| | `data` | `portability`* |
| | `runtime` | `jobs`* · `loops` |
| | `diagnostics` | `status`* · `logs` |
| | `about` | `update`* |

挂载表以线框与 `SettingsSectionView` 为准；人格页**不再**挂第二舞台（舞台仅 `presence/look`）。

---

## 2. 兼容

| 旧 | 新 |
|---|---|
| `/settings` 索引 | `presence` + `look` |
| `access` | `policy` + `tiers` |
| `ops` | `about` + `update` |
| `catalog=1`（mcp/skill） | `tab=catalog` |
| `/face` `/memory` `/tools` | `presence` / `memory` / `policy` |

---

## 3. 里程碑

| | 内容 |
|---|---|
| **M0** | 本文档；元数据；`SettingsWorkspace` 双栏 + 兼容 redirect |
| **M1** | 我与它 + 外观拆分；去人格大舞台 |
| **M2** | model / skill / mcp 按 tab 单挂 |
| **M3** | policy / connectors / sense / audit |
| **M4** | data / runtime / diagnostics / about；质量门 |

---

## 4. 非目标

独立设置 OS 窗、账号套餐、左栏四级树、设置内全文搜索（本期）。
