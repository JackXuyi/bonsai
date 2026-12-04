# spec-l6 — 烘焙管线 + 消息头像 + 顶栏 xs

> 依赖：[`spec-l0-live-stage.md`](spec-l0-live-stage.md)（场景/映射）；托盘 IPC 见 L7。  
> 对应 [`plan-persona-3d/v2`](../../plan-persona-3d/v2/index.md) §3.2 / §9 L6。

## 1. 范围

| 做 | 不做 |
|---|---|
| 离屏 Three 按七态烘焙小图 → 内存缓存 | 每条消息一个 WebGL |
| `FaceBitmap`：消息 / 顶栏只读缓存 `<img>` | 托盘 `set_icon`（L7） |
| 烘焙失败 → 内置大肥鱼 PNG 槽 | IndexedDB 持久（可后补） |
| `AssistantPresence` / `PresenceBadge` 换 FaceBitmap | 消息行 poke |

## 2. 模块

| 路径 | 职责 |
|---|---|
| `model3d/bake.ts` | 离屏 render → dataURL（preserveDrawingBuffer） |
| `model3d/frameCache.ts` | `ensureBakeFrames` / `getBakeFrame`；源 `bake` \| `png` |
| `model3d/FaceBitmap.tsx` | size=`msg` \| `xs`；无指针交互 |
| `skins.tsx` | `builtinFatfishSrc(state)` 回落权威 |
| `AssistantPresence` / `PresenceBadge` | 换挂 FaceBitmap |

## 3. 契约

- 键：`FaceState`（本 L6 不做 dormant 乘积；可选后续）。
- 尺寸：烘焙 128²；展示 CSS 约束（msg≈44、xs≈28）。
- **滚动不触发 GL**：仅 `ensureBakeFrames` 一次（或失败后仅 PNG）。
- 禁止远程 URL 当帧源。

## 4. 验收

- [x] 消息列表无 per-row WebGL；头像为 `<img>`
- [x] 无 WebGL 环境走 PNG 回落且不抛
- [x] `tsc` + 相关 vitest 绿
- [ ] 真机：七态帧可辨；长会话滚动无明显掉帧
- [x] 单文件 ≤700 行
