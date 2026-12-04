# spec-l0 — 3D 活舞台运行时（尖刺）

> 依赖：无。对应 [`plan-persona-3d/v2`](../../plan-persona-3d/v2/index.md) §9 L0。  
> 目标：人格页第一屏出现可转的 3D 占位形象；WebGL 不可用时静默回落 `PokeFace`；开发/正式路径默认开。

## 1. 范围

| 做 | 不做（本 L0） |
|---|---|
| Three.js 场景生命周期（init / resize / dispose） | 定制 GLB（L3） |
| 程序化占位网格（可辨「角色」即可） | ChatPet / 消息 / 托盘（L5–L7） |
| 水平拖转 + 点击触发 poke 管线 | lookAt / 分部位 hit / 双击回正（L1） |
| `FaceState` → 占位材质色或简单变形 | 完整 morph 动画表 |
| 人格 section 挂 `PersonaPresenceStage` | 形象页替换（L4） |
| 映射表骨架 `mapping.ts` | 烘焙管线 |

## 2. 模块与落点

| 路径 | 职责 |
|---|---|
| `frontend/src/components/face/model3d/mapping.ts` | FaceState → 演出名（占位常量）；纯函数可单测 |
| `frontend/src/components/face/model3d/placeholderScene.ts` | 创建占位 Object3D / 灯光 / 相机参数 |
| `frontend/src/components/face/model3d/useModel3DCanvas.ts` | 绑定 canvas：渲染循环、拖转、失败回调 |
| `frontend/src/components/face/model3d/Model3DStage.tsx` | UI：canvas 或 `PokeFace` 回落；`data-testid="model3d-stage"` |
| `frontend/src/components/settings/PersonaPresenceStage.tsx` | 人格页舞台壳 + hint |
| `SettingsSectionView` `persona` | 舞台置顶，再跟现有卡片 |
| `settingsSections` blurb | 人话化（与方案一致） |
| CSS | `.model3d-stage` / canvas 尺寸（lg ≈ 200–240px 高） |

## 3. 行为契约

### 3.1 默认开

- 无 `localStorage` / 设置项关闭 3D。
- `Model3DStage` 挂载即尝试 WebGL；`WEBGL` 上下文创建失败或 `three` 抛错 → `fallback=true` 渲染 `PokeFace`。

### 3.2 交互（L0 最小）

- **指针拖动**（primary button）：绕 Y 轴旋转角色；限幅避免翻倒。
- **单击**（未拖或拖距 &lt; 阈值）：调用与 `PokeFace` 相同的 poke 路径（`facePoke` + toast / 浏览器演示 greeted）。
- 渲染循环在 `document.hidden` 或组件卸载时停止。

### 3.3 FaceState

- 订阅 `useUiStore.faceState`（及可选 dormant）：映射到占位体颜色或 scale 脉冲（实现自选，须经 `mapping.ts`）。
- 不在本 L0 接表情预览页。

### 3.4 人格页结构

```text
SecondaryChrome（blurb 更新）
PersonaPresenceStage（3D 或回落）
SettingsPanel
  PersonaCard | ProfileCard | RelationshipCard | AbilityCard
```

`PersonaCard` 正文本 L0 可不改；L1 再拆「此刻 / 规矩」。

## 4. 依赖

```bash
# frontend/
pnpm add three
pnpm add -D @types/three
```

禁止本里程碑引入 `@react-three/fiber`（减小表面；L1+ 若痛再评估）。

## 5. 验收

- [x] `cd frontend && npx tsc --noEmit`
- [x] model3d / PersonaPresenceStage 最小测绿（`tests/model3dMapping.test.ts`、`tests/Model3DStage.test.tsx`）
- [ ] 浏览器或 Tauri：打开 `/settings?section=persona` 见 3D 或 PokeFace 回落，无白屏
- [ ] 拖转可旋转；点击有 poke 反馈（Tauri 或浏览器演示）
- [x] 离开 section dispose（`useModel3DCanvas` cleanup 取消 rAF / dispose renderer）
- [x] 单文件 ≤700 行

## 6. 测试最低集

| 用例 | 期望 |
|---|---|
| `mapping` 对未知 state 回落 idle/calm | 纯函数 |
| `Model3DStage` 在强制 fallback / 无 WebGL mock 下渲染 `PokeFace` | RTL |
| 人格 section 存在 `data-testid="persona-presence-stage"` | RTL |
