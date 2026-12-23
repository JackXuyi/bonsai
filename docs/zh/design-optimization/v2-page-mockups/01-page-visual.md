# bonsai 逐页视觉规范 · Phase 1（页面级）

> 产出：视觉设计架构师（frontend-design-architect） · 日期：2026-12-12
> 上游：`02-visual-direction.md`（Phase 1 视觉方向，token/字号/组件基线）、`01-competitor-brief.md`（含 9 张竞品截图）、`page-brief.md`（真实页面清单）、`design/ui-mockup.html`（视觉基线）、`frontend/src/app/**` + 关键组件源码（现状核验）
> 性质：**设计稿实现规格**，非生产代码；可适度超前于当前代码，凡超前处均标「提案」。
> 约束：严格继承上轮 token（暖米纸 + 盆栽绿、moss 默认、绿本机/陶土离机、6 级字号、描边 `#d4ccb8`、毛玻璃仅浮层），**不重开色系议题**。

**证据标记**：`[VD:§]` = `02-visual-direction.md` 章节；`[CB:截图名]` = `01-competitor-brief.md` 竞品截图；`[S:文件]` = 源码核验；`[D:L##]` = `ui-mockup.html` 行号。

---

## 0. 结论先行

**一句话核心结论**：九个页面不新增任何色值，全部复用 Phase 1 token；本轮把「暖纸 + 盆栽绿」从全局皮肤**下沉为每个页面的可验证状态语言**——对话页靠 PrivacyChip + 底部模型条让隐私一眼可辨，「它」页靠 4 对极性 × 3 档 + 5 形态把表情/成长变成可读输出，记忆/设置/链路页靠细线与留白在 520×560 内做减法，全局浮层统一用毛玻璃 + focus 环。

### 视觉改动最大的 3 页（供主理人快速抓重点）

| 排序 | 页面 | 为什么改动最大 | 主要证据 |
|---|---|---|---|
| 1 | **「它」页 `/face`** | 从「跳设置」升级为真实页：7 平铺胶囊 → 4 极性 × 3 档强度 + 表演/陪伴双态 + 5 形态时间线 + 人格卡，几乎整页重做 | [VD:§7] [CB:live2d-desktop-companion.jpg] [CB:local-waifu-companion.png] |
| 2 | **对话页 `/`** | 顶栏加 PrivacyChip、消息气泡分本地/云端/工具/审批四态、Composer 加底部模型状态条与运行模式分段，密度重构 | [VD:§3.4][VD:§6.3] [CB:jan-offline-gdpr.webp] [CB:lm-studio-chat.png] |
| 3 | **记忆页 `/memory`** | 从「跳设置」升级为真实页：搜索 + 分类徽章 7→4 + 事实/事件卡片流 + 来源反查 + 隐私态，改单列信息架构 | [VD:§5.3] [CB:rewind-memory-timeline.png] [CB:local-waifu-companion.png] |

### 全局继承清单（不重开，仅引用）

| 维度 | 继承结论 | 出处 |
|---|---|---|
| 主题 | 默认 `moss`，新增暖调 `moss-ink`；保留 `ink` 名向后兼容 | [VD:§3.2][VD:§3.3] |
| 描边 | `--line #D4CCB8`（1.56:1）、`--line-soft rgba(60,50,30,.08)` | [VD:§3.1] |
| 隐私双通道 | `--privacy-local #4C8C2B` / `--privacy-cloud #B0782A` / `--privacy-idle #8E8871`（深色 `#8FBF6B`/`#E2B25C`） | [VD:§3.4] |
| 6 级字号 | XS11 / SM12 / MD13 / SUB14 / LG16 / XL20，禁 9–10px、禁 700 字重 | [VD:§4.1] |
| 圆角三档 | 控件 6px / 卡片 10px / 模态浮层 14px | [VD:§5.2] |
| 阴影三档 | `shadow-1` 控件 / `shadow-2` 卡片 / `shadow-3` 模态 | [VD:§5.2] |
| 间距 | `s1–s6` = 4/8/12/16/24/32，卡片间距统一 `gap-s3` | [VD:§5.1] |
| 毛玻璃 | 仅浮层（modal/toast/状态胶囊/吸顶），`@supports` 回退纯色 | [VD:§3.1][VD:P3] |
| 焦点 | 所有可交互 `:focus-visible` + `shadow-focus`，行内图标必带 `aria-label` | [VD:§6][VD:P0] |
| 断点 | 520×560 基准；420×480 收缩（侧栏 68px / 卡片 padding 降 s3 / 字号不降）；>900px 设置索引两列；禁横向滚动 | [VD:§5.3] |

> **收缩总则（每页通用，逐页不再重复）**：≤440px 宽时——页头 `px-s4→px-s3`、卡片 padding `s4→s3`、大脸 `150→120px`、徽章「更多 N」阈值提前、分段控件改横滚；**字号永不缩小**（11px 硬下限）；高度 ≤500 时——空态上下留白 `s6→s4`、消息首屏预览行由 3 行降 2 行、Composer 文本域 max-height `160→120px`。

---

## 1. 跨页统一组件视觉规范补充

> Phase 1 [VD:§6] 已覆盖按钮/卡片/徽章/开关/输入框/分段/模态/Toast/状态指示；**此处仅补充逐页会引用、但 Phase 1 未单列的新组件**。已覆盖组件一律回引 [VD:§6]，不再重复数值。

