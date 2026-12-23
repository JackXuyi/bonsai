# bonsai 设计优化 · 前端落地与性能方案 · Phase 3

> 产出：前端工程师（frontend-engineer） · 日期：2026-12-12
> 输入：`phase1-visual.md`（Phase 1）/ `phase2-ux.md`（Phase 2）/ `competitor-brief.md` / `AGENTS.md` / 真实前端代码（路径见证据标记）
> 约束：**只写本文档，不修改任何项目源文件**；结论先行、表格优先；每个决策可追溯到 Phase 1/2 章节或真实代码行号；本阶段为方案设计，不实施。

**证据标记**：`[P1§#]`=Phase 1 章节｜`[P2§#]`=Phase 2 章节｜`[F:路径:L##]`=真实前端代码行号｜`[A:§]`=AGENTS.md 条款｜`[I#]`=竞品洞察编号｜`[E]`=伦理边界｜`[B:L##]`=`base.css` 行号｜`[T:L##]`=`tailwind.config.ts` 行号｜`[TH:L##]`=`theme.ts` 行号。

---

## 0. 结论先行

**一句话核心结论**：Phase 1/2 的 P0 建议**大部分可低成本落地**（token 层几乎零业务改动），但有 **3 个真实代码冲突必须先裁决**：①ChatChrome 只在对话页挂载、`[P2§2.1]` 的「全局一级导航条」无处安放；②真实脸是 **`fatfish` 位图帧/皮肤**，不是 `[P1§7.2]` 假设的内联盆栽 SVG，且成长只有 **4 阶（0–3）**；③云端授权级别是** Rust 侧权威**，前端 store 只能做 UX 缓存。按 M0→M3 四步推进可在不推翻 chat-first、不触碰 Rust 热路径的前提下交付核心收益。

### 最高优先级判定

| # | 判定 | 依据 | 落地动作 |
|---|---|---|---|
| 1 | **token 层是零风险快赢**：`applyTheme()` 把 `ThemeDef.vars` 全量注入 root inline style，新增 token 只需改 3 个文件即可全局生效 | [F:theme.ts:L161-174] [F:tailwind.config.ts:L12-62] [P1§3.5] | M0 先做，独立可回滚 |
| 2 | **一级导航必须先解决「挂在哪」**：ChatChrome 仅在 `ChatPane` 内渲染，不是全局壳组件 | [F:ChatChrome.tsx:L16] [F:ChatPane.tsx:L11,L288] [F:AppShell.tsx:L51-61] [P2§6.1] | 把 ChatChrome 提升到 AppShell 作全局栏（§1 阻塞点 B1） |
| 3 | **表情 schema 只能「前端消费 + Rust 产出」**：主模型不硬输出严格 JSON；受限解码归属引擎侧 | [P1§7.1] [E] [A:模型调用约束§4] [F:useChat.ts:L4-9] | 前端先做参数化消费组件 + 7 态兜底映射，受限解码列为未决项 R2 |

### 落地总览（可行性速览，详见 §1）

| 阶段 | P0/P1 建议数 | 高可行 | 中可行 | 需产品/Rust 决策 |
|---|---|---|---|---|
| Phase 1（视觉） | 13 条（P0 4 / P1 5 / P2 4） | 9 | 3 | 1（表情脸资产） |
| Phase 2（体验） | 12 条（P0 4 / P1 4 / P2 4） | 5 | 5 | 2（导航挂载点、授权权威） |

---

## 1. 落地可行性评估

### 1.1 逐条评估表（P0 全量 + 与前端强相关的 P1）

| 建议 | 涉及文件 | 现有可复用 | 改动类型 | 风险 | 可行性 |
|---|---|---|---|---|---|
| 默认主题 `whale→moss`，新增暖调深色 `moss-ink` [P1§8-P0][TH:L13,L67-89] | `lib/theme.ts`、`tailwind.config.ts`、`app/styles/base.css` | `THEMES[]` 结构与 `applyTheme()` 注入机制 [F:theme.ts:L15-142,L161-174] | 配置 | 用户已存 `ink` 主题需兼容；`theme-ink` Tailwind variant 只匹配 `data-theme="ink"` [T:L124-127] | **高**（保留 id `ink` 只换 vars，见 R9） |
| 描边统一 `#d4ccb8`、字号收敛 6 级 [P1§8-P0][B:L19-20,L44-48] | `base.css`、`tailwind.config.ts` | `--line` 在 base 已是 `#d4ccb8`，但 `moss.vars` 覆盖回 `#e3ddcb` [TH:L55] | 配置 | 约 50 处硬编码 `text-[Npx]`（`11.5/13/10.5/12/12.5/…`）不受 token 影响，见 R8 | **高**（token）+ **中**（全量收敛） |
| `PrivacyChip` 替换页头圆点，云端常驻陶土 + 一键回本地 [P1§8-P0][P2§8-P0] | 新建 `components/privacy/*`、`lib/stores/usePrivacyStore.ts`；改 `ChatChrome` | `ui/Button.tsx`、`ui/Dialog.tsx`、`cn()`、`toast()` [F:uiStore.ts:L140-143] | 新组件 + 状态 | 授权级别权威在 Rust；前端持久化只能当缓存，见 R1 | **中** |
| 所有交互补 `:focus-visible` + 图标 `aria-label` [P1§8-P0][P2§8-P0] | `chromeClasses.ts`、`Composer.tsx`、`OnboardingFlow.tsx` 等 | 现有 `chromeIconBtn` 已含 focus/shadow-focus/motion-reduce [F:chromeClasses.ts:L47-48]；`obBtn` 同 [F:OnboardingFlow.tsx:L24-25] | 配置 + 小改 | 无硬阻塞；新增组件须自带 | **高** |
| 一级导航 4 项、人格/记忆提为真实页 [P2§8-P0][P2§2.1] | `AppShell.tsx`、`ChatChrome.tsx`、新建 `PrimaryNav.tsx`、`app/face|memory/page.tsx` | `SettingsRedirect` [F:L15-21]、内存页 6 个组件、`VirtualList` | 新组件 + 改路由 + 改壳 | **阻塞 B1**：ChatChrome 非全局；须提升挂载点并更新 `ChatChrome.test.tsx:L42-46` | **中** |
| 云端授权分级 L0/L1/L2 + 静默期/忙碌延后 [P2§8-P0][P2§3.2,§3.3] | 新建 `usePrivacyStore.ts`、`useAgentStore.ts`；改 `CloudOptinModal.tsx` | `cloudOptinAcked` [F:uiStore.ts:L33-34,L80,L98]、`ProactiveFrequencyCard` [P2§3.3] | 状态 + 新组件 | **阻塞 B3**；需 Rust 命令/事件，见 R1 | **中** |
| Onboarding 7→3 步 + 气泡补问 [P2§8-P1][P2§3.1] | `OnboardingFlow.tsx`（328 行，改后仍 <700） | 状态机 `age/minor/crisis/question/done`、硬门槛、`collectedRef` [F:L14,L52-73,L109-156] | 小改 + 状态 | Rust `onboarding_status` 下发 5 题，前端 slice 会与权威不一致，见 R5 | **中** |
| Agent 六态状态机 + 侧栏一句话 [P2§8-P1][P2§4.1] | 新建 `useAgentStore.ts`、`lib/agentFace.ts` | `useChat` 事件流 [F:useChat.ts:L4-9,L33]、`InlineApprovalBar`、`frames.ts:MOODS` | 新 store + 改接线 | 现有 `chatBusy` 是 ChatPane 局部态，须改为 selector 派生，勿复制 | **中** |
| 表情 4 对极性×3 档 + 成长 5 形态绑 SVG [P1§8-P1][P1§7] | 新建 `ParametricFace.tsx`、`lib/emotionMap.ts` | 设计稿 SVG、现有 `FACE_STATES` 7 态、`stagePreview` [F:uiStore.ts:L32] | 新组件 | **阻塞 B2**：真实脸是 fatfish 位图帧、成长仅 4 阶，见 R3 | **低**（原样）/ **高**（预览态新增） |
| 陪伴态/表演态双模式、忙碌延后、气泡内收 [P1§8-P1][P2§8-P0] | `useAgentStore.ts`、`PokeFace.tsx` | `PokeFace` 已支持 `stateOverride` [F:L19-28]；`ProactiveShutUp.tsx`、`ReminderBubble.tsx` 已存在 | 状态 + 小改 | 无 | **高** |
| 浮层毛玻璃 + `@supports` 回退 [P1§8-P2] | `theme.ts`、`tailwind.config.ts`（plugin `addUtilities`） | `nativeDialog` 已用 `backdrop:` [F:chromeClasses.ts:L27-28] | 配置 | WKWebView 合成层开销，见 §6.4 | **高** |
| 徽章 7→4、长 hint 收 ⓘ、工具卡折叠 [P1§8-P2][P2§8-P2] | `components/memory/CountBadges.tsx`、`agent/*` | 现有 `CapabilitySection` 已有 `FOLD_*` 折叠范式 [F:CapabilitySection.tsx:L22-23] | 小改 | 无 | **高** |
| 日志 10s 轮询随休眠暂停 [P2§5.2] | `hooks/useLogsPolling.ts` | **已实现** `visibilityState` 守卫 + unmount 清理 [F:L39-53] | 小改 | 只需追加 `dormant` 条件 | **高** |
| 桌面宠物窗口级贴边/托盘/多窗口 [P2§8-P2] | `src-tauri/**` + 前端气泡定位 | 前端只发意图 | 新能力 | **无法从前端证实**，本期非 MUST [P2§5.2-L186]，见 R6 | **低**（本期不做） |

