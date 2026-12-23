# bonsai 逐页优化设计稿 · 总纲 v2

> 日期：2026-12-12 · 编排：UI 设计全栈专家团（逐页视觉 → 逐页体验 → 高保真 HTML 三阶段串行）
> 方法：竞品 9 张真实截图 + v1 三阶段方案 → 逐页视觉规范 → 逐页交互规范 → 单文件可交互设计稿。每个决策可追溯到竞品截图文件名、v1 文档章节或源码核验。
> 本轮交付是**设计稿**（`design/`），**未修改任何 `frontend/` 生产代码**。

---

## 0. 给决策者的一页纸

### 一句话结论

为当前产品 **9 个页面/浮层**产出了一套可交互高保真设计稿：**不换色系**，把 v1 已定的「暖纸 + 盆栽绿」从全局皮肤下沉为**每页可验证的状态语言**；对话页靠 PrivacyChip + 底部模型条、它页靠 4 极性×3 档 + 5 形态、记忆/设置/链路靠细线留白做减法——所有设计决策逐页对应一张竞品截图。

### 核心交付物

| 文件 | 内容 | 规模 |
|---|---|---|
| **`design/design-optimized.html`** | **可交互设计稿**：9 视图切换 + 520×560/420×480/深色三态 + 竞品对照 lightbox | 1933 行 / 148KB，单文件自包含无外部依赖 |
| [01-page-visual.md](./01-page-visual.md) | Phase 1 逐页视觉规范：9 页布局 ASCII 图 + 视觉规格 + 状态 + 竞品借鉴 + 现状vs提案 | 625 行 |
| [02-page-ux.md](./02-page-ux.md) | Phase 2 逐页体验规范：9 页交互流程 + IA 层级 + 无障碍验收 12 项 + 五态文案 + P0/P1 | 391 行 |
| [03-decisions.md](./03-decisions.md) | 主理人裁决 7 条（视觉 5 + 体验 2） | 裁决口径权威 |

### 九个视图一览（现状 → 提案）

| # | 视图 | 现状 | 提案核心 | 主要竞品参照 |
|---|---|---|---|---|
| 1 | 对话 `/` | ChatChrome 圆点 + 气泡 | PrivacyChip 四态 + 气泡四态 + 模型状态条 + 审批条 | `jan-offline-gdpr.webp`、`lm-studio-chat.png` |
| 2 | 它 `/face` | 跳设置 + 7 平铺胶囊 | **改真实页**：参数化脸 + 4 极性×3 档 + 5 形态时间线 + 人格卡 | `live2d-desktop-companion.jpg`、`local-waifu-companion.png` |
| 3 | 记忆 `/memory` | 跳设置 + 7 徽章 | **改真实页**：问过去搜索 + 徽章 7→4 + 卡片流 + 来源反查 | `rewind-memory-timeline.png` |
| 4 | 设置 `/settings` | 15 分区双栏 | 保留结构，四高频分区 token 化 + chips 横滚 + 依赖禁用 | `dsh-pet-settings.jpg`、`cherry-studio-workstation.png` |
| 5 | 链路 `/trace` | 已有 | 节点状态色统一 token（**去紫改墨**）+ 返回定位原消息 | `rewind-memory-timeline.png` |
| 6 | Onboarding | 7 步 / 源码 5 问 | **3 步**：年龄门 + 危机拦截 + 底线/偏好双输入 + 完成 | `jan-offline-gdpr.webp`、`dsh-pet-settings.jpg` |
| 7 | 云端授权 | 每会话弹一次 | L0/L1/L2（默认 L1、L2 二次确认）+ 可撤回 + 跨页常驻 PrivacyChip | `jan-offline-gdpr.webp` |
| 8 | 全局状态 | Toast/审批/MCP 各自实现 | 统一 token + focus 环 + 六态胶囊 + 忙碌延后 | `lm-studio-chat.png`、`cherry-studio-workstation.png` |
| 9 | 竞品对照 | 无 | 9 张截图 + 借鉴点/小窗适配/用于页面三列表格 + lightbox | 全部 9 张 |

### 主理人 7 条裁决（详见 [03-decisions.md](./03-decisions.md)）

