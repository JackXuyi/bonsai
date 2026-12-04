# 方案：人格与关系 · 真 Live2D 在场（裁决锁定）

| 文档信息 | 内容 |
|---|---|
| 版本 | v2 |
| 日期 | 2026-12-04 |
| 状态 | **历史裁决** — 渲染形态已改 **3D**，权威见 [`plan-persona-3d/v1`](../../plan-persona-3d/v1/index.md)；本页仅保留 Live2D 决策轨迹 |
| 上游 | [v1](../v1/index.md)；[`plan-persona.md`](../../plan-persona.md)；[`plan-presence-im/v4`](../../plan-presence-im/v4/index.md)；[`plan-face-custom-skins.md`](../../plan-face-custom-skins.md)；[`roadmap-warm-personal-agent/v1`](../../roadmap-warm-personal-agent/v1/index.md)；[`research-report.md`](../../research-report.md) §3.1 |
| 一句话 | **Cubism Live2D 在人格页默认开启，正式皮为定制大肥鱼；许可按个人主体豁免记账；失败回落图片皮；随后把同一舞台扩到形象页（仍不强制 ChatPet）** |

---

## 0. 产品拍板（2026-12-04）

| # | 议题 | 裁决 |
|---|---|---|
| 1 | 发版主体 | **Live2D「个人」豁免** — Cubism Core 按个人 Publication 豁免路径发版；年销售若超官方门槛须重开许可评估（写入发版 checklist） |
| 2 | 正式模型 | **定制大肥鱼 Live2D**（Cubism 4：与现皮视觉一致 + §4 表情/动作） |
| 3 | 扩散范围 | **承诺扩到形象页**（本方案 L4，不再标「可选」） |
| 4 | 默认开关 | **开发包默认开 · 正式包默认开**；无「正式包关 Live2D」开关。运行时 WebGL/加载失败仍 **自动回落 `PokeFace`** |

v1 §11 待拍板项全部关闭。

---

## 1. 裁决（相对历史）

| 旧结论 | 本方案 |
|---|---|
| research / plan-morph：**不做 Live2D** | **人格页 + 形象页预览开启**；顶栏 xs / 消息行 / ChatPet **仍用图片皮**，避免对话主路径常驻 WebGL |
| 人格页 = 宪法列表 | 第一屏 = **Live2D 舞台 + 人话状态**；宪法默认折叠 |
| 形象权威仅图片槽 | **新增 `kind: "live2d"`**；正式内置 id：`fatfish-live2d` |
| v1：正式包可能关 / L4 可选 | **开发与正式均默认开**；**L4 必做** |

**明确不做**

- Live2D 替换 ChatPet / 消息行头像 / 托盘
- 角色商店、用户上传 `.moc3`
- 口型对语音（W4 另轨）
- 关系/能力进度条
- 前端重写人格/关系权威逻辑
- 为 Live2D 迁 Electron

---

## 2. 目标

### 2.1 用户可感知

打开「人格与关系」或「形象」预览 → 看见会呼吸、可点的大肥鱼 Live2D；表情跟真实 `FaceState`；点触走 poke；关系用旁白而非「反对预算」术语。

### 2.2 工程

| 目标 | 说明 |
|---|---|
| 默认开 | 开发 / 正式构建均启用 Live2D 代码路径；**不**用正式包 feature-flag 关掉 |
| 可回落 | 加载失败、无 WebGL、模型缺失 → `PokeFace`（当前图片皮 calm） |
| 单一映射 | `FaceState` / poke / relationshipMode → Expression / Motion，一份权威表 |
| 许可可审计 | 个人主体豁免状态 + 定制合同 + Core 版本写入发版 checklist |
| 懒挂载 | 仅进入人格 / 形象相关 section 时 init；离开 `destroy` |

---

## 3. 信息架构

### 3.1 人格与关系（先做）

