# 方案：人格与关系页 · 真 Live2D 在场

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-04 |
| 状态 | **历史草案** — 已被 [`../v2`](../v2/index.md) 取代（四项拍板已锁定） |
| 上游 | 人格页体验诉求（2026-12-04）；[`plan-persona.md`](../../plan-persona.md)；[`plan-presence-im/v4`](../../plan-presence-im/v4/index.md)；[`plan-face-custom-skins.md`](../../plan-face-custom-skins.md)；[`roadmap-warm-personal-agent/v1`](../../roadmap-warm-personal-agent/v1/index.md)；[`research-report.md`](../../research-report.md) §3.1 |
| 一句话 | **在「人格与关系」第一屏用 Cubism Live2D 把「它」演出来：表情跟 `FaceState`、点触跟 poke/关系档；静态皮与聊天角标仍走现有 `PokeFace`，Live2D 先落这一页再考虑扩散** |

---

## 0. 裁决（相对旧结论）

| 旧结论 | 本方案 |
|---|---|
| research / plan-morph：**不做 Live2D** | **本页例外开启**；聊天空态 / ChatPet / 形象预览默认仍用图片皮，避免全应用 WebGL 常驻 |
| 人格页 = 宪法列表 + 技术指标 | 第一屏 = **Live2D 舞台 + 人话状态**；宪法/规范默认折叠 |
| 形象权威 = `image` / `image-set` / `custom` | **新增皮肤 kind：`live2d`**（模型包 + 表情/动作映射）；与图片皮并存，一份注册表 |

**明确不做（本期）**

- 不用 Live2D 替换全应用所有脸（顶栏 xs、消息行、ChatPet）
- 不做角色商店、用户上传 `.moc3`（许可与安全面过大）
- 不做口型对口型语音驱动（W4 语音轨另开）
- 不做关系/能力进度条（既有产品红线）
- 不在前端重写人格/关系权威逻辑

---

## 1. 目标与非目标

### 1.1 用户可感知

打开「人格与关系」→ 立刻看见会呼吸、可点的它；点身体/头有反应；表情随真实状态变；关系语气用旁白说人话，而不是「反对预算 30/5」。

### 1.2 工程目标

| 目标 | 说明 |
|---|---|
| 可开关 | Live2D 失败 / WebGL 不可用 → 自动回落 `PokeFace`（当前皮肤 calm） |
| 单一映射 | `FaceState` / poke / relationshipMode → Cubism Expression / Motion，映射表一份权威 |
| 许可可审计 | Cubism Core + 模型素材 + 发版许可证状态写入本页与发版 checklist |
| 包体可控 | Core + 一模型控制增量；懒加载，仅进入本 section 时初始化 |

### 1.3 非目标

用户自制 Live2D 皮、多模型切换商城、桌面宠物独立 Live2D 进程、Electron 迁移（仍留在 Tauri 2 + WKWebView/WebView2，接受「少数机型动画一致性」风险）。

---

## 2. 信息架构（人格页）

```text
┌──────────────────────────────────────────────────┐
│ SecondaryChrome：人格与关系                       │
│ 文案：它是谁、跟你熟到哪、能帮你到哪               │
├─────────────────────────┬────────────────────────┤
│ 【Live2D 舞台】          │ 【此刻】                │
│ Cubism canvas            │ 语气 · 表情 · 形态      │
│ hit：头/身体 → poke 等   │ 一句人话（映射 overdue） │
│ 失败 → PokeFace 回落     │                        │
├─────────────────────────┴────────────────────────┤
│ 它对你的理解（关系线 · 无进度条）+ 重新认识         │
│ 它办事的本事（能力线 · 无进度条）+ 重新练手         │
│ 它对你的印象（画像 · 暖空态）                       │
│ ▸ 它守着的规矩（宪法 + 表达规范 · 默认折叠）         │
└──────────────────────────────────────────────────┘
```

窄屏（≤560）：舞台置顶，状态条贴舞台下，其余纵向堆叠。

---

## 3. 技术选型

