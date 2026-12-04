# spec-p1 — 全局舞台壳（去相框 · hint 内嵌 · studio 权威）

> 依赖：[`plan-persona-3d/v3`](../../plan-persona-3d/v3/index.md) §2.2 / §4 P1；承接 P0 准大肥鱼占位。

## 1. 范围

| 做 | 不做 |
|---|---|
| 人格 / 形象舞台改 `stage-bleed`，去掉 `settings-panel` 白底相框 | 对话空态大脸（P2） |
| hint 叠在舞台下沿内侧（`pointer-events: none`） | 定制 GLB 入库（P3） |
| Live GLB / 占位 / Bake 共用 `studio.ts` 机位与灯光 | 用户「关闭 3D」设置项 |

## 2. 模块

| 路径 | 变更 |
|---|---|
| `PersonaPresenceStage.tsx` / `PresencePreviewStage.tsx` | 不用 `SettingsPanel`；根节点 `stage-bleed` |
| `face.css` | `.stage-bleed` / `.stage-bleed-hint`；lg 高度桌面 ≥280、窄屏 ≥220 |
| `glbScene.ts` | Live 透明底 + `STUDIO` 光/机位 |
| `studio.ts` / `bake.ts` | 已由 P0 落地；本阶段保持权威 |
| 测试 | presence / PersonaPresence / PresencePreview 断言 `stage-bleed` |

## 3. 验收

- [x] 人格 / 形象第一屏舞台无卡片边框与独立 hint 白条
- [x] hint 文案仍可读；首次 hint 键不变（`bonsai-persona-3d-hint-v1`）
- [x] `tsc --noEmit`；相关 vitest 绿
- [x] 单文件 ≤700 行
- [ ] 真机：消息烘焙头像与舞台可辨认为同一只（目视）
