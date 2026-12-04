# 方案：人格与关系 · 3D 形象在场

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-04 |
| 状态 | **历史** — 已被 [`../v2`](../v2/index.md) 取代（追加 ChatPet / 消息头像 / 托盘 3D） |
| 上游 | Live2D 方案 v1/v2（历史）；[`plan-persona.md`](../../plan-persona.md)；[`plan-presence-im/v4`](../../plan-presence-im/v4/index.md)；[`plan-face-custom-skins.md`](../../plan-face-custom-skins.md)；[`roadmap-warm-personal-agent/v1`](../../roadmap-warm-personal-agent/v1/index.md)；[`research-report.md`](../../research-report.md) §3.1 |
| 一句话 | **人格页第一屏用可交互的定制大肥鱼 3D；开发/正式默认开；失败回落图片皮；再扩到形象页；交互强于点一下——拖转、分部位点触、表情跟状态、轻物理反馈** |

---

## 0. 产品拍板（继承并改写）

相对 Live2D v2 四项拍板，**只改渲染形态**，其余不变：

| # | 议题 | 裁决 |
|---|---|---|
| 1 | 发版主体 | **个人发版** — 不再依赖 Live2D Cubism Publication / 个人豁免；3D 栈以开源引擎 + **定制模型合同**为准 |
| 2 | 正式模型 | **定制大肥鱼 3D**（glTF/GLB：视觉贴现皮 + §5 表情/动作/碰撞体） |
| 3 | 扩散范围 | **承诺扩到形象页**（L4 必做） |
| 4 | 默认开关 | **开发包默认开 · 正式包默认开**；无「正式包关 3D」用户开关。WebGL/加载失败 → **自动回落 `PokeFace`** |

**相对 Live2D 方案的显式废止**：Cubism Core、`pixi-live2d-display`、`.moc3`、Live2D 版权声明 checklist **不再作为本产品路径**。历史文档 [`plan-persona-live2d`](../../plan-persona-live2d/v2/index.md) 仅作决策轨迹。

---

## 1. 裁决（相对历史）

| 旧结论 | 本方案 |
|---|---|
| research：严格动画可考虑 Electron；morph：**不做 Live2D** | **人格 + 形象预览用 WebGL 3D**；仍留 Tauri 2；顶栏 / 消息行 / ChatPet **继续图片皮** |
| Live2D v2：Cubism 舞台 | **Three.js（或等价）+ glTF 舞台** |
| 人格页 = 宪法列表 | 第一屏 = **3D 舞台 + 人话状态**；宪法默认折叠 |
| 皮肤 kind | **新增 `kind: "model3d"`**（正式 id：`fatfish-3d`）；与图片皮并存 |

**明确不做**

- 3D 替换 ChatPet / 消息头像 / 托盘
- 角色商店、用户上传任意 glTF（安全与包体）
- 全物理世界 / 布娃娃玩法、迷你开放世界
- 口型对语音（W4 另轨）
- 关系/能力进度条
- 前端重写人格/关系权威
- 为 3D 迁 Electron（接受 WebView 差异；回落兜底）

---

## 2. 目标

### 2.1 用户可感知

打开「人格与关系」→ 立刻是一只可转、可点、会喘气的大肥鱼 3D；表情跟 `FaceState`；点头/身有不同反馈；拖一拖会看你；关系用旁白而不是术语墙。

### 2.2 交互性（相对 Live2D 方案加码）

| 交互 | 行为 | 说明 |
|---|---|---|
| **呼吸 idle** | 循环 scale/骨骼呼吸 + 微晃 | 默认一直开 |
| **拖转视角** | 水平拖旋转角色（限制俯仰，避免翻底） | 指针 + 触控；松手缓动回「展示角」可选 |
| **眼神/头随指针** | 头骨或 lookAt 轻跟指针（限幅） | 可关；低端机可降级 |
| **分部位点触** | 头 / 脸 / 身体 / 手（若有）不同 hit | 头→害羞或 poke；身→拍一下；均走或旁路 `facePoke` |
| **双击** | 重置相机到默认展示角 | 发现性操作，不挡主路径 |
| **表情跟跳** | `FaceState` → morph / 动画片段 | 与表情预览、对话状态同源 |
| **关系微演** | 档变 / 重新认识成功 → 一次短动画 | 不播进度条 |
| **悬停高亮** | hit 区轻微 outline 或光泽 | 桌面指针；触控可省略 |
| **降级** | 无 WebGL / 加载失败 | 整舞台换 `PokeFace`，交互退回点脸 |

动效预算：同时最多 **1** 条表情动画 + **1** 条一次性动作 + idle；禁止叠三层骨骼乱舞。

