# 方案：全表面 3D 形象（人格 · 形象 · ChatPet · 消息头像 · 托盘）

| 文档信息 | 内容 |
|---|---|
| 版本 | v2 |
| 日期 | 2026-12-04 |
| 状态 | **历史契约** — L0–L7 裁决锁定；工程落地权威见 [`../v3`](../v3/index.md)（P0–P3 齐）；承接 [v1](../v1/index.md)；契约正文见 [`specs/persona-3d`](../../specs/persona-3d/README.md) |
| 上游 | [v1](../v1/index.md)；[`plan-chat-first-ui/v3`](../../plan-chat-first-ui/v3/index.md)；[`plan-presence-im/v4`](../../plan-presence-im/v4/index.md)；[`plan-face-custom-skins.md`](../../plan-face-custom-skins.md) |
| 一句话 | **定制大肥鱼 3D 为唯一形象权威演出：设置大舞台可深交互；对话 ChatPet 活 3D；消息头像与托盘用同一烘焙管线出位图；开发/正式默认开；失败回落图片皮** |

---

## 0. 产品拍板

| # | 议题 | 裁决 |
|---|---|---|
| 1 | 发版主体 | **个人发版**（无 Cubism；开源 3D 栈 + 定制合同） |
| 2 | 正式模型 | **定制大肥鱼 3D**（glTF/GLB） |
| 3 | 扩散 | **形象页必扩**；本版起 **ChatPet / 消息头像 / 托盘一并 3D 化** |
| 4 | 默认开关 | **开发包 · 正式包均默认开**；失败 → `PokeFace` / 静态托盘回落 |

v1「明确不做：3D 替换 ChatPet / 消息头像 / 托盘」**废止**，改为本期范围。

顶栏 `PresenceBadge`（xs）本版 **跟随消息头像同一烘焙位图**（避免又挂一路 WebGL）；若实现期要砍范围，优先保 ChatPet + 托盘，xs 可暂回图片皮并记入 PR。

---

## 1. 裁决

| 旧结论 | 本方案 |
|---|---|
| v1：仅人格 + 形象预览 3D；ChatPet/消息/托盘继续图片 | **全用户可见「脸」表面统一 3D 权威**（活 canvas 或烘焙帧） |
| 多处各自 `<img>` / `PokeFace` | **一份 Model3D 运行时 + 一份 FaceState 映射**；展示分「活舞台」与「位图消费者」 |
| 托盘固定 `icons/tray.png` 模板图 | **随 FaceState（及可选 dormant）换烘焙图标**；失败回落默认托盘图 |

**仍明确不做**

- 角色商店、用户上传任意 glTF
- 全物理世界 / 迷你开放世界
- 口型对语音（W4）
- 关系/能力进度条
- 前端重写人格/关系权威
- 为 3D 迁 Electron
- **每条消息一个 WebGL 上下文**（禁止）

---

## 2. 表面矩阵

| 表面 | 组件现状 | 3D 形态 | 交互 |
|---|---|---|---|
| 人格页舞台 | 拟 `PersonaPresenceStage` | **活 WebGL** `Model3DStage` size=lg | 全套：拖转、lookAt、分部位点、双击回正、表情跟跳 |
| 形象页预览 | `presence-preview` / `PokeFace` lg | **活 WebGL** 同 Stage | 同左；与表情预览钮联动 |
| **ChatPet** | `ChatPet` → `PokeFace` md | **活 WebGL** 小舞台 | 子集：idle、表情跟跳、点触 poke；**不**做拖转环绕（防挡输入） |
| **消息头像** | `AssistantPresence` → `PokeFace` msg | **烘焙位图**（按条 `faceState` 取缓存帧） | 无 3D 指针；点击若有需求可升 poke（可选，默认不） |
| **托盘** | `tray.png` 模板 | **烘焙位图** → Rust `TrayIcon::set_icon` | OS 级点击仍只负责显窗；不在托盘内 WebGL |
| 顶栏 xs | `PresenceBadge` | **烘焙位图**（与消息同源缓存） | 同消息 |