1. `/face` `/memory` 完整实现为真实页；设计稿按 P0 首屏 / P1 下滚分层。
2. 「它」页表演脸用参数化 SVG，**仅设计稿预览**；生产头像 fatfish 位图不动。
3. `/trace` 计划节点去紫改墨色，不重开色系。
4. Onboarding 按 3 步，5 问合并为「底线 + 偏好」双输入（标提案；生产需与 Rust 题数对齐）。
5. 云端授权默认锁 L1 本次，L2 始终需二次确认。
6. Onboarding 合并口径：底线=q1+q2+q4，偏好=q3+q5。
7. 审批条 toast 态默认仅对话页 dock 实现，非聊天页不预留挂载点。

---

## 1. 设计稿验证结果（主理人独立复核）

| 验证项 | 方法 | 结果 |
|---|---|---|
| 文件与语法 | `wc -l` + `node --check` 抽取脚本 | ✅ 1933 行，JS 语法通过 |
| 9 张竞品图引用 | `grep` + `file` 逐一核验 | ✅ 9/9 存在且格式正确 |
| 首屏渲染 | Chrome headless 截图 | ✅ 暖纸底/绿胶囊/气泡四态/工具卡/Composer/模型条正确 |
| 「它」页渲染 | 切换默认面板后截图 | ✅ 参数化 SVG 脸 + 4×3 极性 + 时间线 + 人格卡完整（无裁切） |
| 竞品对照渲染 | 切换默认面板后截图 | ✅ 9 张截图真实加载，三列表格清晰 |
| 深色 `moss-ink` | 注入 `data-theme` 截图 | ✅ 暖墨绿黑底 + 亮叶绿气泡 + 深字按钮（非冷灰蓝） |
| 交互自检 | 工程师 Chrome headless 注入 84 条断言 | ✅ 82 通过，2 条为虚拟时间不推进 CSS transition 的测试假阴性（禁用 transition 后实测正确） |

> 说明：本机未安装 playwright-cli，改用 Chrome headless 直接截图 + 临时副本切换默认面板验证；图片为 `file://` 相对路径，直接在浏览器打开 `design/design-optimized.html` 即可（无需服务器）。

---

## 2. 从设计稿到生产（下一步，本轮未做）

| 里程碑 | 内容 | 依赖 | 风险 |
|---|---|---|---|
| M0 | token 三文件改默认 moss + 6 级字号 + PrivacyChip 语义色 | 无 | 低，独立可回滚（v1 已规划） |
| M1 | `/face` `/memory` 改真实页 + ChatChrome 全局化 + 4 项导航 | 无 | 中，需改路由与测试断言 |
| M2 | 云端授权状态机 + 撤回 | **需 Rust** `privacy_status` / event | 授权权威必须留 Rust |
| M3 | 表情脸参数化预览 + 成长 + 性能 + onboarding 3 步 | Rust 题数对齐（裁决 4/6） | 生产头像零回归；5 形态为提案、生产 4 阶 |

**生产口径提醒**（设计稿不等同于可直接上线代码）：
- 设计稿所有状态为前端模拟（发送回复、下载进度、审批倒计时），无真实后端。
- Onboarding 双输入是提案，生产前必须与 Rust 下发的 5 问字段对齐，不可照稿直接改。
- 链路计划节点去紫后，生产代码 `traceClasses.ts` 的蓝/紫硬编码需同步清理。
- L2 授权状态仅设计稿会话内保持，生产需持久化（且密钥留 Rust）。
- `src-tauri/src/dialogue/` 有会话开始前已存在的未提交改动，动 Rust 前先确认基线并跑 `pnpm check`。

---

## 3. 文档索引

| 文件 | 内容 |
|---|---|
| [01-page-visual.md](./01-page-visual.md) | 9 页视觉规格（布局/token/状态/竞品借鉴/现状vs提案） |
| [02-page-ux.md](./02-page-ux.md) | 9 页交互规范（流程/IA/低打扰/无障碍/五态文案/P0P1） |
| [03-decisions.md](./03-decisions.md) | 主理人 7 条裁决与全局约束 |
| `design/design-optimized.html` | 可交互高保真设计稿（本轮核心交付） |
| v1 方案 | [../v1/index.md](../v1/index.md) 竞品调研与三阶段总纲 |

> 上游文档：`../v1/01-competitor-brief.md`（含 9 张竞品截图与视觉参考章节）、`../v1/02-visual-direction.md`（token 权威）、`../v1/03-ux-spec.md`、`../v1/04-frontend-landing.md`。