### 2.3 工程

| 目标 | 说明 |
|---|---|
| 默认开 | 开发 / 正式均启用 3D 路径 |
| 可回落 | 技术失败 → 图片皮 |
| 单一映射 | FaceState / 部位 hit / relationship → 动画名，一份权威表 |
| 懒挂载 | 仅人格 /（L4）形象 section init；离开 dispose 全场景 |
| 包体可控 | 单 GLB；压缩网格与纹理；PR 写增量 |

---

## 3. 信息架构

### 3.1 人格与关系（先做）

```text
┌──────────────────────────────────────────────────┐
│ SecondaryChrome：人格与关系                       │
│ 它是谁、跟你熟到哪、能帮你到哪                     │
├─────────────────────────┬────────────────────────┤
│ 【3D 舞台】              │ 【此刻】                │
│ fatfish-3d · 可拖可点    │ 语气 · 表情 · 形态      │
│ 失败 → PokeFace          │ 一句人话               │
├─────────────────────────┴────────────────────────┤
│ 它对你的理解 + 重新认识                            │
│ 它办事的本事 + 重新练手                            │
│ 它对你的印象（画像）                               │
│ ▸ 它守着的规矩（宪法 + 表达 · 默认折叠）             │
└──────────────────────────────────────────────────┘
```

舞台下可有一行极短操作提示（首次）：「拖一拖 · 点头点身 · 双击回正」。

### 3.2 形象页（L4 必做）

同一 `Model3DStage` 替换/接入 `presence-preview`；选中 3D 皮走 WebGL，图片皮仍 `PokeFace`；表情预览钮继续推全局 `FaceState`。

---

## 4. 技术选型

| 层 | 选型 | 备注 |
|---|---|---|
| 引擎 | **Three.js**（优先经 **React Three Fiber + Drei** 若与现 React 18 合拍；否则裸 Three 封装 hook） | MIT；Web 桌面事实标准 |
| 模型 | **glTF 2.0 / `.glb`** | 单文件；morph target 或 animation clips |
| 交互 | 自研指针映射 + Raycaster hit；可用 Drei `OrbitControls` 裁剪版（禁用缩放或限缩放） | 不引入重型物理引擎（后期若要可用 cannon 轻量，**本期不做**） |
| 宿主 | Tauri 2 WebView；人格 → L4 兼形象 | 离开 dispose |
| 回落 | `PokeFace` | 零第二套表情语义 |

**不选**：Cubism/Live2D、Babylon（除非 R3F 踩死坑再评估）、Unity 嵌入、Electron 迁移。

新增依赖须走 AGENTS §6/§9：必要性写进 PR（交互舞台无法用 CSS/PNG 等价）。

---

## 5. 数据与映射

### 5.1 皮肤 kind

```ts
kind: "model3d"
id: "fatfish-3d"
name: "大肥鱼"
desc: string
modelUrl: string              // /live3d/fatfish-3d/model.glb
animations: Partial<Record<FaceState | "idle" | "poke" | "pat" | "reset", string>>
morphs?: Partial<Record<FaceState, string>>   // 若用 morph 而非 clip
hitMeshes: { head: string; body: string; face?: string; hand?: string }
```

图片皮逻辑不变。

### 5.2 FaceState → 演出

| FaceState | 动画 / Morph（建议名） |
|---|---|
| calm | `idle` + `morph_calm` |
| focused | `morph_focused` |
| sleepy | `morph_sleepy` / `anim_sleepy` |
| greeted | `anim_greet` 一次 |
| displeased | `morph_angry` |
| thinking | `anim_think` 轻循环 |
| proud | `morph_proud` |

缺映射 → idle + calm。dormant → 材质降饱和或动画降速。

### 5.3 部位 hit → 演出（提高交互性的核心）

| Hit | 优先演出 | 系统副作用 |
|---|---|---|
| 头 / 脸 | `anim_poke` 或害羞短片 | `facePoke` + toast |
| 身体 | `anim_pat` | 可选同一 poke 或仅本地动画 |
| 手（若有） | 挥手 / 缩回 | 本地动画为主 |
| 空白舞台 | 无 | — |

映射权威：`frontend/src/components/face/model3d/mapping.ts`。

---

## 6. 模型（定制大肥鱼 3D）

