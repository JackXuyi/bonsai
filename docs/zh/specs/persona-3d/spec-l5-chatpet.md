# spec-l5 — ChatPet 活 3D

> 依赖：[`spec-l0-live-stage.md`](spec-l0-live-stage.md)。对应 [`plan-persona-3d/v2`](../../plan-persona-3d/v2/index.md) §4.2 / §9 L5。

## 1. 范围

| 做 | 不做 |
|---|---|
| `ChatPet` → `Model3DStage` size=`md`、`mode=pet` | 拖转 / lookAt / 双击回正 |
| 流式 `chatting` → `stateOverride=thinking` | 消息头像 / 托盘烘焙（L6–L7） |
| 点触 poke + toast（同 PokeFace） | 对话页叠设置大舞台（路由互斥即可） |
| WebGL 失败 → 原 `PokeFace` md | 用户关 3D 开关 |

## 2. 模块

| 路径 | 变更 |
|---|---|
| `Model3DStage.tsx` | `stateOverride?: FaceState`；回落传给 PokeFace |
| `ChatPet.tsx` | 挂 Stage；保留 `data-testid="chat-pet"` |
| `composer.css` / `face.css` | pet canvas 可点；尺寸贴合既有 84px 位 |
| 测试 | ChatPet 挂载；chatting 时 data-face/thinking；fallback |

## 3. 交互（pet）

| 输入 | 行为 |
|---|---|
| idle | 呼吸（占位/GLB） |
| `chatting` | cue=thinking |
| 单击 | `onPoke`（无拖转判定） |
| 禁 | 环绕拖、双击回正、头随指针 |

`pointer-events`：外壳可 `none`，canvas / 回落 face 须 `auto`（沿用现 ChatPet）。

## 4. 验收

- [x] 有消息会话见 `chat-pet` + `model3d-stage`（或 fallback face）
- [x] `tsc` + 相关 vitest 绿
- [ ] 真机：流式 thinking 可见；点 Pet 有 toast；不挡 Composer 输入
- [x] 单文件 ≤700 行