### 1.2 技术阻塞点与设计稿—代码关键冲突

| ID | 冲突 | 证据 | 影响面 | 建议裁决 |
|---|---|---|---|---|
| **B1** | 项目要求「并入 ChatChrome 顶栏 + 全局一级导航」，但 **ChatChrome 只挂在 ChatPane 内** | [F:ChatChrome.tsx:L16] [F:ChatPane.tsx:L11,L288]；AppShell 只挂 Onboarding/Toast/两个 dialog [F:AppShell.tsx:L51-61]；`[P2§6.1]` 要求全局 Tab 顺序 | 若直接加组件，`/face` `/memory` `/settings` 顶部没有导航，方案 A 失败 | **把 ChatChrome 提升为 AppShell 的全局栏**，`ChatPane` 移除该行；ChatChrome 内按 `usePathname()` 条件渲染「会话/产物/会话标题」，其余页只显示导航 + PrivacyChip。代价：`ChatChrome.test.tsx:L42-46` 断言 `.chat-chrome-end` 恰 2 子元素，须同步更新（**不是弱化测试**） |
| **B2** | Phase 1 假设「内联 SVG 盆栽脸、5 形态 S0–S4」，真实是 **fatfish 位图皮肤/烘焙帧 + 4 阶成长（0–3）** | `DEFAULT_SKIN="fatfish"`、`bonsai` 已列为 removed→回落 [F:face/skins.tsx:L22,L26-30]；`FaceBitmap` 吃 `ensureBakeFrames` 的 dataURL [F:face/model3d/FaceBitmap.tsx:L8-9,L18-28]；`STAGE_CAPTIONS`/`STAGE_LAYOUT` 仅 0–3 [F:face/frames.ts:L37-49]；设计稿 SVG 在 `design/ui-mockup.html:L228-238` | `[P1§7.2]` 的 5 参数改属性**无法直接套在 `<img>` 上**；`[P1§7.3]` 5 形态与真实 4 阶不一致 | **双轨**：生产头像保留 `PokeFace`/`FaceBitmap`（不重写，零回归）；参数化 SVG 仅作「它」页 150px 表演态预览（M3），并做 `FACE_STATES`→极性兜底映射。S4=休眠改由 `growth.dormant` 表达，不新增 stage，见 R3 |
| **B3** | 授权级别是**全局权威状态**，须留 Rust；前端 zustand 只做 UX | [A:§1] 密钥/token/全局权威状态 MUST 留 Rust；现状 `cloudOptinAcked` 是内存 boolean、每会话一次 [F:uiStore.ts:L33-34,L80,L98]；`CloudOptinModal` 只有「还是本地/我知道了，切」两档 [F:L15-49] | 只改前端无法做到「L2 持久 + 可撤回 + 可验证」 | 前端定义 `usePrivacyStore` 作为**镜像**，新增 `privacy_status` command + `privacy:changed` event 由 Rust 权威下发；`cloudOptinAcked` 保留字段兼容但**不映射为 L2**，见 R1 |

> 其余对照：`[P2§2.3]` 已明确「不新建 76px 一级侧栏、尺寸 token 复用到导航条与设置 rail」，本方案遵循；`[F:AppShell.tsx:L3]` 的 chat-first 单列壳**不推翻**。

---

## 2. Token 迁移路径（只改 token，不动业务组件）

### 2.1 三层机制（为什么业务组件零 diff）

| 层 | 文件 | 机制 | 证据 |
|---|---|---|---|
| 1 变量源 | `frontend/src/lib/theme.ts` | 每个 `ThemeDef.vars` 的键值由 `applyTheme()` 全量 `root.style.setProperty(k, v)`，运行时即时生效 | [F:theme.ts:L161-174] |
| 2 全局回退 | `frontend/src/app/styles/base.css` | `:root` 提供首帧/无 JS 回退；`fontSize`/`colors` 的 `var()` 依赖它 | [B:L3-52] [F:base.css:L65-74] |
| 3 Tailwind 映射 | `frontend/tailwind.config.ts` | `colors`/`fontSize`/`boxShadow`/`spacing` 语义名→变量；组件写 `bg-accent`、`text-md` 即可 | [F:tailwind.config.ts:L12-62] |

**结论**：`moss` 默认化、颜色/描边/字号调整、PrivacyChip 新色 全部落在 1–3 层；`ChatChrome`/`Composer`/页面组件**不改一行**。唯一两处非 token 改动：`DEFAULT_THEME` 的字面量、body `font-size` 的 fallback 数字（见 2.5）。

### 2.2 `theme.ts` 改动清单

| 位置 | 改动 | 证据 |
|---|---|---|
| `L13` | `DEFAULT_THEME: ThemeId = "whale"` → `"moss"` | [TH:L13] [P1§3.5] |
| `L45-64` moss.vars | 覆写 5 个对比度不合格值 + 追加 6 个新 token | [TH:L50-55] [P1§3.1,§3.2] |
| `L67-90` ink.vars | **保留 id `ink`**，把 vars 换成暖调墨绿（`moss-ink`） | [P1§3.3] [TH:L67-89] |
| `L15-142` | 主题数组顺序：`moss` 第一、`ink` 第二；`whale` 移到尾部保留兼容 | [P1§8-P0] |
| 不动 | `ThemeId` 联合类型、`themeById/readStoredThemeId/applyTheme` 签名 | [TH:L3,L146-174] |