| 项 | 要求 |
|---|---|
| 格式 | 单 `.glb`（嵌入纹理）；Cubism/moc3 **不要** |
| 拓扑 | 移动/桌面友好面数（目标量级在定制 brief 写死，避免过重） |
| 表情 | 七态可辨（morph 或 clip） |
| 动作 | 至少 `idle`、`poke`、`pat`；建议 `greet`、`think`、`reset_pose` |
| 碰撞 | 导出可点网格或挂 invisible hit boxes，名称稳定 |
| 绑骨 | 头骨可 lookAt；勿强制完整手指 IK |
| 授权 | 定制合同含桌面客户端分发与改参 |
| 落盘 | `frontend/public/live3d/fatfish-3d/` + `NOTICE.md` |
| 大文件 | Git LFS 或发版策略；PR 写包体 |

**L0**：可用简模 / 开源 glTF 角色 **仅工程**；正式品牌默认必须是定制大肥鱼（L3）。无正式模时路径仍「默认开」，加载失败 → 图片大肥鱼回落。

---

## 7. 许可与发版

| 组件 | 路径 |
|---|---|
| Three / R3F / Drei | MIT NOTICE |
| 大肥鱼 GLB | 定制合同 + `NOTICE.md` |
| ~~Cubism Core~~ | **不适用** |

发版 checklist：

- [ ] 定制 3D 模型与 NOTICE 已入库（或确认回落路径可接受）
- [ ] 正式包默认走 3D；失败有 PokeFace 回落
- [ ] 个人发版主体未引入需改签的专有运行时

---

## 8. 默认开

| 构建 | 3D 路径 |
|---|---|
| 开发包 | **默认开** |
| 正式包 | **默认开** |

不设用户向「关闭 3D」开关。仅运行时回落。

---

## 9. 模块落点

| 模块 | 职责 |
|---|---|
| `face/model3d/Model3DStage.tsx` | Canvas / 场景生命周期 |
| `face/model3d/mapping.ts` | FaceState + hit 映射 |
| `face/model3d/useModel3D.ts` | 加载、错误、回落、dispose |
| `face/model3d/interactions.ts` | 拖转、lookAt、Raycaster、双击回正 |
| `settings/PersonaPresenceStage.tsx` | 人格舞台壳 |
| 形象预览（L4） | 共用 Stage |
| `SettingsSectionView` | persona / presence 布局 |
| `PersonaCard` | 此刻 vs 规矩；人话文案 |
| 测试 | 映射；回落；无 WebGL 不炸；交互单测能测的测（hit 名表） |

Rust 不解析 glTF；静态资源不扩 `$APPDATA` scope。

---

## 10. 文案外壳

与 Live2D v2 相同方向：页 blurb / 此刻人话化 / 画像「它对你的印象」/ 「它守着的规矩」。宪法正文不改。

首次进入舞台可有一次性 hint（localStorage 记已读）。

---

## 11. 分期与验收

| 阶段 | 内容 | 验收 | 闸门 |
|---|---|---|---|
| **L0 尖刺** | Three 接入；简模；人格页 idle + 拖转 + 点击；失败回落；开发/正式路径默认开 | macOS/Win：能转、能点；回落可用 | 并行启动大肥鱼 3D 定制 |
| **L1 舞台产品化** | §3.1 布局；七态；分部位 hit；lookAt；文案；宪法折叠；首次 hint | 第一屏是 3D；交互表 §2.2 主项可演示 | L0 绿 |
| **L2 关系叙事** | 关系/能力并入；reset 微演；窄屏 | 无进度条 | L1 |
| **L3 正式模型** | 换定制大肥鱼 GLB；去简模默认；NOTICE | 品牌一致；正式包装默认 3D | **定制交付** |
| **L4 形象页** | presence 共用 Stage；双处 dispose 无泄漏 | 形象页大脸 3D；性能可接受 | L3 + 抽样 |

开工序：定制 ∥ L0 → L1 → L2；L3 等模型；**L4 必做**。

---

## 12. 风险

| 风险 | 缓解 |
|---|---|
| WebView WebGL 差 / 耗电 | 懒挂载 + dispose；回落；限像素比 |
| 定制延期 | 正式品牌回落图片皮；路径保持默认开 |
| 包体过大 | 面数/纹理预算写进 brief；Draco/Meshopt 评估 |
| 交互过炫干扰设置 | 动效预算 §2.2；无强制教程关卡 |
| 依赖变重 | 集中 `face/model3d/*`；PR 论证 |

---

## 13. 修订

| 版本 | 日期 | 说明 |
|---|---|---|
| （Live2D v1/v2） | 2026-12-04 | 历史：Cubism 路径；见 `plan-persona-live2d` |
| v1 | 2026-12-04 | **改 3D**：glTF + Three；交互加码；继承默认开 / 定制大肥鱼 / 形象页必扩 / 个人发版 |
| → v2 | 2026-12-04 | ChatPet / 消息头像 / 托盘纳入，见 [`../v2`](../v2/index.md) |
