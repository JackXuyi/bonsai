# spec-l4 — 形象页共用 LiveStage

> 依赖：[`spec-l0-live-stage.md`](spec-l0-live-stage.md)（运行时）；工程上不阻塞于品牌 GLB（[`spec-l3`](spec-l3-fatfish-glb.md) 缺模仍占位）。  
> 对应 [`plan-persona-3d/v2`](../../plan-persona-3d/v2/index.md) §2 / §9 L4。

## 1. 范围

| 做 | 不做 |
|---|---|
| 形象 `presence-preview` 换 `Model3DStage`（与人格页同契约） | ChatPet（L5） |
| 表情预览钮继续推全局 `FaceState`（舞台跟跳） | Bake / 托盘 |
| section 切换时 dispose，双页不同时挂载 | 用户「关闭 3D」开关（A2 禁止） |
| 窄屏舞台置顶（沿用既有 DOM 序） | 改 FaceSkin 上传语义 |

**皮肤卡**：图片皮 / 自定义皮仍服务 `PokeFace` 与后续烘焙；**不**作为关掉设置页活舞台的开关。活预览默认 3D，失败 → `PokeFace`。

## 2. 模块

| 路径 | 变更 |
|---|---|
| `PresencePreviewStage.tsx`（新） | 形象页舞台壳 + hint |
| `SettingsSectionView` `PresenceSection` | 挂舞台；去掉直挂 `PokeFace` |
| CSS | `.presence-preview` 兼容 model3d canvas |
| 测试 | `presence-render`：有 `model3d-stage`；无 WebGL 可回落 |

## 3. 行为

- 交互同人格大舞台：`mode=stage`（拖转 / lookAt / hit / 双击回正 / poke）。
- `PreviewPane` 改 `faceState` → 已有 `Model3DStage` 订阅，无需新总线。
- 人格 section 与形象 section **互斥渲染**（同一 `SettingsSectionView`）；卸载即 `useModel3DCanvas` cleanup。

## 4. 验收

- [x] `/settings?section=presence` 预览区为 3D 或 PokeFace 回落
- [x] `tsc` + `presence-render` / 相关 vitest 绿
- [ ] 真机：表情预览钮切换时舞台跟跳；离开 section 无 GL 泄漏感
- [x] 单文件 ≤700 行