```text
┌──────────────────────────────────────────────────┐
│ SecondaryChrome：人格与关系                       │
│ 它是谁、跟你熟到哪、能帮你到哪                     │
├─────────────────────────┬────────────────────────┤
│ 【Live2D 舞台】          │ 【此刻】                │
│ fatfish-live2d           │ 语气 · 表情 · 形态      │
│ hit → poke               │ 一句人话               │
│ 失败 → PokeFace          │                        │
├─────────────────────────┴────────────────────────┤
│ 它对你的理解 + 重新认识                            │
│ 它办事的本事 + 重新练手                            │
│ 它对你的印象（画像）                               │
│ ▸ 它守着的规矩（宪法 + 表达 · 默认折叠）             │
└──────────────────────────────────────────────────┘
```

### 3.2 形象页（L4）

复用同一 `Live2DStage`：替换 / 并列现有 `presence-preview` 大脸；皮肤卡选中 `fatfish-live2d` 或当前 Live2D 皮时走 Cubism，图片皮仍 `PokeFace`。表情预览按钮继续驱动全局 `FaceState`（舞台跟跳）。

窄屏：舞台置顶。

---

## 4. 技术选型

| 层 | 选型 |
|---|---|
| 渲染 | PixiJS + `pixi-live2d-display`（cubism4） |
| 运行时 | Live2D Cubism Core for Web |
| 框架 | Cubism Web Framework（经 display；保留 Open Software 声明） |
| 宿主 | Tauri 2 WebView；人格 section → L4 起兼形象 section |
| 回落 | `PokeFace` + `faceSkinStore` |

---

## 5. 数据与映射

### 5.1 皮肤 kind

```ts
kind: "live2d"
id: "fatfish-live2d"
name: "大肥鱼"
desc: string
modelUrl: string  // model3.json
expressions: Partial<Record<FaceState, string>>
motions: { idle?: string; poke?: string; greet?: string; think?: string; … }
```

图片皮逻辑不变；注册表一份权威。

### 5.2 FaceState → 演出

| FaceState | Expression | Motion |
|---|---|---|
| calm | `exp_calm` | `idle` 循环 |
| focused | `exp_focused` | — |
| sleepy | `exp_sleepy` | — |
| greeted | `exp_greet` | `motion_greet` 一次 |
| displeased | `exp_angry` | — |
| thinking | `exp_think` | `motion_think` 轻循环 |
| proud | `exp_proud` | — |

缺映射 → calm + idle。dormant → Cubism 参数或 CSS 罩层。

### 5.3 交互

| 动作 | 系统 | Live2D |
|---|---|---|
| 点舞台 hit | `facePoke` + toast | poke / greet |
| 关系档变化 | `relationship:stage` | 旁白；可选 nod |
| 重新认识成功 | reset | 愣住 → idle |
| 表情预览按钮 | `setFaceState` / `facePreview` | 跟跳 expression |

映射权威：`frontend/src/components/face/live2d/mapping.ts`。

---

## 6. 模型（定制大肥鱼）

| 项 | 要求 |
|---|---|
| 规格 | Cubism 4；桌面分发权在定制合同写清 |
| 表情 | 覆盖 §5.2 七态（可一对多，但七态均有可演示结果） |
| 动作 | 至少 `idle`、`poke`（或 `greet`）、建议 `think` |
| Hit | 头 / 身体可点（或整模可点 + 分区可选） |
| 视觉 | 与现有大肥鱼图片皮可辨认为同一角色 |
| 落盘 | `frontend/public/live2d/fatfish-live2d/` + `NOTICE.md` |
| 大文件 | Git LFS 或发版资源策略；PR 写包体增量 |

**L0 尖刺**：可用官方 Free Material **仅工程验证**；不得作为正式默认皮进用户可见品牌主路径。L3 起默认皮必须是定制大肥鱼。

并行：启动定制档期（brief = 现皮 PNG 七态 + 本表映射）。

---

## 7. 许可与发版

| 组件 | 本产品路径 |
|---|---|
| Cubism Core | **个人豁免**发版；checklist 勾「主体仍为个人 / 未超官方销售门槛」；超门槛则停发含 Core 的包直至改签 |
| Web Framework | 保留 Live2D Copyright / Open Software 声明 |
| Pixi / display | MIT NOTICE |
| 大肥鱼 moc3 | 定制合同 + 仓内 `NOTICE.md` |

发版 checklist 新增：

- [ ] Live2D 个人豁免仍适用（未触发改签）
- [ ] 定制大肥鱼模型与 NOTICE 已入库
- [ ] 正式包默认走 Live2D；缺模型或加载失败有 PokeFace 回落

