# bonsai 竞品对标与设计优化 · 总纲 v1

> 日期：2026-12-12 · 编排：UI 设计全栈专家团（视觉 → 体验 → 前端三阶段串行）
> 方法：网络竞品调研（20+ 产品）→ 视觉方向 → 体验规范 → 前端落地评估；每个结论可追溯到竞品洞察编号 `[I#]`、设计稿行号 `[D:L##]`、真实代码行号 `[F:路径:L##]`。
> 本轮为**方案设计**，未修改任何项目源文件。

---

## 0. 给决策者的一页纸

### 一句话结论

bonsai 的设计问题**不是"不够好看"，而是"设计稿、品牌承诺、真实代码三者已经分叉"**：设计稿画的是盆栽 SVG + 5-tab 侧栏，代码跑的是 chat-first 单列壳 + 大肥鱼位图 + 4 阶成长 + 鲸蓝默认主题。优化的第一步不是加视觉，而是**先裁决三处分叉**，再按 M0→M3 落地。

### 必须先裁决的 3 处分叉（已核验属实）

| # | 分叉 | 设计稿/方案假设 | 真实代码 | 裁决建议 | 证据 |
|---|---|---|---|---|---|
| **C1** | 默认主题 | 暖米纸 + 盆栽绿 `#4c8c2b` | `DEFAULT_THEME="whale"` 鲸蓝 `#4d6bfe`，且把 `--leaf` 也染蓝 | 默认改 `moss`，新增暖调深色 `moss-ink`（保留 id 兼容） | `theme.ts:13,17-39` |
| **C2** | 一级导航 | 5-tab 左侧栏 | chat-first 单列壳，**无功能侧栏**；`/face` `/memory` `/tools` 都是跳设置的 `SettingsRedirect` | 采纳方案 A：4 项紧凑导航条（对话/它/记忆/设置），不推翻 chat-first、不建常驻侧栏 | `AppShell.tsx:3`，三个 page.tsx |
| **C3** | 形象与成长 | 盆栽 SVG，5 形态 S0–S4 | `DEFAULT_SKIN="fatfish"` 大肥鱼位图，`bonsai` 皮肤已移除；成长仅 **4 阶 0–3**，源码注明「去盆栽隐喻」 | **需产品决策**：生产头像保留 fatfish（零回归），盆栽参数化 SVG 仅作表演态预览；或统一品牌叙事 | `skins.tsx:23-30`，`frames.ts:36-49` |

### 最高优先级的 5 条可执行建议

| 优先级 | 建议 | 收益 | 工作量 | 里程碑 |
|---|---|---|---|---|
| **P0** | token 三文件改默认主题 `whale→moss` + 描边 `#d4ccb8` + 6 级字号 | 首屏品牌一致、细线恢复、可读达标；业务组件零 diff | 小 | M0 |
| **P0** | 人格/记忆提为一级入口，4 项导航条并入全局栏；`/face` `/memory` 改真实页 | 核心卖点两步可达（现被埋进设置 15 分区） | 中 | M1 |
| **P0** | 云端授权分级 L0本地/L1本次/L2始终 + `PrivacyChip` 常驻可撤回 | 「本地优先」从口号变成可验证承诺 | 中（需 Rust） | M2 |
| **P0** | 全交互补 `:focus-visible` + 图标 `aria-label` + 失败可诊断 | 过 AGENTS.md 可访问性硬门 | 小 | M0–M2 |
| **P1** | 主动搭话默认关 + 忙碌延后 + 静默期；onboarding 7 步压 3 步 | 桌面长驻低打扰、首启轻量 | 中 | M2–M3 |

### 落地路线一览

| 里程碑 | 做什么 | 涉及文件 | 验收命令 | 回滚 |
|---|---|---|---|---|
| **M0** token 与主题 | theme.ts / base.css / tailwind.config.ts 三文件；默认 moss、6 级字号、隐私色、`.glass` 回退 | 3 文件（+M0.5 字号清扫） | `npx tsc --noEmit && npm run test && npm run lint` | 还原 3 文件 + 清 `bonsai-theme` 键 |
| **M1** 导航与真实页 | ChatChrome 全局化、PrimaryNav 4 项、`/face` `/memory` 改实页、settings 加 `hiddenFromIndex` | 约 12 文件 | 同上 + 人格/记忆 ≤2 次点击 | 路由恢复 `SettingsRedirect` |
| **M2** 隐私授权状态机 | `usePrivacyStore` + PrivacyChip/Panel + L0/L1/L2 + Rust `privacy_status`/event | 新组件 + Rust | `pnpm check` + 前端三门 | 旧 `cloudOptinAcked` 路径 + `privacyV2` 开关回退 |
| **M3** 表情/成长与性能 | ParametricFace 旁路预览 + emotionMap 兜底 + Agent 六态 + onboarding 3 步 + 休眠停轮询 | 新组件 + Rust（可选） | 同上 + reduced-motion 检查 | 隐藏 ParametricFace 即零风险回退 |

