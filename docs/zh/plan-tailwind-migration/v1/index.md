# 方案：前端语义 CSS → Tailwind 迁移动作

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-04（初稿）；状态回填 2026-12-08 |
| 状态 | **域迁移完成**。M0–M4 与 M5 删域 CSS 已落地；残余 `base.css` token / reset / `.md` 高亮白名单，**preflight 仍关**。未做全 tab 截图签收 |
| 上游 | [`ui-design-system/v1`](../../../ui-design-system/v1/index.md)；[`AGENTS.md`](../../../../AGENTS.md) 前端样式条款；[`spec-m0a-nextjs-migration`](../../specs/ui-panel/spec-m0a-nextjs-migration.md) §6（历史意图：组件改 Tailwind）；[`plan-line-budget-split/v1`](../../plan-line-budget-split/v1/index.md) D5（当时刻意不借机迁 Tailwind） |
| 一句话 | **已有 Tailwind 脚手架，缺的是把 ~6.8k 行语义 CSS 按域分期换成工具类；保留 CSS 变量为唯一主题权威，不改视觉、不借机重设计** |

---

## 0. 结论

当前前端**已经装好** Tailwind 3.4 + PostCSS + `tailwind.config.ts` token 桥，但实际渲染路径仍几乎全靠语义 class（`.ui-btn` / `.settings-panel` / `.bubble` …）。`components.json` 指向 shadcn，但 `components/ui/*` 仍是「语义 CSS 外壳 + React 封装」，不是 Tailwind 实现。

本方案目标：**把样式权威从「按域 CSS 文件」迁到「TSX 上的 Tailwind 工具类 + 语义 token」**，验收标准为**迁移前后截图无肉眼差异**，并逐步删掉可替换的语义 CSS。

### 关键取舍

| # | 裁决 | 理由 |
|---|---|---|
| D1 | **不重设计**；数值对齐现有 token / 截图 | AGENTS §6；Companion Garden 已定稿 |
| D2 | **`:root` CSS 变量仍是主题唯一权威**；`tailwind.config.ts` 只映射，不另起色板 | 对齐 design system + presence 主题包；换肤只改变量 |
| D3 | **分期按域迁**；每期可独立合入、可回滚；禁止「一整 PR 全站换皮」 | 风险面大；chat/face 视觉敏感 |
| D4 | **允许残留少量 CSS**：动画 keyframes、复杂伪元素、markdown/prose、3D/face 舞台、无法用工具类表达的状态机 | 强行工具类化会更难读、更易回归 |
| D5 | **先迁 `components/ui/*` + 设置壳**，再迁业务面板，最后 chat / face | 基础层复用面最大，chat 回归成本最高 |
| D6 | **本轮不默认引入 `clsx` / `tailwind-merge`**；继续用现有 `cn`；若 class 冲突变多再单独立项 | AGENTS §6 禁止擅自加依赖 |
| D7 | **`corePlugins.preflight` 暂保持 `false`**；待语义 reset（`base.css`）被工具类/全局层消化后再评估开启 | 开 preflight 会瞬时打穿现有按钮/列表/表单 |
| D8 | **spacing 命名冲突必须先解**：config 里 `spacing.1..6` 覆盖了 Tailwind 默认尺，迁移期易写出「以为是 4px 实际是别的」 | 见 §2.1；开工前先定命名 |

### 非目标

- 不换视觉方向、不引入紫粉 SaaS / 仪表盘皮肤
- 不一次性重装整套 shadcn 组件替换业务 UI
- 不把主题逻辑搬进 JS；不把 token 复制成第二份硬编码色值
- 不借机做响应式大改版（仅修迁移引入的明显断版）

---

## 1. 现状盘点（2026-12-04 实测）

> 开工快照。现行状态以文首与 §8 为准：域 CSS 已删，只剩 `base.css` + `globals.css`。

### 1.1 已就绪

