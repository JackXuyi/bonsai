# spec-p2 — 对话一致（空态 · Pet 裁景 · dormant）

> 依赖：[`plan-persona-3d/v3`](../../plan-persona-3d/v3/index.md) §3 / §4 P2；承接 [spec-p1-stage-shell](spec-p1-stage-shell.md)。

## 1. 范围

| 做 | 不做 |
|---|---|
| 对话空态大脸改 `Model3DStage` lg（与设置同角色；失败回落 PokeFace） | 每条消息 WebGL |
| ChatPet 使用 `STUDIO.camera.pet` 裁景（略抬、拉近） | 定制 GLB（P3） |
| `data-dormant` + 统一降饱和；占位网格 dormant 发/身同步 | 用户关 3D |

空态与 ChatPet **互斥**：`showPet={!empty}`，同时最多一个 Live 舞台。

## 2. 模块

| 路径 | 变更 |
|---|---|
| `EmptyStateFace.tsx`（新） | 从 ChatPane 抽出；挂 Stage |
| `studio.ts` | `camera.pet` + `applyStudioCamera` |
| `useModel3DCanvas.ts` | 场景就绪后按 mode 套 live/pet 机位 |
| `Model3DStage.tsx` | 根节点 `data-dormant` |
| `empty.css` / `composer.css` / `face.css` | 空态尺寸；Pet 框微调；dormant filter |
| `placeholderMesh.ts` | dormant 时发壳/ahoge 同降透 |

## 3. 验收

- [x] 空态见 `empty-state-face` + `model3d-stage`（或 fallback）
- [x] Pet 机位 z < Live z；相关 vitest 绿
- [x] `tsc --noEmit`；单文件 ≤700 行
- [ ] 真机：空态 ↔ 设置角色连续；dormant 灰感一致；Pet 不挡输入