```ts
// frontend/src/lib/theme.ts — 仅展示新增/修改片段（ASCII 引号，未写入源文件）
export const DEFAULT_THEME: ThemeId = "moss"; // was "whale" [TH:L13]

// moss.vars 内覆写（原值见 [TH:L50-55]）：
"--muted": "#6F6A50",     // 5.33:1，原 #8a8468 仅 3.68:1  [P1§3.1]
"--faint": "#8E8871",     // 3.47:1，禁用于正文          [P1§3.1]
"--line": "#D4CCB8",      // 1.56:1，原 #e3ddcb 仅 1.33:1  [B:L20][TH:L55]
"--warn": "#9A6516",      // 4.83:1                       [P1§3.1]
"--danger": "#A33B2B",    // 6.38:1                       [P1§3.1]

// 追加到 moss.vars / ink.vars / 其余主题（每主题各一份，避免继承错位）：
"--accent-solid": "#407A26",
"--on-accent": "#FFFFFF",
"--privacy-local": "#4C8C2B",
"--privacy-cloud": "#B0782A",
"--privacy-idle": "#8E8871",
"--surface-glass": "color-mix(in srgb, var(--card) 82%, transparent)",
```

`moss-ink`（仍叫 `ink`）关键 vars，取自 `[P1§3.3]`：

```ts
// ink.vars 暖调替换片段
"--bg": "#1C211A",  "--bg-sunk": "#141813", "--card": "#242B21",
"--ink": "#EEF1E7", "--muted": "#A8B09D",  "--faint": "#838C7A",
"--accent": "#8FBF6B", "--leaf": "#8FBF6B", "--leaf-dark": "#6FA34F",
"--accent-solid": "#8FBF6B", "--on-accent": "#16200F", // 严禁白字（2.14:1）
"--line": "#3B4636",
"--privacy-local": "#8FBF6B", "--privacy-cloud": "#E2B25C", "--privacy-idle": "#838C7A",
"--surface-glass": "color-mix(in srgb, var(--card) 78%, transparent)",
```

### 2.3 `base.css` 改动清单

| 行 | 现状 | 目标 | 依据 |
|---|---|---|---|
| `L45` | `--font-size-sm: 12.5px` | `12px` | [P1§4.1][B:L45] |
| `L46` | `--font-size-md: 14px` | `13px` | [P1§4.1][B:L46] |
| 新增 | — | `--font-size-sub: 14px`（Sub 级） | [P1§4.1] |
| `L50` | focus ring `20%` | `28%` | [P1§3.2][B:L50] |
| `L67` | `font-size: var(--font-size-md, 14px)` | fallback 同步为 `13px` | 与 token 一致 |
| `L4-26` | 不动 | 颜色仍由 theme.ts 注入覆盖 | [F:theme.ts:L166-168] |

```css
/* frontend/src/app/styles/base.css — :root 片段 */
:root {
  --font-size-xs: 11px;
  --font-size-sm: 12px;   /* was 12.5px [B:L45] */
  --font-size-md: 13px;   /* was 14px   [B:L46] */
  --font-size-sub: 14px;  /* new [P1§4.1] */
  --font-size-lg: 16px;
  --font-size-xl: 20px;
  --focus-ring: 0 0 0 2px color-mix(in srgb, var(--accent) 28%, transparent);
}

body { font-size: var(--font-size-md, 13px); } /* fallback 同步 [B:L67] */
```

### 2.4 `tailwind.config.ts` 改动清单

| 区块 | 改动 | 依据 |
|---|---|---|
| `colors` L12-33 | 追加 6 个语义色映射 | [P1§3.5][T:L12-33] |
| `fontSize` L56-62 | 追加 `sub`；`md` 行高由 token 表定为 1.55（现 1.55 ✓） | [P1§4.1][T:L56-62] |
| `plugins` L123-128 | 在现有 plugin 内加 `.glass` utility（`@supports` 回退），**不新建 CSS 文件** | [P1§3.5][A:前端§5] |
| `theme-ink` variant | **保留** `:is([data-theme="ink"] &)`，不新增 `moss-ink` variant（见 R9） | [T:L124-127] |

```ts
// frontend/tailwind.config.ts — 片段
colors: {
  // ...现有 20 项保持不变 [T:L13-32]
  "accent-solid": "var(--accent-solid)",
  "on-accent": "var(--on-accent)",
  "privacy-local": "var(--privacy-local)",
  "privacy-cloud": "var(--privacy-cloud)",
  "privacy-idle": "var(--privacy-idle)",
  "surface-glass": "var(--surface-glass)",
},
fontSize: {
  xs: ["var(--font-size-xs)", { lineHeight: "1.45" }],
  sm: ["var(--font-size-sm)", { lineHeight: "1.5" }],
  md: ["var(--font-size-md)", { lineHeight: "1.55" }],
  sub: ["var(--font-size-sub)", { lineHeight: "1.45" }], // new
  lg: ["var(--font-size-lg)", { lineHeight: "1.35" }],
  xl: ["var(--font-size-xl)", { lineHeight: "1.25" }],
},
plugins: [
  plugin(({ addVariant, addUtilities }) => {
    addVariant("theme-ink", ':is([data-theme="ink"] &)'); // id 不变，见 R9
    addUtilities({
      ".glass": {
        backgroundColor: "var(--surface-glass)",
        "@supports (backdrop-filter: blur(1px))": {
          backdropFilter: "blur(12px) saturate(1.1)",
        },
        "@supports not (backdrop-filter: blur(1px))": {
          backgroundColor: "var(--card)", // 透明穿透回退 [P1§3.5]
        },
      },
    });
  }),
],
```

### 2.5 「只改 token」的边界（诚实标注）

- ✅ 自动生效：所有 `text-md`/`bg-accent`/`border-line`/`shadow-focus` 等语义类、所有 `var(--leaf-*)` 的位图/3D 材质（若材质读 CSS 变量）随主题切换。
- ⚠️ 需机械清扫（R8）：`src/**/*.tsx` 中约 **50 处** `text-[9.5px]`～`text-[18px]` 硬编码（实测 `11.5px`×10、`13px`×6、`11px`×6、`10.5px`×6、`12px`×5、`12.5px`×3、`10px`×2、`9.5px`×1…），典型 `[F:chromeClasses.ts:L57,L60,L106,L115]`、`[F:OnboardingFlow.tsx:L34-35]`。M0 只做到「token 值正确」，6 级收敛的**全量清扫**列 M0.5，需 420px 视觉回归。
- ⚠️ `MOOD_COLORS` 在 `frames.ts` 内硬编码 7 个 HEX（`thinking:#6a8fb3` 为蓝色，深色下与叶色断链）[F:face/frames.ts:L24-32]。属「业务内硬编码颜色」，M0 改为读 `var(--muted)`/`var(--privacy-*)` 语义映射，但**不在 token 三文件内**，需单独 1 个 diff。

---

## 3. 关键组件实现方案

> 统一约定：函数组件 + `{Name}Props` 导出、`clsx`/`cn` 拼条件 class、Tailwind class 静态、图标 `aria-hidden` + 按钮 `aria-label` [A:前端§1,§4-6]、新增组件附最小测试 [A:§5]。所有路径在 `frontend/` 下；同层同目录原则 [A:§3]。

### 3.1 一级导航条 `PrimaryNav`（4 项，并入全局顶栏）