| 补充组件 | 规格（token） | 默认 / 悬停 / 聚焦 | 状态与语义色 | 依据 |
|---|---|---|---|---|
| **PrivacyChip（页头胶囊）** | h24，radius pill，`px-s2 gap-s1`；图标 14px + 文字 XS11；1px 语义色边 + 语义 wash | 点击展开面板；hover 边框加深一档；focus `shadow-focus` | 本地=绿实线+叶图标；云端=陶土双线+云图标；未就绪=灰虚线；降级=`--danger` | [VD:§3.4][VD:§6.3][CB:jan-offline-gdpr.webp] |
| **模型状态条（底部）** | h28，贴 Composer 下沿或页面底；`--bg-sunk` 底 / 1px `--line-soft` 上边；`tabular-nums` XS11 | 非交互信息条；点击模型名跳 `/settings?section=model` | 本机绿点 / 云端陶土点；速率/上下文 `--faint`（禁正文） | [CB:lm-studio-chat.png] |
| **工具调用卡（消息内）** | radius 10px，1px `--line`，`bg-card`，`px-s3 py-s2`；左侧 3px 语义竖条 | 可点展开详情；hover 边框转 `--accent` | 成功=`--ok` 竖条；远程=陶土竖条 + 「参数出设备」`--warn` 小标 | [VD:§6.2][S:ToolTurnDetails.tsx][CB:jan-local-llm-ui.webp] |
| **审批条（InlineApprovalBar）** | dock 态贴 Composer 上；toast 态底部非模态 pill；h auto（≤96px），radius 10/14，`--card` + `shadow-2` | 「允许本次」为主按钮并自动聚焦；「本会话允许」ghost；「拒绝」ghost；Esc=拒绝 | 远程调用陶土点标注；超时 60s 转「已过期」`--faint` + 单一「知道了」 | [VD:§6.1][S:InlineApprovalBar.tsx] |
| **来源/情绪标签行** | 气泡下方 XS11，`--faint`；图标（非 emoji）+ 短标签 | 可点下钻 `/trace` 时 hover 转 `--accent-ink` | 结构化情绪「叶动·好奇(微)」；工具来源图标 + 会话名 | [VD:P4][VD:§7.1][S:bubbleClasses.ts] |
| **时间线节点** | 竖线 1px `--line`，节点 10px 圆点（2px 语义描边 + 语义填充），卡 radius 10px | 节点卡可展开；hover 边框 `--accent` | 见逐页 `/trace` 状态色表 | [VD:§3][S:traceClasses.ts][CB:rewind-memory-timeline.png] |
| **人格/ polarity 选择器** | 轨道 h32 radius 9 `--bg-sunk`；每轴 3 档 pill；选中 `--accent-wash` + `--accent` 边 + `--accent-ink` 字 | 键盘左右键切档；focus `shadow-focus` | 负极/正极不靠颜色区分（靠标签文字 + 位置），避免色觉依赖 | [VD:§7.1][VD:P4] |

---

## 2. 对话页 `/`（chat）· 一级入口 1

### 2.1 布局结构（520×560 / 420×480）

```
┌─ 520×560 ─────────────────────────────────┐
│ 顶栏 ChatChrome  h44  px-s3                │  ← PrivacyChip 嵌此（提案）
│ [≡] 会话标题…………………  [⚙设置] [▤产物]     │
├────────────────────────────────────────────┤
│ 消息流 scroll  flex:1  px-s4  gap-s4       │
│   ┌ user 气泡 ┐(右,绿)                     │
│        ┌ bot 气泡 ┐(左,卡)                 │
│        来源/情绪标签行 XS                  │
│        ┌ 工具调用卡 ┐  ┌ 审批卡 ┐          │
│                              [↓回到最新]   │
├────────────────────────────────────────────┤
│ Composer dock  px-s4  pt-s2 pb-s3          │
│  [审批条(可选)]  [🐾偷看脸]                 │
│  ┌ textarea 自适应 40–160 ───────┐ [↑发送] │
│  [Ask|Plan|Do] [/技能] [工具]  [模型▾]      │
│  ── 模型状态条 h28（提案）──────────────    │
└────────────────────────────────────────────┘
```

| 区域 | 尺寸 | 位置 | 内容 | 现状/提案 |
|---|---|---|---|---|
| 顶栏 | h44 `h-touch` `px-s3` | 固定顶部 | ≡会话 / 标题(ellipsis) / ⚙设置 / ▤产物；**提案嵌 PrivacyChip** | 现状 [S:ChatChrome.tsx]；PrivacyChip 提案 |
| 消息流 | `flex:1` `px-s4 pb-s3 pt-s4` `gap-s4`，细滚条 1.5px | 顶栏下 | user/bot 气泡 + 来源行 + 工具卡 + 审批卡 | 现状 [S:ChatPane.tsx:L28] |
| 会话抽屉 | 宽 `min(320px,78vw)`，左滑入 + scrim | 覆盖消息流左侧 | 会话列表/新建/改名/归档/删除；busy 时全灰 | 现状 [S:SessionDrawer.tsx] |
| Composer | dock，`px-s4` | 底部固定 | textarea 40–160 / 运行模式 / 技能 / 工具 / 模型 / 发送 | 现状 [S:Composer.tsx] |
| 模型状态条 | h28（提案） | Composer 下沿 | 模型短名 + 隐私点 + 速率/上下文 | 提案（对齐竞品） |

**420×480 收缩**：抽屉宽降至 `min(280px,86vw)`；运行模式三段保留、技能/工具文字标签缩为纯图标 + tooltip；textarea max-height 160→120；模型状态条与 Composer 合并为一行（省 28px）。

### 2.2 视觉规格

| 组件 | 尺寸/圆角/边框 | 底/字（token） | 文字层级 | 依据 |
|---|---|---|---|---|
| 顶栏 | h44，底 1px `--line-soft` | `--bg` / 标题 `--ink` MD13 600 | 标题 MD13 600；按钮图标 16px `--muted` | [S:chromeClasses.ts:L36] |
| PrivacyChip | h24 pill，`px-s2` | 语义 wash / `--accent-ink` XS | XS11 | [VD:§6.3] |
| 用户气泡 | `max-w min(84%,580px)`，radius 16px + 右下 6px，`px-[15px] py-[11px]` | **现状** `--accent` 底白字；**提案** `--accent-solid #407A26` 底 `--on-accent`（白字 5.21:1） | MD13 / 行高1.55 | [S:bubbleClasses.ts][VD:§3.1] |
| bot 气泡 | `max-w min(88%,640px)`，radius 16px + 左下 6px，1px `--line` | `--card` / `--ink`；主动态 `--accent-wash` 6% 混色边；预测态 `--warn` 7% 混色边 | MD13 | [S:bubbleClasses.ts] |
| 来源/情绪行 | 气泡下 `mt-s1`，XS11，`--faint` | 图标优先，禁 emoji | XS11 | [VD:§7.1] |
| 工具调用卡 | radius 10px，左 3px 语义竖条 | `--card`，`shadow-2` | 标题 SUB14；参数 XS mono | [VD:§6.2] |
| Composer 输入 | h40→160，radius 10px，1px `--line` | `--card` / `--ink`；focus 边 `--accent`+`shadow-focus` | MD13 | [VD:§6.2] |
| 运行模式分段 | 轨道 h32 radius 9 `--bg-sunk`；选中 radius 7 `--card`+`shadow-1` | 未选 `--muted` XS；选中 `--ink` 600 | XS11 | [VD:§6.2] |
| 发送按钮 | 40×40 radius 10 | `--accent-solid` / `--on-accent` | 图标 16px | [VD:§6.1] |
| 模型状态条 | h28，上边 1px `--line-soft` | `--bg-sunk` / `--muted` XS `tabular-nums` | XS11 | [CB:lm-studio-chat.png] |

### 2.3 状态呈现