---

## 1. 竞品调研结论

### 四条产品路线（bonsai 的真实坐标：同时占 ①②③ 的交集）

| 路线 | 代表产品 | 视觉语言 | 核心交互 | 对 bonsai 的可借鉴点 |
|---|---|---|---|---|
| ① AI 桌面伴侣 | Animama、Coopanion、Local Waifu、Project AIRI、xiaoke.ai | 3D/Live2D 形象、表情驱动 | 形象为主体，聊天浮层附属 | 结构化情绪输出；记忆可编辑可溯源 |
| ② 轻量桌宠组件 | StellarPet、LUMI、Desktop Mate、Bongo Cat | 2D 精灵 + 气泡 | 摸/拖/贴边/托盘找回 | 低打扰原则、忙碌延后、资源纪律 |
| ③ 本地优先 AI 助手 | Cherry Studio、LM Studio、Jan、Msty | 工具化、弱形象 | 记忆面板 / 时间线 | 记忆分层与可审计呈现；隐私可验证 |
| ④ AI 记忆 App | Rewind/Limitless、Mem0、Supermemory | 时间线 / 搜索 | 「问过去」式检索 | 记忆可视化、隐私控制粒度 |

**定位判断**：市面上没有同时具备「桌面宠物形态 + 本地优先持久记忆 + 独立人格表情 + 开源」的完整产品。bonsai 的差异化成立，但**当前设计没有把这个差异化表达出来**——人格与记忆藏在设置里，隐私状态只有一个圆点，形象与品牌名不符。

> 视觉佐证：竞品简报已补充 **9 张真实产品截图**（Jan / Cherry Studio / LM Studio / Local Waifu / Live2D 桌宠 / dsh-pet / Rewind），按四路线分组并附来源与借鉴点，详见 [01-competitor-brief.md「竞品视觉参考」](./01-competitor-brief.md)。截图印证了一个关键结论：**隐私承诺在成熟竞品里是常驻可见标识（如 Jan 的 Offline Mode），不是隐藏设置**——直接支撑 `PrivacyChip` 的 P0 设计。

### 11 条关键洞察中影响最大的 5 条

| 洞察 | 来源 | 对 bonsai 的直接含义 |
|---|---|---|
| 情绪是输出 schema 的一等字段 | Animama `[I1]` | 消息应带 `{文本, 情绪极性, 强度, 手势}`，UI 不做事后猜表情；但**不要求主模型硬输出严格 JSON**（受限解码） |
| 记忆可溯源可编辑可删除 | Local Waifu `[I8]` | 记忆页要支持反查来源，不只是只读列表 |
| 隐私是可核查状态，本地失效不偷走云端 | Local Waifu `[I8]` + 伦理边界 `[E]` | 弃用「每会话弹一次」的 opt-in，改常驻 PrivacyChip + 一键撤回 |
| 忙碌时提醒延后、气泡贴边内收、托盘暂停 | StellarPet `[I5]` | 主动搭话要有状态机与静默期，不是定时弹窗 |
| 设置项单一归属、依赖项渐进显示 | dsh-pet `[I4]` | 人格/记忆提为一级后，设置里保留编辑器权威但不重复定义 |

### 伦理边界（不可越过）

不做饥饿/死亡/连续签到惩罚；成长绑理解准确度不绑互动时长；本地默认、云端显式 opt-in 且可撤回；本地引擎失效不偷走云端；主动功能全部默认关；主模型不硬输出严格 JSON。

---

## 2. 三阶段方案摘要

### Phase 1 · 视觉方向 → [02-visual-direction.md](./02-visual-direction.md)

