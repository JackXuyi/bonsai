# spec-l3 — 定制大肥鱼 GLB 加载

> 依赖：[`spec-l0-live-stage.md`](spec-l0-live-stage.md)（运行时）。闸门：**定制交付**（见 [`plan-persona-3d/v1`](../../plan-persona-3d/v1/index.md) §6 / §11）。  
> 对应 [`plan-persona-3d/v2`](../../plan-persona-3d/v2/index.md) §9 L3。

## 1. 范围

| 做 | 不做 |
|---|---|
| 资产目录 + `NOTICE` + 清单契约（路径 / hit / 动画名） | 形象页皮肤切换 UI（L4） |
| `GLTFLoader` 加载 `model.glb`；成功则替换程序化简模 | 用户上传任意 glTF |
| 加载失败 / 404 → **仍用占位网格**（非立即 PokeFace） | Bake / ChatPet（L5–L6） |
| hit / lookAt / cue / reset 微演尽量绑到 GLB 约定名 | 改 Rust / 扩 `$APPDATA` scope |

**品牌闸门**：仓库无正式 GLB 时，本 spec **工程路径可合入**；验收「品牌一致」待资产入库后勾。

## 2. 落盘

```text
frontend/public/live3d/fatfish-3d/
  NOTICE.md          # 许可 / 定制合同摘要（必有）
  README.md          # 投放说明（开发者）
  model.glb          # 定制交付后放入；大文件走 LFS/发版策略
```

静态 URL：`/live3d/fatfish-3d/model.glb`（Next/Tauri 同源静态；**禁止**远程任意 URL）。

## 3. 模块

| 路径 | 职责 |
|---|---|
| `model3d/manifest.ts` | `FATFISH_3D` 清单权威（url、hitMeshes、clips、morphs、headBone） |
| `model3d/sceneHandle.ts` | 共用 `Model3DSceneHandle` 类型 |
| `model3d/placeholderScene.ts` | 实现 handle；导出 createPlaceholderScene |
| `model3d/glbScene.ts` | `tryCreateGlbScene(url, aspect)` → handle \| null |
| `useModel3DCanvas.ts` | 先试 GLB，失败落占位 |
| `Model3DStage.tsx` | `data-asset="glb" \| "placeholder"`（可测） |

## 4. 清单契约（交付方须满足）

| 字段 | 约定 |
|---|---|
| 格式 | 单 `.glb`，嵌入纹理 |
| `hitMeshes` | 网格名 → `head` / `face` / `body`（缺则整模可点） |
| `headBone` 或头组名 | 供 lookAt 限幅 |
| clips | 至少映射 `idle` / `poke` / `pat`；建议 `greet` / `think` / `reset_pose` |
| morphs | 可选；与 `mapping.ts` FaceState 对齐 |
| 小尺寸可读 | 烘焙友好（L6） |

缺 clip/morph：**降级**为占位同款材质 tint + 本地 pulse，不回落 PokeFace。

## 5. 验收

- [x] 无 `model.glb` 时舞台仍为占位 3D；不白屏
- [x] `tsc` + 相关 vitest（manifest / 加载失败路径）
- [ ] 放入正式 GLB 后默认演出为定制模；hit/lookAt/cue 可感知
- [x] NOTICE 目录存在；未引入 Cubism / 远程模型 URL
- [x] 单文件 ≤700 行
