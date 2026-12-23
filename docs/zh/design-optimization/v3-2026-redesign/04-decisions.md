# 主理人裁决 · bonsai 2026 重设计

> team-lead 于 2026-12-12 逐项审核 Phase 1 视觉规范（796 行）后拍板。**后续 Phase 2 / Phase 3 一律遵循，不重开议题。**

## 一句话
采纳 Phase 1 全部 4 条建议（A/A/A/A）：玻璃放在**每屏唯一的最重要功能条**，只做 **CSS 近似透镜**、不上 WebGL，大标题上真实 700 字重，趋势对照页重排为 Bento 证据卡。

## 裁决表

| # | 问题 | 裁决 | 理由 | 对下游的硬约束 |
|---|---|---|---|---|
| D-1 | 每屏唯一常驻玻璃层选谁 | **A：按 Phase 1 §7 逐页指定**——对话=Composer 胶囊悬浮坞；其余页=吸顶玻璃功能条 | chat-first 的最重要功能元素是命令栏 [T6][A2]；统一页头会让对话页玻璃下方无内容透出，失去 Lensing 观感 | Phase 3 每屏 `backdrop-filter` 元素 ≤1；`.scroll` 内无玻璃；遮罩/`::backdrop` 无 blur |
| D-2 | LG/XL 是否上 700 字重 | **A：上 700 真实字重**（PingFang SC / 系统字体能解析真实字重时；否则退 600） | 趋势简报 §8.3 已授权按 [A4] 调整字重，[A4] 允许 Bold | 20px 标题 700 左对齐负字距；禁 Thin/Light/合成粗体；中文标题字距 0 |
| D-3 | ⑨ 趋势对照视图是否重排 | **A：重排为 Bento 证据卡 + [T#]/[A#] 编号列**，保留 4 张 Apple 2026 截图资产与 9 视图结构 | 属展示层材质/几何升级，不重开 IA；让证据可追溯 | 三行卡「现状 / 提案 / 依据」；截图路径 `../docs/zh/design-optimization/v3-2026-redesign/assets/` |
| D-4 | 真 Lensing 是否上 SVG filter / WebGL | **A：本轮只做 [A7] 公认 CSS 近似** | 成本高、小窗一层玻璃即可；B 与「极简细线、减少视觉冗余」冲突 | 文档/设计稿须**诚实标注**「透镜为边缘光学近似，非真折射」 |

## Phase 2 口径确认（3 条，采纳专家建议）

| # | 口径 | 裁决 |
|---|---|---|
| Q-1 | 零玻璃页（⑥ Onboarding / ⑨ 趋势对照）的「实体卡 materialize」措辞 | 采纳：实体卡 = **从触发点展开形状与边缘的 480–520ms 几何近似**，无 blur、无 opacity 淡入；设计稿与文档须标注「实体几何展开，非玻璃 materialize」。不改 D-1/D-4 |
| Q-2 | diff-first 差异卡是否算新增 UI 元素 | 采纳：作为**按下按钮后瞬时出现的实体内容卡**（`--card` R18 + 1px `--line`），不新增常驻玻璃、不改 Bento 组合与 IA、不重开 D-3；计入 ③ 记忆 / ④ 设置 P0 元素清单 |
| Q-3 | 四项降级演示控件放哪 | 采纳：**两处同步**——工作台演示条（全局拨动）+ 设置·外观/系统分区（语义落点），共享同一状态；不新增玻璃层。Phase 3 需在设置页预留开关组 |

## 全局硬约束（沿用 + 本轮新增）

1. **7 条既有裁决不变**（`/face` `/memory` 完整真实页、参数化盆栽 SVG 仅预览、链路去紫、Onboarding 3 步、云端默认 L1/L2 二次确认、审批 toast 仅对话页 dock、chat-first 无功能侧栏）。
2. **隐私语义三态值原样**：`--privacy-local #4C8C2B` / `--privacy-cloud #B0782A` / `--privacy-idle #8E8871`，PrivacyChip 常驻。
3. **只做设计稿**：不改 `frontend/` 生产代码、不改 `design/ui-mockup.html` 与 `design/design-optimized.html`。
4. **Token 权威来源** = `phase1-visual-2026.md` §3.9 `:root` 变量块（Cloud Dancer `#F0EEE9` / bone `#FAF8F3` / 染色玻璃 `rgba(226,224,214,.72)` + `blur(16px) saturate(180%)` / 同心 18·6·capsule / 6 级字号）。
5. **可访问性不可协商**：四项降级（减少透明度 / 增加对比度 / Clear-Tinted 滑杆 / 减少动效）+ `prefers-reduced-motion` 必须在设计稿**可演示**；状态有非颜色线索；玻璃层文字最低 `--muted`（实测 4.80:1）。
6. **动效**：400–700ms 弹簧、materialize 而非 fade、单一动效时刻、stagger ≤4×60ms；不为阅读中文字加动效 [A1][A5][T4]。
7. **质量门诚实标注**：方案/设计稿阶段未跑 `pnpm check` / `tsc` / `test` / `lint`。
