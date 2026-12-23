# bonsai 2026 重设计 · 总纲 v3

> 日期：2026-12-12 · 编排：UI 设计全栈专家团（`ui-bonsai-2026-76fc`）
> 方法：2026 设计趋势网络调研（编号 `[T#]` / `[A#]` / `[C#]`）→ Phase 1 视觉规范 → 主理人裁决 → Phase 2 体验与交互规范 → Phase 3 高保真 HTML → Ardot 画布，三阶段串行 + 画布并行。
> 基线：`design/design-optimized.html`（v2 暖米纸 + 盆栽绿）与 Ardot 画布 `757303094809637`。
> **本轮只产出设计稿与规范，未修改任何 `frontend/` 生产代码，也未改动 v2 两份 HTML 设计稿。**

---

## 0. 给决策者的一页纸

### 一句话结论

2026 的共识不是「更花的玻璃」，而是 **玻璃只属于功能层、内容层保持实体** + **近白结构底色** + **动效必须传达信息**。本轮把 v2 的「静态暖纸 + 细线卡片 + 静态毛玻璃」升级为 **Cloud Dancer 近白结构底 + bone 实体内容面 + 每屏唯一一层 Liquid Glass 功能层 + 同心/胶囊几何 + Bento 概览栅格 + 400–700ms 弹簧动效**，同时**不换品牌色系、不推翻 v2 的 7 条裁决、不改隐私语义**。

### 核心交付物

| 文件 / 资源 | 内容 | 规模 |
|---|---|---|
| **`design/design-2026.html`** | **可交互高保真设计稿**：9 视图 + 520×560 / 420×480 / 深色 mood mode + 四项系统降级演示条 + 趋势对照 Bento 证据卡与 lightbox | 1754 行 / 178KB，单文件自包含、无 CDN |
| [01-trend-brief.md](./01-trend-brief.md) | 2026 趋势情报简报：`[T1]`–`[T8]` / `[A1]`–`[A7]` / `[C1]` 证据编号与来源 URL | 135 行 |
| [02-visual-2026.md](./02-visual-2026.md) | Phase 1 视觉规范：token 权威块、Liquid Glass CSS 近似配方、9 页规格、Bento 栅格、动效、验收清单 | 797 行 |
| [03-ux-2026.md](./03-ux-2026.md) | Phase 2 交互规范：交互诊断 X1–X7、9 页流程表、动效时序、四项系统降级、AI 原生反馈、B1–B18 验收、R1–R11 风险 | 466 行 |
| [04-decisions.md](./04-decisions.md) | 主理人裁决 4 条（D-1~D-4）+ Phase 2 口径确认 3 条（Q-1~Q-3）+ 全局硬约束 7 条 | 33 行 |
| `assets/` | 4 张 Apple / macOS Tahoe 2026 真实截图（Control Center、Tinted 开关、玻璃 chrome、深色玻璃） | 4 图 / 约 1.4MB |
| Ardot 画布 | `bonsai 2026 重设计 · Liquid Glass 版`：3×3 网格 9 个 520×560 窗口 + 4 张截图上传 | https://ardot.tencent.com/file/757307792608062 |

### 八个维度：v2 → v3

| 维度 | v2 现状 | 2026 提案 | 依据 |
|---|---|---|---|
| 材质 | 毛玻璃仅浮层、静态 blur | **Liquid Glass 功能层**：透镜近似 + 亮上缘 + 暗下缘 + 随内容自适应 | `[T1][A1][A2]` |
| 底色 | 暖米纸 `#F5F2E9` | **Cloud Dancer `#F0EEE9`** 近白结构底，纸感降为细微数字肌理 | `[T2][C1]` |
| 几何 | 固定 6/8/12px 圆角 | **同心圆角 + 胶囊**（内半径 = 外半径 − inset） | `[A3][T1]` |
| 排版 | 6 级字号、中等字重 | 6 级保留，**20px 标题 700 真实字重、左对齐、负字距**，禁细字重 | `[A4][D-2]` |
| 信息架构 | 卡片流 | **Bento Grid** 概览栅格 + 趋势对照证据卡 | `[T3][D-3]` |
| 动效 | 几乎无 | **弹簧 400–700ms、单一动效时刻、materialize 而非 fade** | `[T4][A5]` |
| AI 反馈 | 无 | **diff-first / 置信可供性 / 优雅降级回手动** | `[T6][Q-2]` |
| 无障碍 | AA 对比度 + reduced-motion | 追加 **减少透明度 / 增加对比度 / Clear-Tinted 滑杆 / 减少动效** 四项降级 | `[A6][A7][T8]` |