| 项 | 方案 |
|---|---|
| 建议路径 | `src/components/layout/PrimaryNav.tsx`（**跨页复用 ≥2 路由，必须上移 components** [A:前端§2]）；配套样式常量追加到同目录 `chromeClasses.ts`（现 161 行，远低于 700） |
| Props 签名 | `export function PrimaryNav(): JSX.Element`；无 props，路由状态自取：`const pathname = usePathname()`。导出 `NAV_ITEMS: readonly { key: NavKey; href: string; label: string; icon: ReactNode }[]` 供测试断言 |
| 状态来源 | 派生：`active(href) = href === "/" ? pathname === "/" : pathname.startsWith(href)`。**不写 store**（"能派生就不复制" [A:通用§状态与数据]） |
| 关键逻辑 | ①4 项固定顺序 对话 `/` / 它 `/face` / 记忆 `/memory` / 设置 `/settings` [P2§2.1]；②520px 显示图标 17px + 文字 11px，≤420px 隐藏 label 只留图标（`max-[420px]:[&_.nav-label]:hidden`，沿用 `chromeBack` 的 `max-[560px]:[&_span]:hidden` 范式 [F:chromeClasses.ts:L74]）；③触控区复用 `h-touch w-touch`=44px [B:L51]；④工具不单列 [P2§2.2] |
| 可访问性 | `<nav aria-label="主导航">`；每项 `aria-current={active ? "page" : undefined}` + `aria-label` + `title`；图标 `<span aria-hidden="true">`；`:focus-visible:shadow-focus` [P2§6.1-6.2] |
| 挂载（阻塞 B1） | `AppShell.tsx:L51-61` 渲染一次全局 `<ChatChrome />`；`ChatPane.tsx:L288` 删除该行；`ChatChrome` 内按 `onChat` 条件保留会话/标题/产物 [F:AppShell.tsx:L28-29] |
| 最小测试 | `tests/PrimaryNav.test.tsx`：4 条链接 href 正确；`aria-current` 随 mock `usePathname` 切换；每项有 `aria-label`；更新 `tests/ChatChrome.test.tsx:L42-46`（原断言 end 区恰 2 子元素 → 改为断言导航区 4 项 + chat-only 区 2 项） |

```tsx
// src/components/layout/PrimaryNav.tsx — 结构草案
"use client";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { cn } from "@/lib/cn";
import { primaryNav, primaryNavItem } from "./chromeClasses";

export type NavKey = "chat" | "it" | "memory" | "settings";

export function PrimaryNav() {
  const pathname = usePathname();
  const isActive = (href: string) =>
    href === "/" ? pathname === "/" : pathname.startsWith(href);

  return (
    <nav className={primaryNav} aria-label="主导航">
      {NAV_ITEMS.map((item) => (
        <Link
          key={item.key}
          href={item.href}
          className={primaryNavItem(isActive(item.href))}
          aria-current={isActive(item.href) ? "page" : undefined}
          aria-label={item.label}
          title={item.label}
        >
          <span aria-hidden="true">{item.icon}</span>
          <span className="nav-label">{item.label}</span>
        </Link>
      ))}
    </nav>
  );
}
```

### 3.2 `PrivacyChip`（四态 + `aria-live` + 点击展开隐私面板）

| 项 | 方案 |
|---|---|
| 建议路径 | `src/components/privacy/PrivacyChip.tsx`、`PrivacyPanel.tsx`、`privacyClasses.ts`；纯函数 `src/lib/privacy.ts`（状态→文案/图标/色 token，可单测）；store `src/lib/stores/usePrivacyStore.ts`（§5.1） |
| Props 签名 | `export interface PrivacyChipProps { compact?: boolean }`；`compact` 用于 ≤420px 只显图标 + `sr-only` 文案 |
| 状态来源 | `usePrivacyStore((s) => s.status)` / `s.level` / `s.provider` 三个 selector（**禁止整 store 订阅** [A:前端§4]）；面板开合用组件局部 `useState`（唯一消费者，不上 store [A:通用§状态与数据]） |
| 关键逻辑 | ①四态 `local / cloud / idle / degraded` → 绿/陶土/灰/danger [P1§3.4]，形状双通道（叶/云/点/警示）不靠色；②文案由 `privacyLabel(status, level, provider)` 生成，含范围（「本次云端 · DeepSeek · 关窗即忘授权」）[P2§7.2]；③点击打开 `PrivacyPanel`（复用 `ui/Dialog.tsx`），列当前级别/已授权服务商/上传范围/撤回按钮 + 可选清缓存 [P2§3.2 步骤4-5]；④云端态给内容区顶 2px 陶土细线（在 AppShell 内容容器上按 status 加 class）[P1§3.4]；⑤静默期/休眠不改变 privacy 状态 [P2§7.1] |
| 可访问性 | 按钮 `aria-label={label}` + `aria-expanded` + `aria-controls`；相邻 `<span className="sr-only" role="status" aria-live="polite">{label}</span>`（变化播报）[P2§6.2]；图标 `aria-hidden`；Esc/遮罩关闭由 `Dialog` 现成行为提供 |
| 最小测试 | `tests/PrivacyChip.test.tsx`：四态各自 `aria-label` 与色 token class；降级态不出现绿点；点击后 panel 出现且含撤回按钮；`aria-live` 文案随 store 更新；键盘可达 |

```tsx
// src/components/privacy/PrivacyChip.tsx — 结构草案
export interface PrivacyChipProps {
  compact?: boolean;
}

export function PrivacyChip({ compact = false }: PrivacyChipProps) {
  const status = usePrivacyStore((s) => s.status);
  const level = usePrivacyStore((s) => s.level);
  const provider = usePrivacyStore((s) => s.provider);
  const [open, setOpen] = useState(false);
  const label = privacyLabel(status, level, provider); // 纯函数，src/lib/privacy.ts

  return (
    <>
      <button
        type="button"
        className={cn(privacyChipClass(status), compact && "px-s2")}
        aria-label={label}
        aria-expanded={open}
        aria-controls="privacy-panel"
        onClick={() => setOpen(true)}
      >
        <PrivacyIcon status={status} aria-hidden="true" />
        {compact ? null : <span>{label}</span>}
      </button>
      <span className="sr-only" role="status" aria-live="polite">{label}</span>
      {open ? <PrivacyPanel id="privacy-panel" onClose={() => setOpen(false)} /> : null}
    </>
  );
}
```

### 3.3 「它」/「记忆」两个真实页面骨架（从 settings 抽出）

| 项 | 「它」页 | 「记忆」页 |
|---|---|---|
| 建议路径 | 路由壳 `src/app/face/page.tsx`（改 8 行）→ 页面组件 `src/components/face/ItPage.tsx`（新，预估 ~130 行）；表演态预览 `ParametricFace`（§3.4） | 路由壳 `src/app/memory/page.tsx`（改 8 行）→ 页面组件 `src/components/memory/MemoryPage.tsx`（新，预估 ~120 行） |
| Props 签名 | `export function ItPage(): JSX.Element`（无 props，store 自取） | `export function MemoryPage(): JSX.Element` |
| 状态来源 | `useUiStore`：`faceState`/`growth`/`relationship`/`stagePreview`（已存在 [F:uiStore.ts:L27-32,L94-97]）；`usePersonaStore`：name/bond；`usePrivacyStore`：主动搭话门槛 | `useMemoryOverview()` hook 已存在 [F:hooks/useMemoryOverview.ts]；列表数据不进新 store |
| 归属内容 | 人格摘要 + 心情/形态预览 + 主动频率；**不放模型/工具策略** [P2§2.2] | 事件/事实/偏好/边界浏览 + 检索 + 预测反馈 + 「整理记忆」「忘记全部」 [P2§2.2] |
| 现有可复用 | `settings/PresencePreviewStage.tsx`、`PersonaPresenceStage.tsx`、`ProactiveFrequencyCard.tsx`、`face/PokeFace.tsx`、`chat/ReminderBubble.tsx`（补问气泡） | `memory/MemoryOverview.tsx`、`CountBadges.tsx`、`EventList.tsx`、`FactsPrefsList.tsx`、`PredictionCard.tsx`、`MemoryActions.tsx`、`ui/VirtualList.tsx` |
| 关键逻辑 | ①**不复制编辑器**：只读聚合 + 「编辑」深链 `/settings?section=persona&tab=rules`（权威仍在 settings，[A:§7 事实来源单一]）；②`stagePreview` 复用现成的表情页演示语义 [F:uiStore.ts:L31-32]，表演态改真实状态需显式确认；③首次进入触发轻量补问气泡（[P2§3.1] 步骤5），关闭后不再主动 | ①徽章首屏 4 个 +「更多 3」展开 [P1§5.3][P1§8-P2]；②长 hint 收进 ⓘ 图标按钮；③事件/事实列表超阈值走 `VirtualList`（§6.2）；④「忘记全部」保留两段确认 [P1§6.2] |
| 可访问性 | 页面标题 `<h1>`；预览 `role="img"` + `aria-label`；编辑链接含 `aria-label`；补问气泡不抢焦点 | 列表 `aria-label`；徽章按钮 `aria-expanded`；虚拟列表保持 `data-virtual-index` 语义 [F:VirtualList.tsx:L75] |
| 最小测试 | `tests/ItPage.test.tsx`：预览读 `growth`/`stagePreview`；编辑深链 href；补问气泡可关闭且不再出现 | `tests/MemoryPage.test.tsx`：渲染 overview + 4 徽章；「更多 3」切换；长列表 `data-virtualized` 断言；危险操作两段确认 |