回落：任一活舞台失败 → 该处 `PokeFace`；烘焙失败 → 现有 PNG 皮 / 默认 `tray.png`。

---

## 3. 架构：双通道

```text
                    ┌─────────────────────────┐
   FaceState 等 ──► │  face/model3d 映射权威    │
                    └───────────┬─────────────┘
                                │
              ┌─────────────────┴─────────────────┐
              ▼                                   ▼
   ┌────────────────────┐              ┌────────────────────┐
   │ LiveStage（WebGL）  │              │ BakePipeline        │
   │ 人格 / 形象 / Pet   │              │ 离屏渲染 → PNG/Bitmap│
   │ 共享或按页单例      │              │ 键: FaceState(+dormant)│
   └────────────────────┘              └─────────┬──────────┘
                                                 │
                                   ┌─────────────┼─────────────┐
                                   ▼             ▼             ▼
                             消息头像        顶栏 xs         托盘 icon
                             <img>          <img>        invoke set_tray_icon
```

### 3.1 LiveStage

- **单页至多 1** 个全交互大舞台（人格 / 形象）。
- ChatPet：**第二个**小上下文可接受，但优先 **同一 GL 适配器上的第二 canvas** 或「Pet 可见时大舞台已卸载」；禁止无上线地叠 3+ 个重场景。
- 进入设置大舞台时，ChatPet 可暂停渲染（页不可见）；回对话再 resume。

### 3.2 BakePipeline

- 启动或首次需要时，用离屏 Three 渲染器按七态（× dormant 可选）生成小图（建议 128² / 256²，消息用 88～128，托盘按平台）。
- 缓存内存 + 可选 `IndexedDB`；模型热更新时整表失效。
- **消息列表只读缓存**，滚动不触发 GL。
- 托盘：FaceState 变化防抖（如 300–500ms）后 `invoke('tray_set_face_icon', { rgba | path })`；Rust 校验尺寸/字节上限后 `set_icon`。

### 3.3 托盘特殊约束

| 点 | 处理 |
|---|---|
| OS 只吃位图 | 必须走 Bake，不能把 WebGL 塞进托盘 |
| macOS template | 角色彩色图需 **`isTemplate: false`**（或另产单色模板版）；与现白模版托盘策略切换，发版说明「托盘随表情变」 |
| 安全 | IPC 只接受本机烘焙路径或受限 raw；**禁止**前端传任意 URL 当图标 |
| 失败 | 回落 `icons/tray.png` |

---

## 4. 交互性

### 4.1 大舞台（人格 / 形象）— 同 v1

呼吸 idle、拖转、头随指针、分部位点触、双击回正、表情跟跳、关系微演、悬停高亮；动效预算不变。

### 4.2 ChatPet（提高对话在场）

| 交互 | 行为 |
|---|---|
| idle | 呼吸 |
| 流式 | `stateOverride=thinking` 跟跳 |
| 点触 | poke + toast（同现逻辑） |
| 禁 | 拖转环绕、双击改相机（避免误触输入区） |

### 4.3 消息头像 / 托盘

- 随该消息或全局状态换烘焙帧；无复杂指针交互。
- 托盘图标变化本身即「在场感」增强。

---

## 5. 技术选型

与 v1 相同核心：**Three.js（+ R3F 若合拍）+ glTF**；回落 `PokeFace`。

新增：

| 项 | 说明 |
|---|---|
| `tray_set_face_icon`（名拟） | Rust command：校验后更新 TrayIcon |
| Bake 工作子模块 | `face/model3d/bake.ts`：离屏 render → blob/png |
| 缓存 | `face/model3d/frameCache.ts` |