| 层 | 选型 | 备注 |
|---|---|---|
| 渲染 | **PixiJS 7/8** + **`pixi-live2d-display`（cubism4）** | MIT 包装层；社区事实标准 |
| 运行时 | **Live2D Cubism Core for Web**（`live2dcubismcore`） | **专有许可**；发版见 §6 |
| 框架层 | Cubism Web Framework（经 display 间接使用） | Live2D Open Software License；需保留版权声明 |
| 宿主 | Tauri 2 WebView；**仅** `/settings?section=persona` 挂载 | 离开 section `destroy`，释放 WebGL |
| 回落 | 现有 `PokeFace` + `faceSkinStore` | 零第二套表情语义 |

**不选**：自研 Cubism 绑定、Spine（另一套骨骼生态）、为 Live2D 迁 Electron。

---

## 4. 数据与映射

### 4.1 皮肤注册扩展

在 `skins.tsx` / 类型中增加：

```ts
kind: "live2d"
id: "fatfish-live2d" | string
name / desc
modelUrl: string          // model3.json（或 app 资源路径）
expressions: Partial<Record<FaceState, string>>  // Cubism expression 名
motions: {
  idle?: string
  poke?: string
  greet?: string
  think?: string
  // …
}
```

内置先落 **1** 套 Live2D 皮（见 §5 模型闸门）。图片皮逻辑不动。

### 4.2 FaceState → 演出

| FaceState | Expression（建议名） | Motion（可选） |
|---|---|---|
| calm | `exp_calm` | `idle` 循环 |
| focused | `exp_focused` | — |
| sleepy | `exp_sleepy` | — |
| greeted | `exp_greet` | `motion_greet` 一次 |
| displeased | `exp_angry` | — |
| thinking | `exp_think` | `motion_think` 轻循环 |
| proud | `exp_proud` | — |

缺映射 → `exp_calm` + `idle`。dormant → 降参或滤镜（优先 Cubism 参数，其次 CSS 罩层）。

### 4.3 交互 → 演出

| 用户动作 | 系统 | Live2D |
|---|---|---|
| 点舞台（头/身 hit） | 现有 `facePoke` + toast | `motion_poke` / `greet`；短暂 `greeted` |
| 关系档变化 | `relationship:stage` | 旁白文案变；可选短 `nod` |
| 重新认识成功 | `relationshipReset` | 愣住 → idle（一次） |
| 流式思考（若本页可见） | `faceState=thinking` | `exp_think` |

映射表权威放 `frontend/src/components/face/live2d/mapping.ts`（或同层单文件），禁止卡片内散落魔法字符串。

---

## 5. 模型与素材闸门（开工前必须过）

大肥鱼当前是 **静态 PNG 槽**，没有 `.moc3`。真 Live2D **必须先有模型**：

| 选项 | 说明 | 推荐 |
|---|---|---|
| **M-a 定制大肥鱼 Live2D** | 委托制作与现皮一致的 Cubism 4 模型 + 7 表情 + poke/idle | **产品一致首选**；工期与费用单独立项 |
| **M-b 临时官方 Free Material** | SDK 附带 Haru 等，仅用于技术尖刺 | 可做 L0；**不可**当正式默认皮上主页 |
| **M-c 采购现成可商用模型** | 需授权覆盖桌面分发 + 改参 | 备选；品牌可能漂移 |

**闸门**：未选定 M-a/M-c 并入库前，前端可合入 **L0 尖刺（M-b + feature flag）**，人格页默认仍可走 PokeFace，flag 打开才挂 Live2D。

资源落盘建议：

```text
frontend/public/live2d/<model-id>/
  *.model3.json / *.moc3 / textures/ / motions/ / expressions/
```

大文件是否进 git：优先 Git LFS 或发版资源包；PR 说明包体增量。

---

## 6. 许可与发版合规

| 组件 | 许可要点 | 动作 |
|---|---|---|
| Cubism Core | 专有；开发可试用；**发布**视主体是否个人/小规模企业豁免 | 法务/负责人确认主体与年销售；记录是否需 Publication License |
| Cubism Web Framework | Open Software License；保留 Copyright 声明 | 控制台或 About/许可证页保留官方要求文案 |
| pixi-live2d-display / PixiJS | MIT | 常规 NOTICE |
| 模型素材 | Free Material / 定制合同 / 商用授权 | 入库 `NOTICE.md`；禁止误用不可分发模型 |

发版 checklist 增一项：**Live2D 许可状态已勾**（未勾不得带 Core 的正式包）。