> **「从 settings 抽出」的精确定义**：抽出的是**查看/体验视图与路由可达性**；设置项编辑器保留一份权威。若后续要求「它」页就地编辑，按 [A:前端§1]（重复 >10 行即抽取）把卡片提到 `src/components/persona/` 并让两侧共同消费，不在本期预埋抽象。

### 3.4 表情脸参数化组件（5 SVG 参数 + emotion schema 消费）

| 项 | 方案 |
|---|---|
| 建议路径 | `src/components/face/ParametricFace.tsx`（新，~150 行）；映射纯函数 `src/lib/emotionMap.ts`；类型加到 `src/lib/types/agent.ts`（域文件已存在）或新建 `src/lib/types/emotion.ts` 并由 `types.ts` 再导出 [F:types.ts:L5-11] |
| Props 签名 | `interface EmotionSignal { pole: "pleasant"|"alert"|"closeness"|"curiosity"|"neutral"; sign: -1|0|1; intensity: 0.4|0.75|1; gesture?: string }`；`interface ParametricFaceProps { emotion: EmotionSignal; stage: 0|1|2|3; dormant?: boolean; size?: 48|150; className?: string }` |
| 状态来源 | 「它」页表演态：`emotion` 由 `useUiStore.faceState` 经 `faceStateToEmotion()` 兜底映射（7 态→最近极性/强度）；真实模型输出到位后直接消费 `{ text, emotion, gesture }` [P1§7.1]。**瞬态遮罩**（被搭话/思考/得意）作为独立 `gesture` 图标，不污染极性网格 |
| 关键逻辑 | 5 参数全部是静态属性、无动画引擎 [P1§7.2]：`eyeScaleY` 0.7/1.0/1.25；`mouthPath` `Q100 78`/`85`/`90`；`leafTilt` -8°…+8°；`leafHueStep` 由 `--leaf-light/--leaf/--leaf-dark` 插值（昼夜 4 档只改明度 ±8%）；`bounceY` 0/-2/-4 配合 180ms transition。休眠（`dormant`）覆盖：叶色降饱和、眼闭横线、去花 [P1§7.3]。`viewBox="0 0 200 200"` 对齐设计稿 [design/ui-mockup.html:L228-238] |
| 性能 | `React.memo` + `useMemo` 缓存 5 个 path/dTransform 字符串；**只随情绪/形态变化重渲染，不随流式 token 更新** [P1§6.3]；`prefers-reduced-motion` 关 bounce [P2§6.3] |
| 可访问性 | `<svg role="img" aria-label={\`${personaName}：${poleLabel}(${intensityLabel})\`}>`；pot/leaf/eye 等子路径 `aria-hidden="true"`；颜色不是唯一信息（配极性文字） |
| 最小测试 | `tests/ParametricFace.test.tsx`：5 参数各自改变对应 DOM 属性；中性基线；7 态映射表穷举；`dormant` 覆盖；reduced-motion 下无 transition class |
| **边界** | **不替换** `PokeFace`/`FaceBitmap`（生产头像仍是 fatfish 位图帧），仅作「它」页 150px 表演态预览；真实结构化输出依赖 Rust 受限解码（R2） |

### 3.5 Onboarding 精简（3 步 + 硬门槛保留）

| 项 | 方案 |
|---|---|
| 建议路径 | 原位修改 `src/components/onboarding/OnboardingFlow.tsx`（现 328 行 [F:L1-328]，改后仍 <700）；补问气泡 `src/components/onboarding/BoundaryNudge.tsx`（新，~90 行） |
| Props 签名 | 现有 `export function OnboardingFlow(): JSX.Element` 不变；新增常量 `MAX_ONBOARDING_QUESTIONS = 3` 与 `NUDGE_QUESTION_IDS = ["q2","q5"]` |
| 状态来源 | 现有 `ObStep` 状态机、`collectedRef`、`ageGroup` 全部保留 [F:L14,L42-50,L109-156]；**只改题库长度与题序**，不重写流程 |
| 关键逻辑 | ①`age`/`minor`/`crisis` 三步**不可跳过** [P2§3.1][E]；②在 `check()` 内把 `st.questions` 截断为 3 题（优先 q1 不主动提 / q4 不准记 / q3 打扰时段），`OB_QUESTIONS_FALLBACK` 同步精简为 3 [F:L16-22,L60]；③q2/q5 移到首次进「它」页的 `BoundaryNudge` 气泡，「关闭后不再主动」[P2§3.1 步骤5]；④`advance()` 的 done 文案按新题目 id 重算 [F:L143-149]；⑤提交失败保留已答于本地 + toast「已暂存，稍后补」[F:L158-179][P2§3.1 异常列] |
| 可访问性 | 现有 `obBtn` 已含 `:focus-visible:shadow-focus` 与 `motion-reduce` [F:L24-25]；进度 `1/3` 用 `tabular-nums` [F:L201-205]；硬门槛按钮不用 `disabled` 伪装，保持可诊断 |
| 最小测试 | `tests/OnboardingFlow.test.tsx`：问题阶段最多 3 步；全跳过仍到 done；未成年直达终态且无题库；`onboardingSubmit` payload answers ≤3；提交失败 toast 且已答保留 |
| 前置依赖 | Rust `onboarding_status` 当前下发 5 题，前端截断会与权威不一致（R5） |

---

## 4. 路由改动清单

### 4.1 逐路由改法