| 状态 | 气泡/组件表现 | 颜色 | 图标约定 |
|---|---|---|---|
| 默认本地 | 用户气泡绿底；页头绿胶囊「本地 · qwen3.5:2b」 | `--privacy-local #4C8C2B` | 叶形 |
| 默认云端 | 页头**陶土双线**胶囊「云端 · DeepSeek · 数据离机」+ 内容顶 2px 陶土细线 | `--privacy-cloud #B0782A` | 云形 |
| 加载中 | bot typing 气泡三点跳动（`typing-bounce`）；历史读取 `StatePanel kind=loading` | `--accent` 点 | 三点 |
| 空态 | 居中陪伴脸 `120–150px` + 标题 XL20 + 副文 SM12 `--muted` + 3 条开场 pill | `--ink`/`--muted` | 参数化盆栽脸 |
| 错误/失败 | bot 气泡下 `turn-failure` 行 + 「重试」按钮；历史错误 `StatePanel kind=error` | `--danger #A33B2B` | ⚠ 图标（非 emoji） |
| 聚焦 | textarea/按钮 `:focus-visible` | `shadow-focus` | — |
| 禁用 | busy 时发送/运行模式/抽屉操作 `opacity .45` | `--faint` | — |

### 2.4 竞品借鉴

| 截图 | 借鉴什么 | 小窗适配 |
|---|---|---|
| `jan-offline-gdpr.webp` | 左下 **Offline Mode 常驻标识** + 三点式承诺 → 坐实 PrivacyChip 常驻、本地态一眼可辨 | 不做三行文案，压缩为 h24 胶囊 + 展开面板承载三点承诺 |
| `lm-studio-chat.png` | 底部**模型/速率/上下文状态条** → 模型状态条提案 | 常驻细条而非弹窗；XS11 `tabular-nums`，仅一行 |
| `jan-local-llm-ui.webp` | 右侧**线程设置抽屉按需展开** → 会话抽屉 / 工具详情走抽屉不占常驻 | 抽屉宽 ≤78vw，busy 时禁止切换 |
| `live2d-desktop-companion.jpg` | 气泡贴角色显示、角色独立于对话窗 → Composer 角落「偷看脸」注视感 | 不做高饱和 3D；保留 24px 参数化脸贴输入区右上角 |

### 2.5 现状 vs 提案

| 项 | 现状（源码） | 本轮提案 |
|---|---|---|
| 顶栏 | ChatChrome 只有 ≡/标题/设置/产物 [S:ChatChrome.tsx] | **新增** PrivacyChip（绿本机/陶土离机 + 展开面板） |
| 用户气泡 | `--accent #4c8c2b` 白字 4.12:1 未达 AA [S:bubbleClasses.ts] | 改 `--accent-solid #407A26` 白字 5.21:1 |
| 来源行 | 已用图标 + stanceMark [S:bubbleClasses.ts] | 统一为「图标 + 结构化情绪短标签」，去残留 emoji |
| 模型状态 | ModelChip 在 Composer 内 [S:ModelChip.tsx] | **新增**常驻底部状态条（隐私点 + 速率/上下文） |
| 消息气泡分态 | 已有 proactive/prediction/typing 变体 | **新增**「工具调用卡」「审批卡」两态视觉规范 |

---

## 3. 「它」页 `/face`（提案真实页）· 一级入口 2

> 现状 `/face` = `SettingsRedirect(section=presence)` [S:app/face/page.tsx]；本轮**提案改为真实页**，承载人格 + 表情 + 成长。

### 3.1 布局结构

```
┌─ 520×560 ─────────────────────────────────┐
│ 顶栏 h44  [←] 它 · 阿盆        [表演态▾]   │
├────────────────────────────────────────────┤
│ 表演舞台  h≈180  居中                      │
│        ┌ 150px 参数化盆栽脸 ┐              │
│        情绪: 好奇(微) · S2成形             │
│  叶动  [O][O][O]  ← 瞬态事件图标行          │
├────────────────────────────────────────────┤
│ 极性选择器  4 行 × 3 档                    │
│  愉悦  [不快][平静●][愉快]                 │
│  警觉  [困倦][平静●][警觉]                 │
│  亲疏  [退避][平静●][亲近]                 │
│  好奇  [倦怠][平静●][好奇]     强度:微显强 │
├────────────────────────────────────────────┤
│ 成长时间线  S0—S1—S2●—S3—S4（横滚）       │
│  人格卡（宪法/语气/关系）  1 行摘要         │
└────────────────────────────────────────────┘
```

| 区域 | 尺寸 | 位置 | 内容 | 现状/提案 |
|---|---|---|---|---|
| 顶栏 + 模式切换 | h44 | 固定 | 标题 + 陪伴态/表演态分段 | 提案 |
| 表演舞台 | h≈180（收缩 140） | 上 | 150px（收缩 120）脸 + 情绪/形态标注 + 瞬态图标 | 现状脸 SVG [D:L283–295]；标注提案 |
| 极性选择器 | 4 行 × h36 + 强度条 | 中 | 4 轴 × 3 档 | 提案（现状是 7 平铺胶囊 [D:L298–300]） |
| 成长时间线 | h≈64 横滚 | 下 | 5 形态节点 | 现状 5 胶囊 [D:L302]；改时间线 |
| 人格卡 | h≈72 摘要 | 底 | 宪法要点/语气/关系 | 提案 |

**420×480 收缩**：舞台 150→120px；极性 4 行改 2×2 紧凑网格或纵向滚动；成长条横滚保留；人格卡折叠为单行「熟络 · R1 · 不用 emoji」。

### 3.2 视觉规格

| 组件 | 规格 | 底/字 | 文字层级 | 依据 |
|---|---|---|---|---|
| 表演脸 | 150×150 SVG，5 参数可控（`eyeScaleY`/`mouthPath`/`leafTilt`/`leafHueStep`/`bounceY`），180ms ease-out | 叶色 `--leaf` / `--leaf-light` / `--leaf-dark` | 标注 XS11 `--faint` | [VD:§7.2][D:L283–295] |
| 极性选择器 | 轨道 h32 radius 9 `--bg-sunk`；档 pill radius 7；选中 `--accent-wash`+1px `--accent` | 未选 `--muted`；选中 `--accent-ink` 600 | XS11 | [VD:§7.1][VD:§6.2] |
| 强度条 | 3 档 pill（微/显/强），选中态同上；强度映射形变 0.4/0.75/1.0 | 同上 | XS11 | [VD:§7.1] |
| 成长节点 | 圆点 10px + 连接线 1px `--line`；当前节点实心 `--accent` | 已达 `--accent` / 未达 `--line` | 阶段名 XS11；数字 XL20（阶段大数） | [VD:§7.3][VD:§4.1] |
| 人格卡 | radius 10px 1px `--line` `px-s3 py-s2` `shadow-2` | `--card` / `--ink` | 标题 SUB14；值 SM12 `--muted` | [VD:§6.2] |

> **双模式**：陪伴态=侧栏/顶栏 48px 小脸 + 8px 心情点，无气泡常驻、忙碌静音；表演态=显式进入本页 150px 大脸 + 极性网格，**预览不改真实状态**（保留 [D:L297] 演示语义）。[VD:§7.1][VD:P5]