能力 / asset scope：烘焙若写 `$APPDATA/face_bake/*.png`，**须最小 scope + PR 写攻击面**；优先内存位图经 IPC 传 bytes，避免扩 fs。

---

## 6. 数据与模型

- 皮肤 `kind: "model3d"` / id `fatfish-3d`（同 v1）。
- FaceState → 动画映射同 v1；Bake 使用同一姿态的相机「证件照」机位（正脸略俯，稳定、可辨表情）。
- 定制 brief 追加：**烘焙友好**（剪影清晰、小尺寸可读）+ ChatPet 裁景框。

---

## 7. 许可与默认开

同 v1：个人发版、MIT 引擎、定制 NOTICE；开发/正式 **默认开**；无用户关 3D 开关。

发版 checklist 增补：

- [ ] ChatPet 活 3D 或回落验证
- [ ] 消息头像烘焙帧七态齐全
- [ ] 托盘随状态切换与回落默认图标
- [ ] 多消息滚动无额外 WebGL 上下文

---

## 8. 模块落点

| 模块 | 职责 |
|---|---|
| `face/model3d/Model3DStage.tsx` | 活舞台（lg / md=Pet） |
| `face/model3d/bake.ts` + `frameCache.ts` | 离屏烘焙与缓存 |
| `face/model3d/mapping.ts` | 映射权威 |
| `FaceBitmap.tsx`（名拟） | 消息 / xs：吃缓存帧的 `<img>` |
| `ChatPet.tsx` | 改挂 Model3DStage md |
| `AssistantPresence.tsx` / `PresenceBadge.tsx` | 改挂 FaceBitmap |
| `commands` + `tray` | `tray_set_face_icon` |
| 设置舞台 | 人格 / 形象 L4 |

---

## 9. 分期与验收

| 阶段 | 内容 | 验收 |
|---|---|---|
| **L0** | Three 尖刺 + 回落；开发/正式路径默认开 | 人格页能转能点 |
| **L1** | 人格布局 + 全交互 + 文案 | 第一屏 3D |
| **L2** | 关系叙事 | 无进度条 |
| **L3** | 定制大肥鱼 GLB | 品牌一致 |
| **L4** | 形象页共用 LiveStage | 预览 3D |
| **L5** | **ChatPet 活 3D** | 对话角上活体；poke；thinking；不挡 Composer |
| **L6** | **BakePipeline + 消息头像 + 顶栏 xs** | 长会话滚动无 GL 泄漏；七态帧正确 |
| **L7** | **托盘烘焙 + Rust set_icon** | 表情变托盘变；失败回落；macOS 彩色图标策略验证 |

开工序：定制 ∥ L0→L1→L2→L3→L4→**L5→L6→L7**。L5 可与 L4 部分并行（Pet 不依赖形象页）。

---

## 10. 风险

| 风险 | 缓解 |
|---|---|
| 对话页 + Pet 常驻 WebGL 耗电 | Pet 小分辨率、限 DPR、隐藏窗口 pause；回落开关仅运行时 |
| 双 canvas 显存 | 严格单 Pet + 设置页互斥；禁止消息行 GL |
| 托盘刷太勤 | 防抖；仅 state 变化 |
| macOS 彩色托盘观感 | 设计审一次小尺寸可读性 |
| IPC 图标攻击面 | 字节上限、尺寸白名单、不接远程 URL |
| 包体 | 单 GLB；烘焙不进 git |

---

## 11. 文案

设置页外壳同 v1。ChatPet / 托盘无新增用户说明书义务；首次人格舞台 hint 可保留。

---

## 12. 修订

| 版本 | 日期 | 说明 |
|---|---|---|
| [v1](../v1/index.md) | 2026-12-04 | 人格/形象 3D；显式不含 ChatPet/消息/托盘 |
| v2 | 2026-12-04 | **纳入 ChatPet 活 3D、消息/顶栏烘焙、托盘动态图标**；双通道架构；L5–L7 |