| 项 | 位置 | 说明 |
|---|---|---|
| 依赖 | `frontend/package.json` | `tailwindcss@3.4.17`、`postcss`、`autoprefixer` |
| 配置 | `frontend/tailwind.config.ts` | content=`./src/**/*.{ts,tsx}`；颜色/圆角/阴影/字号/间距映射 CSS 变量；**preflight: false** |
| 入口 | `frontend/src/app/globals.css` | 先 `@import` 语义 CSS，再 `@tailwind base/components/utilities` |
| 工具 | `frontend/src/lib/cn.ts` | 轻量拼接，无 merge |
| 设计权威 | `docs/ui-design-system/v1` | Companion Garden；语义 token 已与 `:root` 对齐 |
| UI 层目录 | `frontend/src/components/ui/*` | Button/Card/Badge/… 共 12 个，**class 仍指向 `.ui-*` CSS** |

### 1.2 仍占主导的语义 CSS（约 6811 行）

| 行数 | 文件 | 域 |
|---|---|---|
| 1060 | `styles/settings.css` | 设置 |
| 785 | `styles/chat/composer.css` | 聊天输入 |
| 783 | `styles/tools.css` | 工具卡 |
| 595 | `styles/trace.css` | 追踪 |
| 523 | `styles/face.css` | 表情/舞台 |
| 429 | `styles/ui.css` | 基础控件 |
| 417 | `styles/sidebar.css` | 侧栏（部分遗留） |
| 413 | `styles/chat/bubble.css` | 气泡 |
| 411 | `styles/chat/session-drawer.css` | 会话抽屉 |
| 384 | `styles/base.css` | 变量 / reset / 壳 |
| 327 | `styles/memory.css` | 记忆 |
| 其余 | onboarding / empty / model-chip / presence / shell / globals 内 agent-* | |

组件侧：约 **127** 个 TSX 中，**~55** 个明显挂语义 class；真正吃 Tailwind 工具类的面积极少（抽样可见零星 `m-0` / `truncate`）。

### 1.3 核心矛盾

1. **双轨样式**：新面板偶尔混一点 utility，旧面板全靠 CSS；同一视觉用两套写法。
2. **基础层名不副实**：`components/ui` + `components.json` 暗示 Tailwind/shadcn，实现却是语义 CSS。
3. **spacing 覆盖**：`theme.extend.spacing[1..6] = var(--space-*)` 会遮蔽 Tailwind 默认 `1=0.25rem` 尺，迁移时极易踩坑。

---

## 2. 目标架构

```
:root / [data-theme]     ← 唯一主题权威（颜色、半径、阴影、字号、space token）
        ↓
tailwind.config.ts       ← 映射为 bg-bg / text-ink / rounded-lg / shadow-2 / text-sm …
        ↓
TSX className + cn()     ← 布局、间距、颜色、状态变体的主路径
        ↓
globals.css（变瘦）       ← 仅保留：变量、窗口级约束、keyframes、prose/face 等难迁移块
```

### 2.1 Token / 间距命名（开工前必选其一）

| 方案 | 做法 | 取舍 |
|---|---|---|
| **A（推荐）** | 语义尺改名：`space` → `s1..s6`（或 `gap-s1`），**恢复** Tailwind 默认 `p-1`/`p-2`… | 迁移期可读；与社区/ shadcn 示例兼容 |
| B | 保留覆盖 `1..6`，文档强制只用语义名、禁止裸 `p-1` | 少改 config，但新人必踩坑 |
| C | 同时暴露两套（默认尺 + `s*`） | 最灵活，最易混用 |

**本草案默认选 A**；若反对，合入前改 D8。

颜色继续用语义名：`bg-bg`、`bg-card`、`text-ink`、`text-muted`、`border-line`、`bg-accent-wash` 等（已在 config）。

### 2.2 残留 CSS 白名单（D4）

允许长期留在 CSS 的类别：

- `@keyframes` / 复杂 transition 时序（spinner、presence、face）
- `:has()` / 多级结构选择器且无障碍语义绑定的（如 `[data-access=…]` 徽标可逐步工具类化，复杂者可留）
- markdown / `react-markdown` 生成 DOM 的 prose 规则
- 3D/canvas 舞台尺寸与指针事件（`face.css` 舞台段）
- 窗口级：`body { overflow:hidden; user-select:none }` 等