| 路由 | 现状 | 目标改法 | 兼容策略 | 证据 |
|---|---|---|---|---|
| `/` | `ChatPage` → `ChatPane` → 内嵌 `ChatChrome` | 页面内容不变；**移除 `ChatPane.tsx:L288` 的 `<ChatChrome />`**，由 AppShell 全局渲染 | 无 URL 变化 | [F:app/page.tsx:L3-8][F:ChatPane.tsx:L288] |
| `/face` | `FaceRedirectPage` → `SettingsRedirect section="presence"` | 改为真实页：`<ItPage />` | `SettingsRedirect` 文件**保留**，供其它旧深链使用；`LEGACY_PATH_TO_SECTION["/face"]="presence"` 保留不动（老链接/单测用），但本路由不再走它 | [F:app/face/page.tsx:L3-8][F:settingsSections.ts:L197-201][P2§2.2 注] |
| `/memory` | `MemoryRedirectPage` → `SettingsRedirect section="memory"` | 改为真实页：`<MemoryPage />` | 同上；`LEGACY_PATH_TO_SECTION["/memory"]` 保留 | [F:app/memory/page.tsx:L3-8][F:settingsSections.ts:L200] |
| `/tools` | `ToolsRedirectPage` → `SettingsRedirect section="policy"` | **本期不改**：保持重定向到工具策略 | 「手动动作」入对话「动作」入口列 P1 后续；`LEGACY_PATH_TO_SECTION["/tools"]` 保留 | [F:app/tools/page.tsx:L3-8][P2§2.2][P2§8-P1] |
| `/settings` | 15 分区 4 组索引 + 双栏 workspace | **不删** persona/presence/memory 三项定义，改加 `hiddenFromIndex?: true`，仅在 `SettingsIndex`/`SettingsNavRail` 过滤 | 关键：`BY_ID`（[F:settingsSections.ts:L188]）与 `sectionById()`（L205-209）依赖完整数组；删除会使「编辑」深链 `?section=persona` 解析失败 | [F:settingsSections.ts:L40-186,L188,L205-209][P2§2.2] |
| `/trace` | 二级顶栏下钻页 | 不改；工具/链路保持消息内下钻 | 无 | [P2§2.2] |

### 4.2 一级导航命中表

| 导航项 | href | 命中组件 | active 判定 | 小窗（≤420px） |
|---|---|---|---|---|
| 对话 | `/` | `ChatPage`→`ChatPane` | `pathname === "/"` | 仅图标 + `aria-label` |
| 它 | `/face` | `ItPage` | `pathname.startsWith("/face")` | 同上 |
| 记忆 | `/memory` | `MemoryPage` | `pathname.startsWith("/memory")` | 同上 |
| 设置 | `/settings` | 现有 `SettingsWorkspace` | `pathname.startsWith("/settings")` | 同上；rail 68px [P2§5.1] |

### 4.3 全局壳的最终结构（阻塞 B1 的解法）

```
AppShell [F:AppShell.tsx:L51-61]
├── ChatChrome（提升为全局，44px h-touch）
│   ├── PrimaryNav（4 项）
│   ├── PrivacyChip（常驻）
│   └── [onChat 时] 会话按钮 / 会话标题 / 产物按钮
├── content → {children}（路由页自管内边距）
├── [cloud 时] 内容区顶 2px 陶土细线
└── OnboardingFlow / ToastHost / 两个 dialog / InlineApprovalBar（原样保留）
```

> 二选一备选：若团队坚持 ChatChrome 不提升，则需在 AppShell 另起一条 44px 全局栏、ChatChrome 降级为对话页二级栏——会出现 88px 双层页头，违背 `[P1§5.2]` 的 44px 固定页头。**推荐提升方案**。

---

## 5. 状态管理方案

### 5.1 上 zustand 的（跨组件/跨页/需持久化）

| Store 文件 | 字段（建议） | 理由 / 证据 |
|---|---|---|
| `src/lib/stores/usePrivacyStore.ts`（新） | `status: "local"\|"cloud"\|"idle"\|"degraded"`；`level: "L0"\|"L1"\|"L2"`；`provider: string\|null`；`pendingCloudId: string\|null`；`authorizedProviders: string[]`；actions `requestCloud/grant/revoke/degrade/hydrate` | 跨页常驻、可撤回；前端为 Rust 权威的**镜像**（[A:§1][P2§3.2]）。`persist` 仅缓存 L2 列表，`partialize` 排除密钥；启动由 `privacy_status` command 覆盖。**保留**旧 `cloudOptinAcked` 字段兼容 [F:uiStore.ts:L34,L98]，但**不映射为 L2**（它只表示「看过警示」） |
| `src/lib/stores/useAgentStore.ts`（新） | `phase: "idle"\|"thinking"\|"tool"\|"approval"\|"streaming"\|"dormant"`；`headline?: string`；`unreadNudges: number`；actions `enter/exit/bumpNudge/setHeadline` | 六态跨 ChatPane / InlineApprovalBar / 导航胶囊 / 补问气泡消费 [P2§4.1]。现 `chatBusy` 是 ChatPane 局部 [F:ChatPane.tsx:L285,L369]，改为 selector 派生 `busy = phase !== "idle" && phase !== "dormant"` |
| `useUiStore.ts`（现有，扩展不新建） | 复用 `faceState`、`growth`、`relationship`、`stagePreview` [F:L27-32]；新增可选 `emotion?: EmotionSignal`（消息级情绪放 `chatStore.ChatMessage`，见下） | 已是全局脸/成长权威；`stagePreview` 天然承载表演态 [F:L94-97] |

### 5.2 保持局部 state / 派生的（不上 store）

| 场景 | 做法 | 依据 |
|---|---|---|
| `PrivacyChip` 面板开合 | 组件内 `useState(false)` | 唯一消费者，最近共同祖先可解 [A:通用§状态与数据] |
| 导航选中态 | `usePathname()` 派生，不缓存 | "能派生就不复制" [A:通用§状态与数据] |
| Composer 输入/slash 菜单/工具面板 | 保持现有局部 state | [F:Composer.tsx:L69-72] 已合理，不动 |
| 消息级 `emotion` / `gesture` | 随消息存 `chatStore.ChatMessage`（新增可选字段），UI 订阅该消息对象 | 属于消息数据，不属于全局 UI 态；`chatStore` 已是权威 [F:chatStore.ts:L26-58] |
| 主动搭话配额 | Rust 权威（现有 `ProactiveFrequencyCard` 已读后端）；前端只读展示 | [P2§3.3][A:§1] |
| Agent 六态 → 脸 | 纯函数 `agentFace.ts`：`phase → FaceState`，写回 `uiStore.faceState` **一处**；禁止在两个 store 各存一份 | [A:§7 事实来源单一] |

### 5.3 订阅纪律

- 一律 selector 按字段订阅（沿用 `ChatChrome` [F:ChatChrome.tsx:L17-20]、`PokeFace` [F:PokeFace.tsx:L31-37] 的写法），禁止 `useUiStore()` 整对象订阅导致任意字段变更全量重渲染。
- `persist` 只用于真正需要跨会话的 L2 授权列表；`stagePreview`、`panelOpen`、`phase` 均为内存态。
- 跨信任边界的授权/级别**每次启动以 Rust 下发为准**，前端持久化值仅作首帧占位并标注「校验中」，失败时显示 idle 而非伪装 local [A:§4][P1§3.4]。

---

## 6. 性能与异步

### 6.1 耗时任务保持异步（[A:§11] 硬约束）

| 任务 | 现状（可复用） | 本方案要求 | 失败/取消 |
|---|---|---|---|
| LLM 推理 | **已是最佳实践**：`dialogue_chat_stream` fire-and-forget + `Channel` 事件 `turn_done/turn_error` + 240s 事件静默看门狗 [F:useChat.ts:L4-9,L33] | 六态 store **只消费事件**，不得在事件处理器里 `await` 整轮；流式 token 不驱动情绪组件重渲染（§3.4） | `onCancel`→`dialogueCancel` 已存在 [F:Composer.tsx:L301-319]；`turn_error` 走 toast/inline，禁 silent hang |
| 模型下载 | `commands.ts` 统一经 `invokeWithTimeout` 15s 兜底 [F:commands.ts:L1-4]；`tailwind.config.ts` 已有 `dl-indeterminate` 进度动画 [T:L78-80,L110] | **15s 超时不能套在长下载上**：必须与 chat 同款 Channel/事件推进度，command 立即返回；`DownloadList` 保持可取消/可关面板 [A:§11] | 进度失败回事件，不静默；保留继续浏览 |
| 记忆整理 | `consolidate` command + `JobsBusyCard` 已存在 | 触发后写 `useAgentStore.phase`，UI 立即响应；用户可离开记忆页，完成后事件回写 | 失败 toast + 日志，不停留在 busy |
| 工具/MCP 调用 | `InlineApprovalBar` 就地授权、同类折叠 [P2§4.1] | 等待审批期间 composer 仍可输入 [P2§4.1]；忙碌态主动提醒进 `unreadNudges` 不弹气泡 | 审批超时按现有工具策略处理 |