### 主理人裁决（详见 [04-decisions.md](./04-decisions.md)）

| # | 裁决 |
|---|---|
| D-1 | 每屏**唯一**常驻玻璃层按 Phase 1 §7 逐页指定：对话页 = Composer 胶囊悬浮坞；其余页 = 吸顶玻璃功能条。每屏 `backdrop-filter` ≤1 |
| D-2 | 20px 标题上 **700 真实字重**、左对齐负字距；禁 Thin/Light/合成粗体；中文标题字距 0 |
| D-3 | 趋势对照页重排为 **Bento 证据卡 + `[T#]`/`[A#]` 编号列**，保留 4 张截图资产 |
| D-4 | 只做 **CSS 近似透镜**，不上 WebGL / SVG filter；文档与设计稿须诚实标注「非真折射」 |
| Q-1 | 零玻璃页（Onboarding / 趋势对照）的实体卡是**几何展开，非玻璃 materialize** |
| Q-2 | diff-first 差异卡是瞬时实体内容卡，不新增常驻玻璃 |
| Q-3 | 四项降级控件在**工作台演示条 + 设置·外观/系统分区**两处同步，共享同一状态 |

**全局硬约束**：v2 的 7 条裁决不变；隐私三态色值 `#4C8C2B` / `#B0782A` / `#8E8871` 与 PrivacyChip 常驻原样；只做设计稿；token 权威 = Phase 1 §3.9；可访问性四项降级不可协商；动效须遵守 `[A1][A5][T4]`；质量门诚实标注（设计稿阶段未跑 `pnpm check` / `tsc` / `test` / `lint`）。

---

## 1. 权威 token（Phase 1 §3.9 摘录）

```css
:root{
  --bg:#F0EEE9; --bg-sunk:#E2DED4; --card:#FAF8F3; --stage:#E7E3DA;
  --texture:rgba(60,50,30,.022);
  --glass-fill-regular:rgba(226,224,214,.72);
  --glass-fill-clear:rgba(240,238,233,.42);
  --glass-blur:blur(16px); --glass-saturate:saturate(180%);
  --glass-hi:#FFFFFF; --glass-edge:#7C7768;
  --glass-alpha:.72; --glass-lens:1;
  --ink:#2B2A22; --muted:#666252; --faint:#736D5D;
  --accent:#4C8C2B; --accent-ink:#3A6E21; --accent-solid:#407A26;
  --privacy-local:#4C8C2B; --privacy-cloud:#B0782A; --privacy-idle:#8E8871;
  --r-control:6px; --r-card:18px; --r-glass:20px; --r-window:20px;
  --win-w:520px; --win-h:560px; --pad-x:16px; --gap-grid:8px; --dock-h:44px;
}
:root[data-size="compact"]{ --win-w:420px; --win-h:480px; --pad-x:12px; --dock-h:40px; }
```

同心公式：`内半径 = 外半径 − inset`；胶囊半径 = 容器高度一半。允许半径集合 `{6,10,12,13,14,16,18,20,22}`。

### `[C1]` 近白画布与半透明白玻璃的张力

Cloud Dancer `#F0EEE9` 与半透明白玻璃对比不足。解法（Phase 1 §3.8）：bone/off-white 实体内容面 + **染色玻璃** `rgba(226,224,214,.72)` + 亮上缘/暗下缘双层边 + 玻璃与内容之间的净空带；绝不玻璃套玻璃。

---

## 2. 分层铁律（本轮最高优先级，不可协商）

1. 玻璃只属于**功能层**（控件 / 工具栏 / 标签栏 / 边栏 / Dock）；**内容层永远实体**（列表行、卡片、表格、文本容器）。
2. 小窗 520×560 **最多一层玻璃**；`.scroll` 内无玻璃；遮罩与 `::backdrop` 无 blur。
3. `regular` 变体用于含文字组件；`clear` 仅用于视觉丰富背景且需压暗层。
4. 状态一律「**颜色 + 形状 + 文字**」三通道，禁止仅靠颜色区分。
5. 每屏只保留**一个** 400–700ms 弹簧动效主角；stagger ≤4×60ms；`prefers-reduced-motion` 不可协商；不为阅读中文字加动效。
6. 四项系统降级必须能**亲手拨一遍**；Tinted ≥0.90 与「减少透明度 + 增加对比度」冲突时需自动收起并 `aria-disabled` + `aria-live` 播报原因。