### 3.3 状态呈现

| 状态 | 脸表现 | 颜色/参数 | 依据 |
|---|---|---|---|
| 默认/陪伴 | 48px 小脸 + 8px 心情点（2px 白描边） | 极性定色、强度定环宽 | [VD:§6.3] |
| 表演预览 | 大脸按选择实时形变 | `eyeScaleY 0.7/1.0/1.25`；`mouthPath Q100 78/85/90`；`leafTilt ±8°` | [VD:§7.2] |
| 瞬态事件 | 被搭话/思考/得意，独立小图标 1.5–2s，不污染网格 | `--accent-ink` 图标 | [VD:§7.1] |
| 成长 | S0 芽→S1 分叉→S2 基线→S3 花+苔→S4 降饱和 30% 闭眼 | S1→S3 唯一允许功能渐变 `linear-gradient(135deg,--leaf-light,--leaf-dark)` | [VD:§7.3] |
| 聚焦/禁用 | 选择器 `:focus-visible` `shadow-focus`；预览态不改真实数据用 `--faint` 说明「演示」 | — | [VD:§6] |

### 3.4 竞品借鉴

| 截图 | 借鉴什么 | 小窗适配 |
|---|---|---|
| `live2d-desktop-companion.jpg` | 表演态独立形象 + 气泡贴角色 → 验证双模式必要性 | **刻意避开**高饱和 3D；用参数化 SVG + 暖绿 |
| `local-waifu-companion.png` | 右侧角色属性面板 + 关系等级/成长看板 → 人格卡 + 成长时间线 | 不做常驻三栏，角色面板收进本页 |
| `cherry-studio-workstation.png` | 能力/属性以卡片网格组织 → 人格卡视觉秩序 | 单列卡片，不做大窗网格 |

### 3.5 现状 vs 提案

| 项 | 现状 | 提案 |
|---|---|---|
| 路由 | `/face` → 设置·形象 [S:app/face/page.tsx] | **改真实页** |
| 表情选择 | 7 个同级胶囊 [D:L298–300] | 4 极性 × 3 档 + 瞬态遮罩 |
| 形态 | 5 胶囊无 SVG 差异 [D:L302] | 5 形态绑定 SVG 属性差异 + 时间线 |
| 脸 | fatfish 位图为生产头像 [page-brief] | **生产头像不动**；参数化 SVG 仅本页预览 |

---

## 4. 记忆页 `/memory`（提案真实页）· 一级入口 3