### 6.2 列表虚拟化与大图

- **复用现成实现**：`ui/VirtualList.tsx` + `computeVirtualWindow()` + `MCP_VIRTUALIZE_THRESHOLD`，低阈值原样渲染、超阈值切片 + spacer [F:VirtualList.tsx:L10-13,L33-45,L84-119]。记忆页 `EventList`/`FactsPrefsList`、诊断日志列表统一接入，**不新建虚拟列表** [A:前端§3]。
- **表情脸不再是「大图」**：现有 `FaceBitmap` 吃烘焙 dataURL 且有 `ensureBakeFrames` 缓存 [F:face/model3d/FaceBitmap.tsx:L8-9,L18-28]；皮肤 PNG 固定尺寸、`next/image` 在桌面 bundle 无收益并在源码中已注明豁免理由 [F:face/skins.tsx:L1-4]。新增 `ParametricFace` 为内联 SVG（约 2KB，无网络请求），用 `memo`+`useMemo` 即可，**不引入图片优化器**。
- 滚动容器统一 `tabBody` 的细滚动条/隐藏策略 [F:chromeClasses.ts:L14-15]；520×560 禁止横向滚动 [P1§5.2]。

### 6.3 重渲染控制

| 手段 | 落点 |
|---|---|
| zustand selector | §5.3；`PrivacyChip` 三个字段分别订阅 |
| `React.memo` | `ParametricFace`、`PrivacyChip`、`PrimaryNav`（props 稳定） |
| `useMemo` | SVG path/dTransform 字符串、`privacyLabel()` 结果 |
| `useCallback` | 面板 `onClose`、导航事件；沿用 `Composer` 的 `onApprovalActive` 范式 [F:Composer.tsx:L73-75] |
| 更新节流 | 侧栏一句话**仅状态变化时更新**，不随每条消息跳动 [P1§6.3][P2§4.1]；情绪强度档位只在档位跨越时触发 bounce |

### 6.4 毛玻璃性能取舍与降级

| 取舍 | 做法 | 依据 |
|---|---|---|
| 仅在浮层 | `modal` / `toast` / `PrivacyChip` / 吸顶页头用 `.glass`；**正文长文、消息流、设置右栏禁用** | [P1§3.2 原则 P3][P1§6.2][DS:L99] |
| 同时只一层 | 全局最多一个 blur 合成层（modal 与 toast 不同时带 blur）；避免层叠 | WKWebView 合成开销 |
| 回退 | `.glass` 内 `@supports not (backdrop-filter: blur(1px))` → `background-color: var(--card)` | [P1§3.5][T 片段见 §2.4] |
| 对比度 | hover 不改透明度；深色用 78% card 而非 82%，保证正文 ≥4.5:1 | [P1§6.2][P1§3.3] |
| 动效 | `prefers-reduced-motion` 下保留透明度过渡、禁用位移/缩放 | [P2§6.3]；现有 `motion-reduce` 范式 [F:chromeClasses.ts:L47-48] |

### 6.5 轮询随休眠暂停

- `useLogsPolling` **已有** `document.visibilityState === "visible"` 守卫、回到前台补拉、unmount 清 timer [F:hooks/useLogsPolling.ts:L39-53]。
- 仅追加一个条件：`useAgentStore.phase !== "dormant"` 时才 refresh；托盘隐藏（Rust `window:hidden` 事件）→ 写 `dormant` → 轮询停。切 tab 仍立即补一次。
- 不新增第二个轮询器；托盘/休眠暂停省资源 [P2§5.2-L184][I5]。

### 6.6 验证口径（诚实说明）

Tauri WebView 是本地渲染，Lighthouse/FCP/LCP 的「网络 CWV」意义有限。建议用 `performance.mark()` + DevTools Performance 验证：①主题切换注入 ≤16ms（一次 `setProperty` 循环 [F:theme.ts:L166-168]）；②导航/隐私面板交互响应 <100ms；③超阈值记忆列表滚动稳定 60fps（虚拟窗口）；④休眠态日志轮询计数为 0。**本阶段未运行任何命令**，数值为验收目标而非实测。

---

## 7. 分阶段落地路线图（M0–M3）

> 每阶段结束跑 `[A:§5]` 质量门；改动范围含 Rust 时追加根目录 `pnpm check`。所有命令为**后续实施时的验收命令**，本方案阶段未执行。

### M0 · token 与主题（纯配置，独立可回滚）

| 项 | 内容 |
|---|---|
| 任务 | ①`theme.ts`：默认 `moss`、moss vars 覆写、ink vars 暖调、数组排序；②`base.css`：6 级字号 + focus ring + body fallback；③`tailwind.config.ts`：6 色 + `sub` + `.glass` utility；④M0.5 机械清扫 `text-[Npx]`（R8）与 `MOOD_COLORS` 语义化（§2.5） |
| 涉及文件 | `frontend/src/lib/theme.ts`、`frontend/src/app/styles/base.css`、`frontend/tailwind.config.ts`、（M0.5）`frontend/src/components/face/frames.ts` + 含硬编码字号的组件 |
| 验收命令 | `cd frontend && npx tsc --noEmit && npm run test && npm run lint`；视觉：520×560 与 420×480 对比度 ≥4.5:1、无横向滚动 [P1§9.1] |
| 回滚点 | 还原上述 3（+1）文件；注意已写入 localStorage 的 `bonsai-theme` 会在下次启动被 `applyTheme` 重新应用 [F:theme.ts:L169-172]，回滚后需清键或靠 `readStoredThemeId` 过滤 |

### M1 · 一级导航与真实页

| 项 | 内容 |
|---|---|
| 任务 | ①`ChatChrome` 提升为 AppShell 全局栏、`ChatPane` 去挂载（B1）；②新增 `PrimaryNav` + `chromeClasses` 常量；③`/face` `/memory` 改真实页 + `ItPage`/`MemoryPage`；④`settingsSections` 加 `hiddenFromIndex` 过滤（不删定义）；⑤徽章 7→4 / 折叠 / ⓘ |
| 涉及文件 | `AppShell.tsx`、`ChatChrome.tsx`、`ChatPane.tsx`、新 `PrimaryNav.tsx`、`chromeClasses.ts`、`app/face|memory/page.tsx`、新 `components/face/ItPage.tsx`、新 `components/memory/MemoryPage.tsx`、`settingsSections.ts`、`SettingsIndex.tsx`、`SettingsNavRail.tsx`、`tests/*` |
| 验收命令 | `cd frontend && npx tsc --noEmit && npm run test && npm run lint`（无 Rust 改动，`pnpm check` 非必需）；人格/记忆冷启动 ≤2 次点击 [P2§9] |
| 回滚点 | 两页 `page.tsx` 恢复 `SettingsRedirect`；移除 PrimaryNav 引用、恢复 `ChatPane.tsx:L288`；`ChatChrome.test.tsx` 断言随之还原 |

### M2 · 隐私授权状态机

