# persona-3d specs — 索引

> 权威产品方案：[`plan-persona-3d/v2`](../../plan-persona-3d/v2/index.md)（双通道 · L0–L7）。  
> 观感升级：[`plan-persona-3d/v3`](../../plan-persona-3d/v3/index.md)（全局舞台 · 准大肥鱼占位 · P0–P3）。  
> 本目录把方案拆成可独立实施、独立验收的 spec；按序执行。

| Spec | 里程碑 | 依赖 | 状态 |
|---|---|---|---|
| [spec-l0-live-stage.md](spec-l0-live-stage.md) | L0 活舞台运行时 + 人格页挂载 + PokeFace 回落 | 无 | **已落地（代码）**；真机拖转/poke 待勾 |
| [spec-l1-persona-ux.md](spec-l1-persona-ux.md) | L1 全交互 + 文案 + 宪法折叠 | L0 | **已落地（代码）**；真机 lookAt/hit/双击待勾 |
| [spec-l2-relationship.md](spec-l2-relationship.md) | L2 关系叙事 | L1 | **已落地（代码）**；真机 reset 微演待勾 |
| [spec-l3-fatfish-glb.md](spec-l3-fatfish-glb.md) | L3 定制大肥鱼 GLB | L0；定制交付 | **工程路径已落地**；品牌 GLB 待入库 |
| [spec-l4-presence.md](spec-l4-presence.md) | L4 形象页共用舞台 | L0（不阻塞品牌 GLB） | **已落地（代码）**；真机跟跳/dispose 待勾 |
| [spec-l5-chatpet.md](spec-l5-chatpet.md) | L5 ChatPet 活 3D | L0 | **已落地（代码）**；真机 thinking/poke 待勾 |
| [spec-l6-bake-avatars.md](spec-l6-bake-avatars.md) | L6 烘焙管线 + 消息/顶栏 | L0 | **已落地（代码）**；真机七态可辨待勾 |
| [spec-l7-tray.md](spec-l7-tray.md) | L7 托盘动态图标 | L6 | **已落地（代码）**；真机彩色托盘待勾 |
| v3 P0（见方案 §0.1 / §4） | 准大肥鱼程序化占位 + 透明舞台 | L0–L7 | **已落地（代码）** |
| [spec-p1-stage-shell.md](spec-p1-stage-shell.md) | P1 全局舞台壳 · hint 内嵌 · studio 权威 | P0 | **已落地（代码）**；真机头像一致待勾 |
| [spec-p2-chat-continuity.md](spec-p2-chat-continuity.md) | P2 对话空态 / Pet 裁景 / dormant | P1 | **已落地（代码）**；真机连续性待勾 |
| [spec-p3-brand-glb.md](spec-p3-brand-glb.md) | P3 品牌 GLB 闸门 · Bake 同源 · morph | P2；**定制交付** | **工程已齐**；`model.glb` 待入库 |

## §A 公共约定

- **A1 方案优先**：冲突时以 `plan-persona-3d/v2` 为准；本目录只写可执行条款与验收。
- **A2 默认开**：开发 / 正式均启用 3D 路径；**禁止**用户设置项「关闭 3D」。仅运行时失败回落。
- **A3 回落**：活舞台失败 → `PokeFace`；烘焙/托盘失败 → 现有 PNG / `icons/tray.png`。
- **A4 禁止**：每条消息一个 WebGL；用户上传任意 glTF；关系进度条；迁 Electron。
- **A5 映射一份权威**：`frontend/src/components/face/model3d/mapping.ts`。
- **A6 依赖**：新增 `three`（及类型）须在 PR 说明必要性；不引入 Cubism。
- **A7 行数**：手写源文件 ≤700 行（AGENTS §12）；`model3d/*` 按职责拆文件。
- **A8 测试**：新公共组件 / hook 附最小 vitest；无 WebGL 环境不得抛未捕获异常。