---

## 3. 九个视图与每屏玻璃层

| # | 视图 | 唯一玻璃层（D-1 / Phase 1 §7） | 本轮 P0 变化 |
|---|---|---|---|
| 1 | 对话 `/` | Composer 胶囊悬浮坞 | 近白底 + bone 气泡 + 染色玻璃坞 + 单一动效时刻 |
| 2 | 它 `/face` | 吸顶玻璃功能条 | Bento 概览栅格 + 同心圆角 + 700 标题 |
| 3 | 记忆 `/memory` | 吸顶玻璃功能条 | Bento 卡片流 + diff-first 差异卡（Q-2） |
| 4 | 设置 `/settings` | 吸顶玻璃功能条 | 四项降级开关组落点（Q-3） |
| 5 | 链路 `/trace` | 吸顶玻璃功能条 | 几何/排版升级，去紫裁决不变 |
| 6 | Onboarding | **零玻璃** | 实体卡几何展开（Q-1）、3 步流程不变 |
| 7 | 云端授权 | 吸顶玻璃功能条 | L0/L1/L2 状态机不变、三通道表达 |
| 8 | 全局状态 | 吸顶玻璃功能条 | 六态胶囊 + 单一动效仲裁 |
| 9 | 趋势对照 | **零玻璃** | Bento 证据卡 + 编号列（D-3）+ 4 张截图 lightbox |

---

## 4. 验证状态

| 验证项 | 方法 | 结果 |
|---|---|---|
| 趋势简报来源 | 网络调研 + 来源 URL 逐条留档 | ✅ 8 条趋势 `[T1]`–`[T8]` + 7 条 Apple 属性 `[A1]`–`[A7]` |
| Phase 1 / Phase 2 规范归档 | `wc -l` + 章节核对 | ✅ 797 / 466 行，11 / 10 章齐全 |
| 4 张 Apple 截图资产 | `file` + 路径引用核对 | ✅ 4/4 存在且格式正确 |
| Ardot 画布 | `capture_layout(problemsOnly:true)` + 整体/逐窗截图 | ✅ 3×3 网格完整、无裁切无重叠；9 窗口 `cornerRadius` 统一 20px；4 张截图上传成功 |
| **`design/design-2026.html`** | 见 §4.1 主理人独立复核 | ✅ 1754 行 / 178KB，全部关键断言通过 |

### 4.1 Phase 3 交付核验（主理人独立复核，未采信工程师自检结论）

搭建独立 Chrome 158 headless + CDP 实例（`--no-sandbox --disable-gpu`，端口 9223）与独立断言脚本，重新验证：

| 验证项 | 结果 |
|---|---|
| 文件与语法 | ✅ 1754 行 / 178,158 字节；**0 处外部依赖**（无 `http(s)://` / `script src` / CDN）；抽取 1 个内联 script（37,733 字符）`node --check` 通过 |
| 玻璃分层铁律 | ✅ 全文件仅 `.lg[data-lens="1"]` 一条 CSS 规则带 `backdrop-filter`（含 `-webkit-` 共 2 条声明），另有 `@supports not` 降级；逐视图 computed-style 可见玻璃元素数：chat=1(`chatDock`)、face/memory/settings/trace=1(吸顶条)、cloud=1(`cloudModal`)、**onboarding/global/trend=0** |
| 9 视图与 tab | ✅ 9 panel / 9 window / 9 tab；逐视图切换 `.view-panel.active` 与 `aria-selected` 全部对应；窗口终态均 520×560 |
| 尺寸与深色 | ✅ `compact` → 420×480（`--win-w:420px`）；`moss-ink` → `--ink:#EEF1E7` / 玻璃 `rgba(36,43,33,.78)` |
| 四项降级与冲突 | ✅ Tinted 0.95 → `rt`/`hc` 均 `aria-disabled=true` + `aria-live`「已进到着色模式…」+ 两处冲突提示；回 0.55 后解除且两处滑杆值同步 0.55 |
| 截图资产 | ✅ 4/4 相对路径存在、格式正确，浏览器 `naturalWidth` 670 / 600 / 1560 / 522 全部加载 |
| 字号与 token | ✅ 6 级字号 `11·12·13·14·16·20px`；`--bg:#F0EEE9` / `--card:#FAF8F3` / 玻璃 `rgba(226,224,214,.72)` / `--r-window:20px`；隐私三态 `#4C8C2B`/`#B0782A`/`#8E8871` 原值 |
| 视觉截图 | ✅ 独立 CDP 截图复核 对话 / 它 / 记忆 / Onboarding / 趋势对照 / 深色 / 工作台 共 7 张，近白结构底 + bone 实体卡 + 单层染色玻璃 + Bento 栅格 + 700 字重标题均正确 |
| 窗口裁切排查 | ✅ 9 个窗口逐一检查 `.scroll`：`face`(613>516) / `memory`(551>467) / `settings`(585>435) / `trend`(488>419) / `chat`(554>488) 均为 `overflow-y:auto` **可滚动**，非硬裁切 |
| 运行时错误 | ✅ `ERRORS :: []`（无 exception / console error / Log error） |