其余「纯布局 + 颜色 + 间距 + 圆角」**MUST** 迁到 className。

### 2.3 组件约定（对齐 AGENTS）

- 样式走 Tailwind；禁止无必要 inline `style`（动态值除外并注释）
- 禁止新建零散 CSS 文件；新增样式优先工具类；确需 CSS 的进既有域文件或 `globals` 白名单区
- 重复 JSX/class 块 >10 行抽组件或 `cva`-风格常量（**不**默认加 `class-variance-authority` 依赖；用本地 `Record` / 函数即可，见现有 Button 变体表）
- class 顺序 SHOULD：布局 → 尺寸 → 间距 → 文字 → 视觉 → 交互

---

## 3. 分期（里程碑）

每期完成标准：**该域语义 CSS 行数下降可测** + **关键截图无肉眼差异** + `cd frontend && npx tsc --noEmit` + `npm run test` + 改组件时 `npm run lint`。

### M0 — 地基（小 PR，先合）

1. 敲定 D8 间距命名（默认 A），改 `tailwind.config.ts`，同步 design system 一句说明。
2. 在 `globals.css` / `base.css` 顶部写清「迁移期双轨」注释与白名单指针。
3. 补最小约定测试或 lint 备注：新 UI 文件禁止新增大块语义 class（人工 PR 检查即可；不强制上自定义 eslint 规则本轮）。
4. 列出每域「入口组件 ↔ CSS 文件」对照表（本文件 §4），作为删 CSS 的勾选单。

**验收**：config 变更不破坏现有页（因几乎无人用 `p-1` 当 Tailwind）；文档与索引挂上。

### M1 — 基础层 `components/ui/*`

目标文件：`Button` `Card` `CardHead` `Badge` `Input` `Textarea` `Field` `Select` `Dialog` `InlineAlert` `StatePanel` `Toggle`。

- 把 `.ui-btn*` / `.ui-card*` 等实现改为 Tailwind class（变体表留在 TS）。
- 从 `ui.css` 删除已迁移选择器；确认无残留引用（`rg`）。
- 保持对外 API（variant/size props）不变。

**验收**：设置页 / 对话里所有 Button/Card 视觉对齐；`ui.css` 显著缩水。

### M2 — 设置壳 + Agent / Memory 管理面

- `SettingsShell` / 设置分区卡 / agent 段头 / audit 筛选等（`settings.css`、`globals.css` 内 `.agent-*`、`memory.css`）。
- 优先「壳 + 列表行 + 筛选条」；业务表单字段吃 M1 控件。

**验收**：`/settings/**`、记忆页、MCP/Skill/审计截图对齐；对应 CSS 可删段。

### M3 — Tools / Trace / Onboarding

- `tools.css`、`trace.css`、`onboarding.css`。
- Trace 徽章 / 时间线允许少量 data-attr CSS 暂留。

**验收**：工具卡、`/trace`、onboarding 流程视觉对齐。

### M4 — Chat（最高风险，单独排期）

顺序建议：`shell` → `empty` / `presence` / `model-chip` → `session-drawer` → `bubble` → `composer`。

- Composer 交互态（focus、drag、disabled、IME）回归必测。
- Bubble markdown 段：工具类管外壳，prose 可留 CSS。

**验收**：空态、收发、流式、工具卡内嵌、会话抽屉、统计条；`chat/**/*.css` 仅留白名单。

### M5 — Face / Sidebar 遗留 + 收尾

- `face.css` 能迁的布局迁走；舞台/动画白名单保留。
- `sidebar.css` 若 chat-first 后已死码，直接删除而非迁移。
- 评估开启 preflight：若 `base.css` reset 已可被 `@tailwind base` + 少量 globals 替代，则开 preflight 并删手写 `* { margin:0… }`；否则保持 false 并记遗留。
- `globals.css` 只剩 import 白名单 + `@tailwind`；语义 CSS 总量目标 **≤ ~1.5k 行**（量级，非硬 KPI）。

**验收**：全 tab 截图；死 CSS 清零；文档状态改为已实施。

---

## 4. 域对照表（删 CSS 勾选用）