供应链：AGENTS §9；锁定 Core 版本；`npm audit`。

---

## 8. 默认开（开发 / 正式）

| 构建 | Live2D 路径 |
|---|---|
| 开发包 | **默认开** |
| 正式包 | **默认开** |

不设「正式包关闭 Live2D」的产品开关。允许的仅有：

- **运行时回落**（技术失败）
- **工程临时**：L0 本地可用样例模型；合并主路径后正式资源必须是 `fatfish-live2d`

实现建议：无 `enableLive2d=false` 的用户设置项；用「模型是否可加载」决定渲染分支，而不是远程开关。

---

## 9. 模块落点

| 模块 | 职责 |
|---|---|
| `face/live2d/Live2DStage.tsx` | Canvas 生命周期；可见 init / 卸载 destroy |
| `face/live2d/mapping.ts` | 映射权威 |
| `face/live2d/useLive2DModel.ts` | 加载、错误、回落 |
| `settings/PersonaPresenceStage.tsx` | 人格舞台 |
| `settings/…` 形象预览（L4） | 与舞台共用组件 |
| `SettingsSectionView` | persona（及 L4 presence）布局 |
| `PersonaCard` | 此刻 vs 规矩折叠；人话文案 |
| 测试 | 映射；回落；无 WebGL 不炸 |

Rust 不解析 moc3；模型在前端静态资源，**不**扩 `$APPDATA` asset scope。

---

## 10. 文案外壳

| 位置 | 方向 |
|---|---|
| 页 blurb | 它是谁、跟你熟到哪、能帮你到哪 |
| 此刻 | 反对预算等人话化 |
| 画像 | 它对你的印象 |
| 宪法入口 | 它守着的规矩 |

宪法正文不改。

---

## 11. 分期与验收

| 阶段 | 内容 | 验收 | 闸门 |
|---|---|---|---|
| **L0 尖刺** | Pixi/Cubism 接入；样例模型仅工程；人格页能转；失败回落；开发默认开 | macOS/Win：idle + 点击 motion；回落可用 | 并行启动大肥鱼定制 |
| **L1 舞台产品化** | §3.1 布局；七态映射；poke；文案；宪法折叠；**开发/正式路径默认开** | 第一屏是脸；七态可演示 | L0 绿 |
| **L2 关系叙事** | 关系/能力并入；reset 微演出；窄屏 | 无进度条；reset 语义不变 | L1 |
| **L3 正式模型** | 换上定制大肥鱼；移除样例默认；NOTICE + checklist | 品牌一致；正式包装默认 Live2D | **定制模型交付** |
| **L4 形象页** | `presence-preview` 共用 `Live2DStage`；图片皮仍 PokeFace；两处销毁无泄漏 | 形象页大脸 Live2D；性能可接受 | L3 + 抽样 |

开工序：定制启动 ∥ L0 → L1 → L2；**L3 依赖模型交付**；其后 **L4 必做**（形象页）。

L3 未交付前：开发包可用样例尖刺；**正式对用户分发的默认品牌皮不得是样例角色**（无大肥鱼则回落图片大肥鱼皮，Live2D 路径保持「开」但加载失败走回落）。

---

## 12. 风险

| 风险 | 缓解 |
|---|---|
| 个人豁免日后失效 | checklist 每发版确认；触发则停发或改签 |
| 定制延期 | L0–L2 不堵；正式品牌默认靠图片皮回落直至 L3 |
| WebGL / 耗电 | 仅人格→形象 section 挂载；destroy；回落 |
| 包体 | 单模型；压缩；LFS |
| 形象页双挂载泄漏 | L4 强制单例或严格卸载测 |

---

## 13. 修订

| 版本 | 日期 | 说明 |
|---|---|---|
| [v1](../v1/index.md) | 2026-12-04 | 草案：真 Live2D；待拍板 |
| v2 | 2026-12-04 | **锁定**：个人豁免；定制大肥鱼；开发/正式默认开；L4 形象页必做 |
| → 3D | 2026-12-04 | 渲染改为 3D，见 [`plan-persona-3d/v1`](../../plan-persona-3d/v1/index.md) |