**不换色系，把「暖米纸感 + 盆栽绿」从静态壁纸升级为可验证状态的视觉系统。** 绿色专用于本地/可信，陶土色表达云端/需授权；6 级字号（xs11/sm12/md13/sub14/lg16/xl20）、描边 `#d4ccb8`、毛玻璃只在浮层且带 `@supports` 回退、功能渐变仅用于成长与隐私态。含完整浅/深 token 表、对比度校验（正文/按钮 ≥4.5:1）、组件视觉规范、表情 4 对极性×3 档强度 + 5 形态 SVG 参数化方案、P0/P1/P2 共 13 条改动。

### Phase 2 · 体验规范 → [03-ux-spec.md](./03-ux-spec.md)

**最高优先级不是视觉，而是把被埋进设置的「人格/记忆」提为一等入口，并把一次性云端弹窗改成可验证可撤回的授权状态机。** IA 推荐方案 A（保守迭代）：4 项一级导航（对话/它/记忆/设置），工具不单列、链路走下钻；云端 L0/L1/L2 三档授权 + PrivacyChip + 隐私面板；主动搭话默认关 + 忙碌延后 + 打扰后 3 天静默；onboarding 建议 7 步压到 3 步（保留年龄/危机硬门槛）。含 6 个体验问题诊断、8 章规范、验收清单。

### Phase 3 · 前端落地 → [04-frontend-landing.md](./04-frontend-landing.md)

**token 层几乎零业务改动即可落地，但必须先裁决 3 个代码冲突（C1–C3 见上表）。** 给出 theme.ts/base.css/tailwind.config.ts 三文件级改动 snippet，5 个关键组件（PrimaryNav / PrivacyChip / ItPage·MemoryPage / ParametricFace / Onboarding）的 props、状态来源、可访问性与最小测试，路由改动清单（`/tools` 本期不改），zustand store 方案，异步性能策略，M0–M3 路线与 9 项未决风险 R1–R9。

---

## 3. 未决项与下一步

| 需谁决策 | 事项 | 建议 |
|---|---|---|
| **产品** | C3 形象与品牌：生产用大肥鱼、品牌叫 bonsai、设计稿是盆栽——三者如何统一 | 先定"品牌叙事"再定视觉；若保留双轨，明确对外只讲一个形象 |
| **产品+Rust** | R1 授权级别权威与持久化口径（L1 关窗即忘的判定、L2 按服务商存储位置） | 新增 `privacy_status` command + `privacy:changed` event；密钥留 Rust |
| **产品** | R8 约 50 处 `text-[Npx]` 硬编码是否本期清扫 | M0 只保证 token 正确，M0.5 单独一个 diff 做清扫 + 420×480 回归 |
| **Rust/引擎** | R2 情绪 schema 的受限解码归属（grammar / Ollama format / response_format） | 不要求主模型硬 JSON；前端先做兜底映射，Rust 侧后补 |
| **Rust** | R5 onboarding 题目数权威在下发 5 题 | 改为下发 3 题或加 `max_questions` 参数，否则前后端不一致 |

**建议的下一步**：先就 C1/C2/C3 三处分叉拍板（尤其 C3 形象叙事），然后从 **M0（纯 token、独立可回滚）** 开工。M0/M1 不涉及 Rust，可立即实施；M2 需 Rust 排期。

---

## 4. 文档索引

| 文件 | 内容 | 行数 |
|---|---|---|
| [01-competitor-brief.md](./01-competitor-brief.md) | 竞品情报简报：四路线 + 11 洞察 + 伦理边界 + 9 张竞品截图（`assets/`） | 124 |
| [02-visual-direction.md](./02-visual-direction.md) | Phase 1 视觉方向：诊断/token/排版/布局/组件/表情成长/优先级 | 351 |
| [03-ux-spec.md](./03-ux-spec.md) | Phase 2 体验规范：诊断/IA/流程/低打扰/响应式/无障碍/隐私 | 284 |
| [04-frontend-landing.md](./04-frontend-landing.md) | Phase 3 前端落地：可行性/token 迁移/组件/路由/状态/性能/M0-M3/风险 | 529 |

> 证据标记约定：`[I#]` 竞品洞察 · `[E]` 伦理边界 · `[D:L##]` 设计稿行 · `[B:L##]` base.css 行 · `[T:L##]` tailwind 配置行 · `[TH:L##]` theme.ts 行 · `[F:路径:L##]` 真实前端行 · `[A:§]` AGENTS.md 条款。