| 项 | 内容 |
|---|---|
| 任务 | ①新增 `usePrivacyStore`；②`PrivacyChip`/`PrivacyPanel`/`privacyClasses`/`lib/privacy.ts`；③`CloudOptinModal` 改三档选择（仅本次/始终/还是本地）；④AppShell 挂 Chip + 云端细线；⑤`useLogsPolling`/`useAgentStore` 接线（agent store 可与 M3 合并先建）；⑥**Rust** `privacy_status` command + `privacy:changed` event |
| 涉及文件 | 上述新文件 + `CloudOptinModal.tsx`、`AppShell.tsx`、`uiStore.ts`（字段标记 deprecated）、`src-tauri/src/**`（待 R1 定案） |
| 验收命令 | `pnpm check`（含 Rust）`&& cd frontend && npx tsc --noEmit && npm run test && npm run lint`；任意页可辨隐私态、一键回本地、关键失败可诊断 [P2§9] |
| 回滚点 | 保留 `cloudOptinAcked` 旧路径，以 `privacyV2` 临时开关回退到原 `CloudOptinModal`；Rust 命令保持向后兼容（只增不改）|

### M3 · 表情/成长与性能

| 项 | 内容 |
|---|---|
| 任务 | ①`ParametricFace` + `emotionMap` + `EmotionSignal` 类型（仅表演态预览）；②`useAgentStore` 六态 + `agentFace` 纯函数 + 侧栏一句话；③Onboarding 3 步 + `BoundaryNudge`；④`VirtualList` 接入记忆/日志列表；⑤`.glass` 落地 + 休眠停轮询；⑥（可选）Rust 受限解码输出 `emotion` |
| 涉及文件 | 上述新文件 + `OnboardingFlow.tsx`、`useLogsPolling.ts`、`EventList.tsx`、`FactsPrefsList.tsx`、`LogsCard.tsx`、`types/agent.ts`、`src-tauri/src/dialogue/**`（R2） |
| 验收命令 | `pnpm check`（若含 R2）`&& cd frontend && npx tsc --noEmit && npm run test && npm run lint`；`prefers-reduced-motion` 无位移、onboarding ≤3 题、Agent 六态可诊断 [P2§9] |
| 回滚点 | `ParametricFace` 是**旁路预览**，隐藏即可零风险回退，`PokeFace`/`FaceBitmap` 生产链路全程未改；`useAgentStore` 可先只驱动胶囊不驱动脸 |

### 里程碑依赖

```
M0 ──► M1 ──► M2 ──► M3
 │       │       │       │
 └ token └ 路由   └ Rust 授权  └ Rust 受限解码（可延后）
```
M0/M1 可并行准备（不同文件集）；M2 依赖 Rust 排期；M3 的 `useAgentStore` 可提前到 M2 建壳。

---

## 8. 风险与未决项

### 8.1 需产品决策 / Rust 侧配合

| ID | 事项 | 归属 | 需要决策 | 证据 |
|---|---|---|---|---|
| **R1** | 授权级别权威与持久化：需 `privacy_status` command、`privacy:changed` event；前端 `persist` 仅缓存 | Rust + 产品 | L1「关窗即忘」的判定口径（窗口关闭 vs 会话结束）、L2 按服务商维度的存储位置；密钥/token 不出 Rust | [A:§1][P2§3.2][F:uiStore.ts:L33-34] |
| **R2** | 主模型情绪 schema 的**受限解码实现归属**：grammar-based / Ollama `format` / 云端 `response_format` | Rust/引擎 | `emotion` 放在哪个 payload（`DialogueBubble` 还是 turn 事件）；是否复用后台管线的原生结构化输出；**不要求主模型硬输出严格 JSON** | [P1§7.1][E][A:模型调用约束§4][I1] |
| **R3** | 脸资产与成长阶数不一致：真实是 `fatfish` 位图 + 4 阶，Phase 1 是盆栽 SVG + 5 形态 | 产品 | 是否接受「生产头像 fatfish / 表演态预览参数化盆栽」双轨；是否把 S4 统一为 `dormant` 布尔；品牌命名（bonsai vs 大肥鱼） | [F:face/skins.tsx:L22-30][F:face/frames.ts:L37-49][F:OnboardingFlow.tsx:L196][P1§7.2-7.3] |
| **R4** | ChatChrome 提升为全局栏（B1）会改变对话页 DOM 层级 | 前端 + 产品 | 确认接受全局单栏 44px；确认双层页头方案不可取 | [F:ChatPane.tsx:L288][F:AppShell.tsx:L51-61][P1§5.2] |
| **R5** | Onboarding 题目数权威在 Rust `onboarding_status`（下发 5 题） | Rust + 产品 | 改为下发 3 题，或加 `max_questions` 参数；前端 slice 会与后端不一致 | [F:OnboardingFlow.tsx:L5,L60][P2§3.1] |
| **R6** | 窗口级贴边、托盘找回、多窗口收敛 | Rust | 本期按 `[P2§5.2-L186]` 非 MUST；无法从前端代码证实是否已实现 | [P2§5.2][I5][I6] |
| **R7** | 危机热线号码与年龄门槛文案由 Rust `onboarding_status` 下发，前端硬编码仅兜底 | Rust + 产品/合规 | 精简到 3 步后热线展示不得被折叠或跳过；号码变更须同步 Rust 权威源 | [F:OnboardingFlow.tsx:L5,L248-271][P2§3.1][E] |
| **R8** | 约 50 处 `text-[Npx]` 硬编码阻断「6 级字号」全量收敛 | 前端 + 产品 | 是否本期做机械清扫（M0.5）；需 420×480 视觉回归，避免只改 token 却留下 11 种字号 | [P1§4.1][P1§8-P0][F:chromeClasses.ts:L57,L60,L106,L115] |
| **R9** | `theme-ink` Tailwind variant 只匹配 `data-theme="ink"` | 前端 | 新增独立 `moss-ink` id 会需要新 variant + 迁移；**建议保留 id `ink` 只换 vars** | [T:L124-127][P1§3.3] |

### 8.2 质量门诚实标注

- **本阶段未执行任何命令**：任务明确为「方案设计、不改源文件」，因此 `pnpm check` / `npx tsc --noEmit` / `npm run test` / `npm run lint` 均为**后续实施阶段的验收命令**，此处没有实测结果，**不声称通过**。
- **无法本机验证的项**：①Rust 侧 `privacy_status` / 受限解码尚未实现，M2/M3 的 Rust 质量门无法现在跑；②桌面宠物窗口能力（R6）需真机 L3 清单 [`docs/zh/runbook-l3-acceptance/v1`](A:§5)，不能在 WebView 预览中证实。
- **工作树现状**：`git status` 显示 `src-tauri/src/dialogue/` 下存在**非本方案产出**的未提交改动/新文件（`local_honesty.rs` 等）。M2/M3 动 Rust 前须先确认该基线并跑一次完整 `pnpm check`，避免把他人未完成改动当基线。
- **测试改动纪律**：`tests/ChatChrome.test.tsx:L42-46` 的断言因 B1 必须更新为「导航区 4 项 + chat-only 区 2 项」，属于**随结构变更同步更新**，不是删测试/弱化断言 [A:§5]。
- **变更最小化**：M0 的 token 改动与 M0.5 的字号清扫**分两个 diff**；M1 的路由与 M2 的状态机不混提；新增依赖/抽象层一律不做 [A:§6]。

---

*本文档为 Phase 3 前端落地与性能方案；只做设计，不修改任何项目源文件。所有决策可追溯到 Phase 1/2 章节、竞品洞察与真实代码行号。供主理人汇编最终交付。*