| CSS | 主消费方（起点） | 里程碑 |
|---|---|---|
| `styles/ui.css` | `components/ui/*` | M1 |
| `styles/base.css`（壳/tabs/toast/dialog 段） | `AppShell`、布局、toast | M1–M2；变量段永留 |
| `styles/settings.css` | `settings/*`、`SettingsShell` | M2 |
| `globals.css` `.agent-*` | `components/agent/*` | M2 |
| `styles/memory.css` | 记忆页组件 | M2 |
| `styles/tools.css` | `components/tools/*` | M3 |
| `styles/trace.css` | `components/trace/*` | M3 |
| `styles/onboarding.css` | `OnboardingFlow` | M3 |
| `styles/chat/*` | `components/chat/*` | M4 |
| `styles/face.css` | `components/face/*` | M5 |
| `styles/sidebar.css` | 确认死码后删除 | M5 |

---

## 5. 单期作业模板（每个 PR）

1. **只改一个域**（或 ui 基础层），禁止顺手重构逻辑。
2. 迁移前对关键路由截图（桌面宽 + 窄宽各一）。
3. TSX 改 className；`rg` 确认旧 class 无引用后删 CSS。
4. 跑：`cd frontend && npx tsc --noEmit && npm run test`；（改组件）`npm run lint`。
5. PR 说明：攻击面无变化（纯样式）；列出删除的选择器与未迁白名单。
6. 视觉：截图对比；失败则修工具类数值，不回退「再加一套平行 CSS」。

---

## 6. 风险与缓解

| 风险 | 缓解 |
|---|---|
| spacing 覆盖导致间距错乱 | M0 先做命名 A；迁移用语义 token 或默认尺，禁止混用未文档化的裸数字 |
| 开 preflight 打碎表单/按钮 | M5 再评估；此前 false |
| Chat composer 回归 | M4 单独 PR + 真机输入/IME/发送 |
| class 字符串膨胀难读 | 变体表留在组件内；重复块抽子组件（AGENTS 前端 §1） |
| 双轨长期并存 | 每期必须删对应 CSS，禁止「只加 Tailwind 不删旧」 |

---

## 7. 建议开工顺序

1. 确认本草案 **D1–D8**（尤其 D8 间距方案 A）。
2. 合入 **M0**。
3. 连续 **M1 → M2**（收益高、风险中）。
4. **M3** 穿插。
5. **M4/M5** 单独窗口做，避免与功能大 PR 交织。

---

## 8. 实施进度（2026-12-08 回填）

| 里程碑 | 状态 | 备注 |
|---|---|---|
| M0 地基 | **完成** | spacing → `s1–s6`；globals/base/design-system 约定 |
| M1 `components/ui/*` | **完成** | Button/Card/Badge/Input/Textarea/Select/StatePanel/Field/Toggle/Dialog/CardHead/InlineAlert → Tailwind；`ui.css` 已不在树 |
| M2 Settings/Agent/Memory | **完成** | 设置主体、记忆页、agent chrome 已迁；`settings.css` / `memory.css` 已不在树 |
| M3 Tools/Trace/Onboarding | **完成** | 工具页、链路页、onboarding 已迁；对应 CSS 已不在树 |
| M4 Chat | **完成** | shell / empty / 抽屉 / 气泡 / Composer / 产物预览已迁；`chat/**/*.css` 已不在树。`.md` 高亮留在 `base.css` 白名单 |
| M5 收尾 | **残余** | `face.css` 已删。语义 CSS 约 113 行（`base.css` 102 + `globals.css` 11），低于 ≤1.5k。**preflight 仍 `false`**（reset 留在 `base.css`，避免打穿）。全 tab 截图未签收 |

## 9. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-12-04 | 初稿：现状盘点、D1–D8、M0–M5、域对照与非目标 |
| v1.1 | 2026-12-04 | 开工：M0/M1 落地；M2/M3 部分；进度表 |
| v1.2 | 2026-12-08 | 状态回填：域 CSS 已迁完；残余 token/reset/高亮白名单；preflight 仍关；未做全 tab 截图签收 |