> 现状 `/memory` = `SettingsRedirect(section=memory)` [S:app/memory/page.tsx]；本轮**提案改为真实页**。已有记忆组件可复用：`MemoryOverview`/`CountBadges`/`EventList`/`FactsPrefsList`/`PredictionCard` [S:components/memory/*]。

### 4.1 布局结构

```
┌─ 520×560 ─────────────────────────────────┐
│ 顶栏 h44  [≡] 记忆           [🔒本地 ●]    │  ← PrivacyChip 隐私态
│ 搜索框 h40  「问过去：搜一件小事…」 [⌕]    │
├────────────────────────────────────────────┤
│ 分类徽章行（首屏 4 + 更多3）               │
│  [事件128][事实34][偏好12][边界5] [更多3▾] │
├────────────────────────────────────────────┤
│ 卡片流 scroll  gap-s3                     │
│ ┌ 最近事件 ────────────── 按 kind 分组 ┐  │
│ │ dialogue  今天14:02「看今天的会」  ↗  │  │← 来源反查
│ │ disagreement 昨天 顶嘴（没顺着你）     │  │
│ ├ 事实/偏好 ───────── 夜间整理抽取 ────┤  │
│ │ fact  周末10点后开工 (0.8)             │  │
│ │ boundary 不准记：工资具体数额          │  │
│ ├ 预测卡 ─────────── 48h 反馈窗 ────────┤ │
│ └──────────────────────────────────────────┘
│ [整理记忆]  [忘记全部…]                    │
└────────────────────────────────────────────┘
```

| 区域 | 尺寸 | 位置 | 内容 | 现状/提案 |
|---|---|---|---|---|
| 顶栏 | h44 | 固定 | 标题 + PrivacyChip（隐私态） | 提案 |
| 搜索框 | h40 radius 10 | 顶栏下 | 「问过去」检索 | 提案（借鉴 Rewind） |
| 分类徽章 | 一行，首屏 4 | 搜索下 | 事件/事实/偏好/边界 + 更多3 | 现状 7 徽章 [D:L336–339] → 提案 4 |
| 卡片流 | `flex:1` `gap-s3` | 中 | 事件卡/事实卡/预测卡，每条带来源反查 | 现状已有组件；布局提案 |
| 操作区 | h≈40 | 底 | 整理记忆 / 忘记全部（两段确认） | 现状 [D:L359–362] |

**420×480 收缩**：徽章「更多3」默认折叠；卡片内来源反查图标保留、文字缩 XS11；搜索框与徽章行 sticky 吸顶（滚过 2 屏时显细分割）。

### 4.2 视觉规格

| 组件 | 规格 | 底/字 | 文字层级 | 依据 |
|---|---|---|---|---|
| 搜索框 | h40 radius 10 1px `--line` | `--card` / `--ink`，placeholder `--faint` | MD13 | [VD:§6.2] |
| 分类徽章 | h20 pill `px-s2` | `--bg-sunk` / `--muted`，计数 `--ink` 600 | XS11 | [VD:§6.2] |
| 记忆卡 | radius 10px 1px `--line` `px-s3 py-s2` `shadow-2` | `--card` / `--ink` | 标题 SUB14；正文 SM12；kind XS mono `--faint` | [VD:§6.2] |
| 来源反查 | 行尾图标按钮 24×24 | 无底 `--muted`；hover `--accent-ink` | 图标 + `aria-label` | [VD:P0][CB:local-waifu-companion.png] |
| 派生事件 | 斜体 + `--faint`，与真实事件区分 | `font-style: italic` | XS11 | [D:L126][D:L346] |
| 隐私态 | 页头胶囊 + 内容顶陶土细线（云端时） | `--privacy-cloud` | XS11 | [VD:§3.4] |

### 4.3 状态呈现

| 状态 | 表现 | 颜色 | 依据 |
|---|---|---|---|
| 默认 | 事件卡白底、kind 左列 mono XS | `--card`/`--faint` | [D:L341–348] |
| 悬停/聚焦 | 卡片 hover 边框 `--accent`；来源按钮 focus `shadow-focus` | `--accent` | [VD:§6.2] |
| 加载 | 骨架卡 `--bg-sunk` shimmer（`ui-shimmer`），不闪烁 | `--bg-sunk` | [VD:§8 P2] |
| 空态 | 居中图标 + 「还没有可回忆的事」+ 引导语 | `--muted` | [VD:§8 P2] |
| 错误 | 读取失败条 + 重试 | `--danger` | [VD:§3.1] |
| 隐私 | 云端时全页顶部 2px 陶土线 + 胶囊陶土；本地绿 | `--privacy-*` | [VD:§3.4] |

### 4.4 竞品借鉴

| 截图 | 借鉴什么 | 小窗适配 |
|---|---|---|
| `rewind-memory-timeline.png` | 顶栏搜索 + 时间线 + 内容卡片 + 来源标记 → 搜索 + 卡片流 + 来源反查 | **单列**，不做多列瀑布；顶栏搜索收一行 |
| `local-waifu-companion.png` | Memory Book 每条可溯源/可编辑/可删 + 关系可视化 → 来源反查 + 隐私态 | 不做恋爱化关系等级；仅保留「理解准确度」语义 |
| `jan-offline-gdpr.webp` | 隐私承诺可见 → 记忆页隐私态一眼可辨 | 用胶囊 + 顶细线，不占卡片 |

### 4.5 现状 vs 提案

| 项 | 现状 | 提案 |
|---|---|---|
| 路由 | `/memory` → 设置·记忆 [S:app/memory/page.tsx] | **改真实页** |
| 徽章 | 7 个常驻 [D:L336–339] | 首屏 4 + 更多3 |
| 记忆组件 | 已有 MemoryOverview 等 [S:components/memory/*] | **复用**，重排为单列卡片流 |
| 来源反查 | 现仅 kind 文本 [D:L343] | **新增**行尾下钻图标 |
| 搜索 | 无 | **新增**「问过去」搜索框 |

---

## 5. 设置页 `/settings` · 一级入口 4

### 5.1 布局结构（rail + 分区，全局最复杂页）

```
┌─ 520×560 ─────────────────────────────────┐
│ 顶栏 h44  [≡] 设置                        │
│ ── 分区 chips 横滚（≤719px）/ rail ≥720 ── │  ← 小窗用 chips 代 rail
│ [形象][人格][记忆][模型][工具策略]… →      │
├────────────────────────────────────────────┤
│ 分区头  kicker XS / 标题 LG20 / blurb SM12 │
│  L3 tabs  [人格][关系与能力][画像]         │
├────────────────────────────────────────────┤
│ 分区内容 scroll  gap-s4                   │
│  设置卡片 radius10 1px --line shadow-2     │
│   [设置项 K]  [开关/分段/按钮 V]           │
└────────────────────────────────────────────┘
```

| 区域 | 尺寸 | 位置 | 内容 | 现状/提案 |
|---|---|---|---|---|
| 分区导航 | ≥720px rail 184px；≤719px chips 横滚 [S:chromeClasses.ts:L124–137] | 内容上 | 4 组 15 分区 | 现状 |
| 分区头 | kicker XS / 标题 LG20 / blurb SM12 | 固定 | 分区元信息 | 现状 [S:chromeClasses.ts:L142–152] |
| L3 tabs | h32 radius 11 轨道 | 分区头下 | 二级 tab（如人格 3 tab） | 现状 |
| 内容 | `flex:1` gap-s4 `px-[22px]` | 中 | 设置卡片流 | 现状 |

**15 分区（4 组）**[S:lib/settingsSections.ts]：我与它（形象/人格/记忆）· 智能（模型/Skill/MCP）· 权限与安全（工具策略/连接器/感知与边界/工具审计）· 系统（外观/数据/运行/诊断/关于）。

**420×480 收缩**：rail 本就隐藏用 chips；分区头标题 LG20→SUB14（收缩时降一级但仍在 6 级内）；L3 tabs 横滚；卡片 padding s4→s3；一屏只显一个设置分组。

### 5.2 四个高频分区视觉（重点展开）

| 分区 | 核心视觉 | 组件 | 状态色 | 依据 |
|---|---|---|---|---|
| **人格 persona** | 人格卡「宪法要点/语气档/表情形态/表达规范」K-V 行；关系 R1–R7 用进度点阵而非恋爱化星级 | 开关 + 语气分段（直说/委婉/别猜） | 底线项 `--warn` 小标；关系 `--accent` | [D:L316–322][CB:local-waifu-companion.png] |
| **模型 model** | 本地/云端 ptabs 分段；已装模型 2 列卡（选中 `--accent` 边 + inset）；下载行 h4 进度条；云端 opt-in 警示条 | ptabs / 模型卡 / 下载条 / warnbox | 默认选中 `--accent-solid`；思维链不可关 `--warn` tag；警示条 `--warn-wash` | [D:L368–417][VD:§6.2] |
| **工具策略 policy** | 三档授权卡（始终/本次/拒绝）+ Ask 与预算；档位预设用 radio 卡，选中 inset `--accent` | 分段 / 开关 / 预算数值 mono | 始终=`--accent`；本次=`--warn`；拒绝=`--faint` | [CB:dsh-pet-settings.jpg][CB:cherry-studio-workstation.png] |
| **感知与边界 sense** | 感知范围开关组 + 边界清单 + 计划进度；依赖渐进显示（关闭感知则子项虚线禁用） | 开关 / 清单 / 状态胶囊 | 开=`--accent-solid`；依赖禁用虚线边 + `aria-disabled` | [CB:dsh-pet-settings.jpg][VD:§6.2][I4] |

> 四分区共用「页面标题→分类标题→设置卡片→设置项」固定层级，依赖项渐进显示、隐藏项重算分隔线 [I4][VD:§2]。

### 5.3 状态呈现

| 状态 | 表现 | 颜色 |
|---|---|---|
| 默认 | 设置卡白底 1px `--line` | `--card` |
| 悬停 | 行 hover `--accent-wash` 70% 混色 | `--accent-wash` |
| 聚焦 | `shadow-focus`；选中行 `inset 0 0 0 2px --accent` | `--accent` |
| 加载 | 模型测试「切换中…」spinner（`ui-spin`） | `--accent` |
| 禁用/依赖 | 虚线边 + `aria-disabled` + 说明 | `--faint` |
| 错误 | 测试连接失败行 `--danger` + 文字 | `--danger` |
| 危险操作 | 「忘记全部」两段确认，`danger-ghost` | `--danger` |

### 5.4 竞品借鉴

| 截图 | 借鉴什么 | 小窗适配 |
|---|---|---|
| `dsh-pet-settings.jpg` | 分类标题→设置卡→设置项固定层级 + 气泡/动作开关 → 感知与边界开关组、低打扰开关 | 小窗用 chips 代 rail；开关 36×20（触控 44 由外层承载） |
| `cherry-studio-workstation.png` | 三档授权 + Marketplace 集中入口 → 工具策略三档卡 | 用 radio 卡而非大窗网格 |
| `lm-studio-dark.png` | 深色极窄侧栏 + 大留白 → `moss-ink` 对齐 | 暖墨绿非冷灰蓝 |

### 5.5 现状 vs 提案

| 项 | 现状 | 提案 |
|---|---|---|
| 双栏壳 | SettingsWorkspace + rail/chips 已实现 [S:settings/page.tsx] | **保留**，仅视觉微调 |
| 15 分区 | 已定义 [S:lib/settingsSections.ts] | **保留**，不新增分区 |
| 分段/开关/卡 | 已有 chromeClasses/settingsClasses | 统一到 Phase 1 token（6px 控件边、focus 环） |
| 危险确认 | 已有两段式 [D:L677–682][S:SessionDrawer] | 文案统一「连带清掉生成记录」 |

---

## 6. 工具策略 `/tools`（保留跳转）

- **现状**：`/tools` = `SettingsRedirect(section=policy)` [S:app/tools/page.tsx] → 落到 `/settings?section=policy`。
- **本轮决策**：**不单列页面**，保留跳转。视觉规范完全回引 §5.2「工具策略 policy」与 [VD:§6]。
- **设计稿处理**：可在设置页 chips 中高亮「工具策略」分区作为入口示意；无需独立 wireframe。跳转触发点（如对话页工具按钮）hover tooltip 标「管理授权 → 设置·工具策略」。
- **依据**：[page-brief 真实页面清单]「`/tools` 本期不单列（保留跳转）」；[CB:cherry-studio-workstation.png] 仅借「能力卡片语义」不借布局。

---

## 7. 生成链路 `/trace`（二级页）

> 现状 `SecondaryChrome` + `TraceView` [S:app/trace/page.tsx]；turn/event 由 query 传入，消息内「查看详情」下钻进入。

### 7.1 布局结构

```
┌─ 520×560 ─────────────────────────────────┐
│ 二级顶栏 h44  [←返回]  生成链路   [空格]   │
│  副标题 事件 #128 · 0.9s (可 2 行截断)     │
├────────────────────────────────────────────┤
│ 摘要卡  radius12 1px --line               │
│  [kind徽章] [OK] [LLM] [工具数]  badges    │
│  用户输入行 / 输出行  SM12                 │
├────────────────────────────────────────────┤
│ 时间线 scroll  gap-s3                     │
│  ●──节点卡(标题+耗时+结果)  ▸可展开        │
│  │   └ 展开: prompt / 工具结果 / 计划步骤  │
│  ●──节点卡                                │
│  ●──节点卡                                │
└────────────────────────────────────────────┘
```

| 区域 | 尺寸 | 位置 | 内容 | 现状/提案 |
|---|---|---|---|---|
| 二级顶栏 | min-h44 三列网格 | 固定 | ←返回 / 标题 LG16 / 副标题 SM12 | 现状 [S:chromeClasses.ts:L65–83] |
| 摘要卡 | radius 12 `px-s3 py-s3` | 上 | badges + 输入/输出行 | 现状 [S:traceClasses.ts:L6] |
| 时间线 | 竖线 1px `--line`，节点 10px | 中 | 节点卡可展开（prompt/工具/计划） | 现状 [S:TraceTimeline.tsx] |

**420×480 收缩**：副标题 2 行截断；摘要 badges 横滚；节点卡展开详情独立滚动区（不与时间线争高）；返回按钮文字隐藏仅留 ← 图标（[S:chromeClasses.ts:L74] `max-[560px]:[&_span]:hidden` 已实现）。

### 7.2 状态呈现 —— 节点状态色（关键）

> 现状 `traceClasses.ts` 用了非 token 硬编码（`#185fa5` 蓝 / `#6d4bb0` 紫 / `#ba7517` / `#a32d2d`）[S:traceClasses.ts:L49–65]。**提案统一到 Phase 1 token**，紫色计划态改用 `--warn`/`--ink` 组合避免引入新色系。

| 节点类型 | 圆点（2px 描边 + 填充） | 徽章底/字 | token |
|---|---|---|---|
| neutral | 描边 `--faint` 空心 | `--bg-sunk`/`--muted` | 灰 |
| LLM 轮 | 描边 `--accent` 填充 `--accent-wash` | `--accent-wash`/`--accent-ink` | 绿（本机推理） |
| 工具调用 | 描边 `--accent` 填充 `--accent-wash` | 同上 | 绿 |
| 成功 ok | 描边 `--ok` 填充 `--accent-wash` | `--accent-wash`/`--accent-ink` | 绿 |
| 警示 warn | 描边 `--warn` 填充 `--warn-wash` | `--warn-wash`/`--warn` | 陶土 |
| 失败 bad | 描边 `--danger` 填充 wash | `--danger-wash`/`--danger` | 红 |
| 计划 plan | 描边 `--ink` 填充 `--bg-sunk`（**去紫**） | `--bg-sunk`/`--ink` | 墨 |

| 交互态 | 表现 |
|---|---|
| 默认 | 节点卡 1px `--line` `--card` |
| 悬停 | 可展开卡边框 `rgba(76,140,43,.45)` |
| 展开 | caret ▾，详情区 prompt/工具结果/计划步骤，`--line-soft` 分隔 |
| 下钻返回 | ←返回回对话页并定位原消息（保 eventId） |
| 空态 | `traceEmpty` 居中「还没有可追溯的链路」SM12 `--muted` |

### 7.3 竞品借鉴

| 截图 | 借鉴什么 | 小窗适配 |
|---|---|---|
| `rewind-memory-timeline.png` | 时间线 + 节点卡 + 状态标记 → 生成链路时间线 | 单列、竖线细 1px、节点展开详情独立滚 |
| `jan-local-llm-ui.webp` | 右抽屉承载参数/推理详情 → 节点下钻详情 | 详情内联展开，不开新窗 |

### 7.4 现状 vs 提案

| 项 | 现状 | 提案 |
|---|---|---|
| 页面 | TraceView 已实现 [S:app/trace/page.tsx] | **保留**结构 |
| 节点色 | 硬编码蓝/紫/红 [S:traceClasses.ts] | **统一 token**，计划态去紫 |
| 下钻 | 消息 → `/trace?event=` 已有 | 补「←返回定位原消息」视觉 |

---

## 8. Onboarding 3 步浮层

> 现状 `OnboardingFlow` 为全屏多步（age→crisis→question×5→done）[S:OnboardingFlow.tsx]；[page-brief] 定「7→3 步」。本轮视觉按**3 步**给规格（年龄门 + 边界问答合并 + 完成），保留危机拦截为不可跳过子步骤。

### 8.1 布局结构

```
┌─ 520×560 全屏遮罩 ─────────────────────────┐
│  bg-bg + 顶部径向绿晕 7%（提案渐变）        │
│  ┌ 品牌名 18px / 副文 SM12 ────────────┐   │
│  │ 进度  1/3   XS faint tabular        │   │
│  ├─ 中央卡 radius12 1px --line shadow-2 ┤   │
│  │  标题 SUB14  600                     │   │
│  │  正文 MD13  行高1.7                  │   │
│  │  选项 pill / textarea                │   │
│  │  [跳过]  [下一步/开始吧]             │   │
│  └──────────────────────────────────────┘   │
└────────────────────────────────────────────┘
```

| 区域 | 尺寸 | 内容 | 依据 |
|---|---|---|---|
| 遮罩 | `fixed inset-0` z60 `bg-bg` + 顶部径向 `--accent`7% | 沉浸引导 | [S:OnboardingFlow.tsx:L191] |
| 品牌头 | 居中 18px 650 + 副文 SM12 | 「先说清楚几件事」 | 现状 |
| 中央卡 | radius12 `px-s4 py-s5` `shadow-2` max-w-reading | 步骤内容 | [VD:§5.2] |
| 选项/输入 | pill 按钮 min-h-touch / textarea min-h72 | 选择或文本 | [VD:§6.1] |

**420×480 收缩**：卡 padding s4、顶部留白 pt-7→pt-s5、选项换行不横滚、按钮 min-h-touch 保持 44px。

### 8.2 视觉规格与状态

| 步骤 | 视觉重点 | 按钮态 |
|---|---|---|
| 1 年龄门 | 两 pill（成年/未成年）；未成年→终态页（不可绕过） | 主按钮 `--accent-solid`；次 ghost |
| 2 边界问答（合并） | 危机热线文案用 `--accent-wash` 卡 + 关键号码 `--ink` 600；底线/偏好输入 textarea | 选中 pill `--accent-wash`+`--accent` 边 |
| 3 完成 | 汇总「记住 N 条底线、M 条偏好」+ 开始吧 | 主 CTA h44 |

- 焦点：按钮 `:focus-visible` `shadow-focus`；选项选中态 `border-accent bg-accent-wash text-accent-ink` [S:OnboardingFlow.tsx:L30]。
- 错误：提交失败走 toolResult 面板，非模态打断。
- **明确避免**：不做恋爱化欢迎、不做签到、不默认开启任何主动/云端功能 [VD:P5][E]。

### 8.3 竞品借鉴

| 截图 | 借鉴什么 | 小窗适配 |
|---|---|---|
| `jan-offline-gdpr.webp` | 三点式承诺 → 完成步用「记住 N 条底线/偏好」可验证汇总 | 压缩为一行文案 |
| `dsh-pet-settings.jpg` | 分层卡片 + 状态胶囊 → 引导卡固定层级 | 3 步而非长表单 |

### 8.4 现状 vs 提案

| 项 | 现状 | 提案 |
|---|---|---|
| 步数 | age+crisis+5 question+done [S:OnboardingFlow.tsx] | **收敛 3 步**（问答合并） |
| 危机拦截 | 已是独立不可跳步 | **保留**为步2内不可跳过子段 |
| 渐变 | 已有顶部径向 7% [S:L191] | **保留**（属"有信息的"品牌渐变） |

---

## 9. 云端授权弹层 + PrivacyChip 展开面板

### 9.1 云端授权弹层（L0/L1/L2 + 撤回）

> 现状 `CloudOptinModal` + `CloudFormModal` [S:components/settings/*]，`ui-mockup.html` 已有 opt-in 模态 [D:L444–459]。

**授权三档语义**（与工具策略三档对齐 [CB:cherry-studio-workstation.png]）：

| 档 | 文案 | 视觉 | 颜色 |
|---|---|---|---|
| L0 本地 | 「只在本机」默认 | 叶图标 + 绿胶囊，无遮罩 | `--privacy-local #4C8C2B` |
| L1 本次 | 「仅这一轮」 | 陶土胶囊 + 「参数出设备」提示 | `--privacy-cloud #B0782A` + `--warn` 标 |
| L2 始终 | 「始终允许该服务」 | 陶土双线边 + 明确风险清单 | `--privacy-cloud` + `--warn-wash` 底 |

```
┌─ 浮层 modal  w≤330 radius14 --surface-glass ─┐
│  切换到云端？                    陶土云图标    │
│  ── 三点承诺(可验证) ─────────────────────    │
│  ✓ 人格卡与记忆库不出机器                      │
│  ✓ 危机拦截/年龄门禁照常                       │
│  ⚠ 这一轮文本会发到该服务商                    │
│  ── 授权档位 ────────────────────────         │
│  ( )本次   ( )始终   [撤回授权/回本地]         │
│  [还是本地]  [我知道了，切]                    │
└──────────────────────────────────────────────┘
```

| 项 | 规格 | 依据 |
|---|---|---|
| 模态 | w≤330（窗口内 360 max）radius14 `--surface-glass` + `shadow-3` + 遮罩 `rgba(28,33,26,.55)` blur2 | [VD:§6.2] |
| 风险清单 | 三点，✓=`--ok`，⚠=`--warn`；每条 SM12 | [CB:jan-offline-gdpr.webp] |
| 主 CTA | 「我知道了，切」`--accent-solid`；次「还是本地」ghost | [VD:§6.1] |
| 撤回 | 「回本地/撤回授权」ghost `--danger` 文字，两段确认 | [E] 可撤回 |

- 状态：默认未选档不激活「切」；选 L2 显示强化风险条；focus `shadow-focus`；Esc/点遮罩关闭=保持 L0。
- **420×480 收缩**：模态 w 随 `min(330px,88vw)` 收缩，三点承诺 SM12→XS11 不换行溢出；授权档位改纵向单选行；主/次 CTA 各占半宽。

### 9.2 PrivacyChip 展开面板

| 项 | 规格 |
|---|---|
| 触发 | 点页头 PrivacyChip，下方弹出浮层面板 radius14 `--surface-glass` + `shadow-3` |
| 内容 | 当前态大字（本地/云端）；三点承诺状态；模型名 + endpoint（mono）；「一键回本地」按钮 |
| 本地态 | 绿顶边；「数据不出本机」+ 绿点 |
| 云端态 | **陶土顶边 2px**；「当前数据离机」+ 云图标 + 撤回按钮 `--danger` |
| 可访问 | `aria-expanded`，Esc 收起，focus  trapped |

**竞品借鉴**：`jan-offline-gdpr.webp` —— 常驻标识 + 三点承诺直接坐实 PrivacyChip 常驻与面板内容；小窗把三点收进展开面板，页头只留胶囊。
**现状 vs 提案**：现状页头只有 7px 圆点 [D:L65–67][S:ModelChip.tsx]；提案升级为可点胶囊 + 展开面板。

---

## 10. 全局状态：Toast / 审批条 / MCP 确认弹窗

### 10.1 Toast

| 项 | 规格 | 现状/提案 |
|---|---|---|
| 形态 | pill，fixed bottom-3.5 居中，max-w80% ellipsis，`px-[13px] py-1.5` | 现状 [S:chromeClasses.ts:L17] |
| 底/字 | 浅色 `--ink`92% 底 / `--bg`字；深色反置（`--surface-glass` 提案） | 现状硬编码 `rgba(50,47,32,.92)`；提案走 token |
| 字号 | XS11（现状 11px ✓） | 保留 |
| 行为 | `aria-live="polite"` 不抢焦点；2.2s 消失；`translateY` 8px 入场 | [VD:§6.2] |

### 10.2 审批条（InlineApprovalBar）

| 项 | 规格 | 依据 |
|---|---|---|
| dock 态 | 贴 Composer 上，radius10 `--card` `shadow-2`，标题 SUB14 + 参数 XS mono + 倒计时 XS | [S:InlineApprovalBar.tsx] |
| toast 态 | 非聊天页底部非模态条，同色 | [S:AppShell.tsx:L60] |
| 按钮 | 「允许本次」主按钮自动聚焦；「本会话允许」ghost（仅 showSessionAllow）；「拒绝」ghost | [VD:§6.1] |
| 远程标注 | 陶土点 +「远程服务，参数会出设备」`--warn` XS | [VD:P1][E] |
| 超时 | 60s 转「已过期」+ 单「知道了」`--faint` | [S:InlineApprovalBar.tsx:L238] |

### 10.3 MCP 确认弹窗

| 项 | 规格 | 依据 |
|---|---|---|
| 壳 | native `<dialog>`，w `min(520px,92vw)` radius15 1px `--line` `bg-bg` `shadow-3`，backdrop `rgba(40,36,24,.24)` blur1.5 | [S:chromeClasses.ts:L27–31] |
| 头 | `dialog-head` h auto `px-s3 py-2.5`，1px `--line-soft`，关闭 22×22 图标按钮 | 现状 |
| 内容 | 工具名/roots 列表 SM12；危险授权项 `--warn` | [S:McpElicitationDialog.tsx][S:McpRootsConfirmDialog.tsx] |
| 操作 | 主 CTA 靠右 `--accent-solid`；拒绝 ghost；focus `shadow-focus`；Esc 关闭=拒绝 | [VD:§6.1] |

### 10.4 竞品借鉴 / 现状 vs 提案

- 竞品 `lm-studio-chat.png`：底部非模态状态/提示条低打扰 → Toast/审批 toast 态常驻底部不弹窗。
- 竞品 `cherry-studio-workstation.png`：动手前询问三档 + 通知未读标记 → 审批条「允许本次/本会话允许/拒绝」三态。
- 现状：Toast 硬编码底色、审批条/MCP 弹窗已实现；提案仅**统一 token 与 focus 环**，不改交互。
- **420×480 收缩**：Toast max-w80%→72%（更早省略）；审批条按钮三态改两行（拒绝/本会话允许一行、允许本次独占一行且仍 min-h-touch）；MCP 弹窗 w 随 `min(520px,92vw)` 收缩、内容区独立滚。

---

## 11. 逐页 P0/P1 视觉优先级表

| 页面 | P0（必须，设计稿首版即体现） | P1（增强，可第二轮） |
|---|---|---|
| **对话 `/`** | PrivacyChip 替换圆点；用户气泡改 `--accent-solid` 达 AA；来源行去 emoji 用图标；全局 focus 环 | 底部模型状态条；工具调用卡/审批卡视觉规范；抽屉 busy 灰态 |
| **「它」`/face`** | 路由改真实页；4 极性×3 档替 7 胶囊；5 形态绑定 SVG 差异；参数化脸仅预览 | 表演/陪伴双态切换；瞬态事件图标；人格卡 K-V |
| **记忆 `/memory`** | 路由改真实页；徽章 7→4；单列卡片流；来源反查图标；隐私态 | 「问过去」搜索框；骨架 shimmer；派生事件斜体区分 |
| **设置 `/settings`** | 统一控件 6px 边 + focus 环；四高频分区 token 化；危险两段确认文案 | chips 横滚吸顶；依赖项虚线禁用；深色 `moss-ink` 对齐 |
| **工具 `/tools`** | 保留跳转说明，入口 tooltip 指「设置·工具策略」 | — |
| **链路 `/trace`** | 节点状态色统一 token（去蓝/紫硬编码）；←返回定位原消息 | 摘要 badges 横滚；展开详情独立滚 |
| **Onboarding** | 收敛 3 步；危机拦截不可跳过；主 CTA h44 | 完成步「N 条底线/M 条偏好」汇总；顶部径向绿晕保留 |
| **云端授权 + PrivacyChip** | opt-in 三点承诺 + 三档授权 + 一键回本地；展开面板陶土顶边 | 撤回两段确认；面板 focus trap |
| **全局状态** | Toast 走 token；审批条三按钮 + 远程陶土标注；MCP 弹窗 focus 环 | Toast 深色反置毛玻璃；超时态 `--faint` |

---

## 12. 需主理人裁决的视觉问题

| # | 问题 | 选项 | 我的建议 |
|---|---|---|---|
| 1 | `/face`、`/memory` 改真实页的**范围** | A 完整实现（本规范全量）/ B 仅首屏（脸 + 极性 / 搜索 + 徽章） | **A**，但设计稿可分层展示：首屏为 P0、下滚为 P1 |
| 2 | 「它」页表演脸用**参数化 SVG** 还是沿用 fatfish 位图预览 | A 参数化 SVG（可形变，Proposal）/ B 位图静态 | **A**，且仅设计稿预览，生产头像不动 [page-brief] |
| 3 | `/trace` 计划节点**紫色是否保留** | A 按本规范去紫改墨色 / B 保留 `#6d4bb0` 作为计划专用色 | **A**，避免重开色系；若产品坚持计划需强识别，可申请新增 token 而非散写 |
| 4 | Onboarding **「7→3 步」与源码 5 问的矛盾** | A 本规范按 3 步（问答合并）/ B 遵循源码现状不变 | **A**，但需主理人确认 5 问如何合并进 1 步（建议「底线 + 偏好」双输入） |
| 5 | 云端授权 **L2「始终」是否默认可选** | A 默认锁定 L1 本次、L2 需二次确认 / B 三档平铺可选 | **A**，符合 [E] 本地优先 = 可验证承诺、主动功能默认关 |

---

*本文档为 Phase 1 页面级视觉规范，供 Phase 2 体验/交互规范与 Phase 3 高保真 HTML 设计稿直接落地；每条决策可追溯到 Phase 1 文档章节、竞品截图文件名或源码核验。所有数值走 token，散写 HEX 仅用于标注现状对照。*