供应链：新增依赖走 AGENTS §9；`npm audit`；Core 二进制完整性校验（锁定版本号）。

---

## 7. 模块落点（拟）

| 模块 | 职责 |
|---|---|
| `frontend/src/components/face/live2d/Live2DStage.tsx` | Canvas 生命周期；可见时 init，卸载 destroy |
| `frontend/src/components/face/live2d/mapping.ts` | FaceState / 动作映射 |
| `frontend/src/components/face/live2d/useLive2DModel.ts` | 加载、错误、回落信号 |
| `frontend/src/components/settings/PersonaPresenceStage.tsx` | 人格页舞台：Live2D 优先，失败 → PokeFace |
| `SettingsSectionView` `persona` case | 改布局为舞台 + 此刻 + 关系/能力/画像 + 折叠规矩 |
| `PersonaCard` | 拆「此刻状态」与「规矩折叠」；去掉技术向主文案 |
| 测试 | 映射单测；舞台回落单测；无 WebGL 环境不炸 |

Rust：**不**解析 moc3；权限面无新增 fs scope（模型在前端静态资源）。若日后用户模型进 `$APPDATA`，再单独立项扩 scope 并写攻击面。

---

## 8. 文案方向（外壳）

| 位置 | 方向 |
|---|---|
| 页 blurb | 它是谁、跟你熟到哪、能帮你到哪 |
| 此刻 | 少术语；反对预算 → 「这阵子太顺着你了」等 |
| 画像 | 它对你的印象 |
| 宪法入口 | 它守着的规矩（N 条） |

宪法条目正文保持人格权威源，不在本方案改写。

---

## 9. 分期与验收

| 阶段 | 内容 | 验收 | 闸门 |
|---|---|---|---|
| **L0 尖刺** | flag + Pixi/Cubism 装载 + Free Material 模型在人格页转起来；失败回落 | 真机 macOS/Win 各一：能 idle、点一下有 motion；关 flag 无回归 | 可并行谈 M-a |
| **L1 舞台产品化** | 布局 §2；`FaceState` 映射；poke 接 `facePoke`；文案；折叠宪法 | 第一屏是脸不是列表；映射 7 态可演示 | L0 绿 |
| **L2 关系叙事** | 关系/能力卡并入故事区；reset 微演出；窄屏 | 无进度条；reset 语义不变 | L1 |
| **L3 正式模型** | 换上大肥鱼（或选定）Live2D；去掉样例模型；许可勾选 | 品牌一致；NOTICE 齐；包体写入发版说明 | **模型 + 许可** |
| **L4（可选）** | 形象页预览共用 Live2DStage；仍不强制 ChatPet | 两处销毁不泄漏 GL | L3 + 性能抽样 |

建议开工序：许可确认 ∥ L0 → L1 → L2；**L3 未完成前不默认对全体用户开 Live2D**（flag 或仅内测通道）。

---

## 10. 风险

| 风险 | 缓解 |
|---|---|
| 许可不够发版 | L0 可开发；正式默认开依赖 §6 勾选 |
| 无大肥鱼 moc3 | L0 用样例；L3 定制/采购 |
| WebView WebGL 差 / 耗电 | 仅本页挂载；隐藏即 destroy；回落 PokeFace |
| 包体膨胀 | 单模型；压缩纹理；评估 LFS |
| 与「本地优先桌宠」记忆错位 | Live2D 不进对话主路径强制路径；角标仍静态皮 |
| 新增依赖违反最小变更 | 集中在 `face/live2d/*`；PR 说明必要性 |

---

## 11. 待拍板（实施前）

1. **发版主体**：是否落在 Live2D「个人/小规模企业」豁免？谁负责勾 §6？  
2. **正式模型**：走 M-a 定制大肥鱼，还是 M-c 采购？预算与交期？  
3. **默认开关**：L3 前内测 flag，还是 L1 起对开发构建默认开、正式包关？  
4. **扩散范围**：是否承诺 L4 进形象页，或永远仅人格页？

---

## 12. 修订

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-12-04 | 首版：产品选定真 Live2D；人格页舞台 + Cubism/Pixi；图片皮回落；许可与模型双闸门 |
| → v2 | 2026-12-04 | 拍板锁定见 [`../v2`](../v2/index.md) |
