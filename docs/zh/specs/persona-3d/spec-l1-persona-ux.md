# spec-l1 — 人格页全交互 + 文案产品化

> 依赖：[`spec-l0-live-stage.md`](spec-l0-live-stage.md)。对应 [`plan-persona-3d/v2`](../../plan-persona-3d/v2/index.md) §4.1 / §9 L1 / §10。

## 1. 范围

| 做 | 不做 |
|---|---|
| 大舞台：头随指针（限幅）、Raycaster 分部位 hit、双击回正、悬停高亮 | ChatPet 子集（L5） |
| 点击 head/face → poke；body → pat 本地反馈 + 仍可走 poke | 真实骨骼 GLB（L3） |
| 人格卡：「此刻」置前 + 人话；宪法/表达收为「它守着的规矩」默认折叠 | 关系卡大改（L2） |
| 首次进入舞台 hint（localStorage 一次） | 形象页（L4） |

## 2. 模块

| 路径 | 变更 |
|---|---|
| `placeholderScene.ts` | hit 网格 `userData.hitPart`；头组可 lookAt；悬停材质 |
| `useModel3DCanvas.ts` | `mode: "stage" \| "pet"`；stage 启用 lookAt/raycast/dblclick |
| `mapping.ts` | 已有 `hitClip`；补 toast 短句可选 |
| `Model3DStage.tsx` | `size=lg` → mode stage |
| `PersonaPresenceStage.tsx` | 首次 hint |
| `PersonaCard.tsx` | 文案与结构 |
| 测试 | hit 映射；PersonaCard 文案；hint 键 |

## 3. 交互契约（stage）

| 输入 | 行为 |
|---|---|
| 指针移动（未拖） | 头组 lookAt 限幅（约 ±0.35 rad） |
| 拖转 | 同 L0 绕 Y；拖转中暂停 lookAt |
| 单击 + raycast `head`/`face` | `onPoke`（facePoke 管线） |
| 单击 + raycast `body` | 短 pat 缩放反馈；可同调 `onPoke` 或仅本地（本 L1：**仍 onPoke**，便于感知） |
| 单击未命中网格 | 忽略或整模 poke（本 L1：**整模 poke**） |
| 双击 | yaw 缓动回默认展示角 |
| 悬停 hit | 该 mesh emissive 微亮 |

`mode=pet`（预留）：无拖转环绕、无双击回正、无 lookAt（L5 再用）。

## 4. 文案

| 位置 | 文案 |
|---|---|
| CardHead | 标题「此刻」；副题「底子定了；换模型也还是它」 |
| 反对预算 overdue | 「这阵子太顺着你了」 |
| 反对预算未 overdue | 「还会顶你两句」或隐藏数字墙，改一句温和说明 |
| 规矩折叠 summary | 「它守着的规矩（N 条）」合并宪法+表达入口，或两 details 但标签口语化 |
| 舞台首次 hint | 「拖一拖 · 点头点身 · 双击回正」（存 `bonsai-persona-3d-hint-v1`） |

## 5. 验收

- [ ] stage 模式：lookAt / 分部位 / 双击回正在真机或浏览器可感知
- [x] `tsc --noEmit`；相关 vitest 绿（合入前机检）
- [x] 人格卡第一屏先「此刻」、规矩默认折叠
- [x] 首次 hint 只出现一次（清 localStorage 可再现；键 `bonsai-persona-3d-hint-v1`）
- [x] 单文件 ≤700 行