**工程师自检与独立复核一致**。已知限制（诚实保留）：CSS 近似透镜非真折射；未跑 `pnpm check` / `tsc` / `lint`；headless 冻结 CSS transition 导致过渡中间帧未做视觉验收；`moment()` 为演示级单槽仲裁；状态为静态演示数据不落库；玻璃层文字未做逐像素对比度量化。另未验证真机 Safari/Firefox、`@property` 回退观感、真实系统 `prefers-reduced-motion`、屏幕阅读器实测、长挂钟计时与真机触控 morph。

> **质量门诚实标注**：本轮为方案与纯设计稿，未运行 `pnpm check` / `npx tsc --noEmit` / `npm run test` / `npm run lint`；未修改 `frontend/` 任何生产代码，因此上述质量门不适用。工作树中 `src-tauri/src/dialogue/` 存在他人未提交改动，与本轮无关。

---

## 5. 版本关系与约束边界

```
v1 竞品调研与方案（docs/zh/design-optimization/v1/）
        ↓ 9 张竞品截图 + 逐页规范
v2 逐页优化设计稿（v2-page-mockups/ + design/design-optimized.html + Ardot 757303094809637）
        ↓ 2026 趋势调研（不改 IA、不改隐私语义、不换色系）
v3 2026 重设计（本目录 + design/design-2026.html + Ardot 757307792608062）
```

- **不改**：`frontend/` 生产代码、`design/ui-mockup.html`、`design/design-optimized.html`、v1/v2 已归档文档。
- **保留**：v2 的 7 条裁决、chat-first 无功能侧栏、PrivacyChip 与隐私三态、云端 L0/L1/L2 状态机、Onboarding 3 步。
- **诚实标注**：CSS 近似透镜**不是真折射**；所有状态为前端模拟、无后端；L2 授权不持久化；四项降级为设计稿演示控件。
- **待产品裁决（沿用 v1/v2 未决项）**：C3 品牌叙事（bonsai vs 大肥鱼 vs 盆栽）、R1 授权持久化口径、R5 onboarding 题数权威在 Rust、R8 约 50 处 `text-[Npx]` 硬编码清扫。

---

## 6. 落地路径建议（超出本轮范围，供后续排期）

| 阶段 | 动作 | 前置 |
|---|---|---|
| M0 | 只改 `theme.ts` / `tailwind.config.ts` / `base.css` 三处 token 入口，替换 Cloud Dancer 与玻璃变量 | 需先裁决深色 mood mode 是否进生产 |
| M1 | 对话页 Composer 玻璃坞：单层 `backdrop-filter` + 同心胶囊 + 亮上缘/暗下缘 | 需 `backend-filter` 性能实测（Tauri WebView） |
| M2 | 四项系统降级接系统偏好 + 设置分区，跑可访问性验收 B1–B18 | 需 Rust 侧读取系统偏好 |
| M3 | 弹簧动效与单一动效时刻仲裁；`prefers-reduced-motion` 全覆盖 | 需与 `AGENTS.md` §11 耗时任务异步约束对齐 |

每阶段过 `npx tsc --noEmit` / `npm run test` / `npm run lint` 门槛；涉及 Rust 再跑 `pnpm check`。
