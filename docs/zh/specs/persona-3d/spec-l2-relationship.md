# spec-l2 — 关系叙事（无进度条）

> 依赖：[`spec-l1-persona-ux.md`](spec-l1-persona-ux.md)。对应 [`plan-persona-3d/v2`](../../plan-persona-3d/v2/index.md) §9 L2；信息架构同 [`plan-persona-3d/v1`](../../plan-persona-3d/v1/index.md) §3.1。

## 1. 范围

| 做 | 不做 |
|---|---|
| 人格页故事区排序：理解 → 本事 → 印象 | 关系/能力进度条、分数外露 |
| 画像外壳「它对你的印象」（设置人格页） | 改 Rust 关系权威 / 重置语义 |
| 「重新认识」成功 → 舞台一次 reset 微演 | ChatPet / 形象页（L4–L5） |
| 窄屏（≤560）舞台保持置顶、故事区纵向 | 强制教程 / 关卡 |

## 2. 模块

| 路径 | 变更 |
|---|---|
| `SettingsSectionView` persona | 卡序：PersonaCard → Relationship → Ability → Profile |
| `ProfileCard.tsx` | `surface="persona"` 标题/副题人话 |
| `RelationshipCard.tsx` | reset 成功触发舞台微演；叙事保持无进度条 |
| `uiStore` | `pulseModel3DReset` / `model3dOneShotAt` |
| `placeholderScene` + canvas hook + Stage | `pulseReset`（愣住 → 回 idle） |
| 样式 | `.persona-story-panel` / 窄屏 |
| 测试 | RelationshipCard；Profile surface；oneShot 接线 |

## 3. 交互契约

| 输入 | 行为 |
|---|---|
| 「重新认识」两步确认成功 | toast 不变；`pulseModel3DReset()` → 舞台短愣（~0.9s）再回呼吸 |
| 关系档 `relationship:stage` | 既有旁白/drain；**本 L2 不强制** nod 动画 |
| 「重新练手」 | **不**绑 3D 微演（本事线只叙事 + toast） |

权威状态仍只来自 Rust；前端只消费与演出。

## 4. 文案

| 位置 | 文案 |
|---|---|
| Profile（persona） | 标题「它对你的印象」；副题「聊天里慢慢攒的；不对可以改」 |
| Profile（tools 默认） | 保持「用户画像」既有副题 |
| Relationship / Ability | 既有旁白；**禁止**进度条与分数 |

## 5. 验收

- [x] 人格页卡序符合 §2；无进度条 DOM
- [ ] 重新认识后舞台可感知愣一下（真机/有 WebGL 环境）
- [x] `tsc --noEmit`；相关 vitest 绿（合入前机检）
- [x] 单文件 ≤700 行
