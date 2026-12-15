# Bonsai 架构 R2 后续 Roadmap（状态回填）

| 文档信息 | 内容 |
|---|---|
| 版本 | v3 |
| 日期 | 2026-11-30 |
| 状态 | **生效** — 相对 [v2](../v2/index.md) 纠偏下一优先与文档债；v2/v1 保留为历史 |
| 上游 | [v2](../v2/index.md)；[`docs/zh/index.md`](../../index.md)；[`runbook-l3-acceptance/v1`](../../runbook-l3-acceptance/v1/index.md) |
| 一句话 | **Phase 1–3 与 Skill auto M3 / §12 拆分已落地；L3 §1+§2 于 2026-12-15 全部通过（含人工验收）；主债转为 Chat-first 稳态与体验轨尾巴。富渲染与样式已并行，下一轮停新垂直** |

---

## 0. 相对 v2 的纠偏

| v2 表述 | v3 事实（2026-11-30） |
|---|---|
| §2.4「Skill auto M3」仍列下一优先 | **已实施**（[`plan-skill-auto-extract/v3`](../../plan-skill-auto-extract/v3/index.md)） |
| 文档索引仅泛提 | 已有 [`docs/zh/index.md`](../../index.md)；L3 执行勾选见 [`checklist.md`](../../runbook-l3-acceptance/v1/checklist.md) |
| 巨模块「触及才拆」举例仍像待办 | [`plan-line-budget-split/v1`](../../plan-line-budget-split/v1/index.md) **T0–T4 已实施**；其后仍遵守「触及才拆、禁止纯重构 sprint」 |
| `plan-task-card` / 能力线 P4-1 易被误读为未做 | 文首已回填**已实施**；权威后继见 planning / autonomy（能力 roadmap 同步回填） |

Phase 完成口径仍区分 L1/L2/L3；测试绿 ≠ 真机验收。

---

## 1. 三阶段状态（摘要）

| 阶段 | 状态 | 残余 |
|---|---|---|
| Phase 1 Reliability | **已实施**（R1–R5 L2） | L3 删会话抽查（checklist §1 D / §2 F） |
| Phase 2 Intelligence | **已实施**（I1–I3 L2；I4 可选） | I4 评测棘轮 / 隐式 L3 |
| Phase 3 Autonomy | **已实施**（A1–A5 L2；jobs 统一） | L3：杀进程恢复、写工具不双写（checklist §2 G） |

详细方案仍以各 `plan-*-phase*/v1` 为准；本页只做排期状态权威回填。

---

## 2. 下一迭代优先（产品打磨，少开新垂直能力）

1. **Chat-first 主路径稳态**：本地闲聊 → 云端 FC 授权 → 任务卡恢复（对照 [`runbook-l3-acceptance/v1`](../../runbook-l3-acceptance/v1/index.md) A–E 与 [执行勾选](../../runbook-l3-acceptance/v1/checklist.md)）。
2. **闭合分散 L3 尾巴**：Reliability M5、Autonomy M6、cloud-forced M2、perception M3，以及邮件 Automation / 屏幕 / 注入 / MCP 抽检（checklist §2）。
3. **文档纪律**：新方案一律 `docs/<domain>/vN/index.md`；扁平 `plan-*.md` 只做状态纠错，不继续加长正文。
4. **触及才拆巨模块**（AGENTS §12）：已拆者不再开纯重构 sprint；仅当改动触及超限文件时同 PR 拆到 ≤700。

**已并行，下一轮停新垂直。** Markdown 富渲染（[`plan-md-rich-render/v2`](../../plan-md-rich-render/v2/index.md) M0–M5 已实施；2026-12-08 无 `unsafe-eval` 抽检已过，载体为 Chrome，`tauri build` WebView 未复验）与语义 CSS → Tailwind（[`plan-tailwind-migration/v1`](../../plan-tailwind-migration/v1/index.md) 域迁移完成，残余 token/reset 与 preflight 仍关）已在本页 1–4 之外落地。下一轮不再开工新垂直能力；主债仍是上面 1–2 的 L3 / Chat-first。

**明确缓做**：语音、完整 Computer Use、跨设备、Vector Hybrid（仍跟能力 roadmap 触发条件）。

**能力 backlog（非本迭代阻断）**：语音（P2-3，W4 触发）。数据可携带（P2-5）**L2 已随 W3 落地**，残余为换机 L3。P4-2 设置「工具审计」完整页与权限档位一览已成品化（L2）；勿再按「整项未做」排期，残余为 L3 真机勾选。

**产品体验并行轨（不改本页工程优先）**：[`roadmap-warm-personal-agent/v1`](../../roadmap-warm-personal-agent/v1/index.md)：W1–W3 **L2** 已完成；**W0 已闭合**（2026-12-15）；W4 触发驱动；真机尾巴含 W1-T5/T7、W2-T7、W3 换机。

---

## 3. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v3 | 2026-12-15 | 回填：L3 checklist §2 F–J 人工验收通过；W0 闭合 |
| v3 | 2026-12-13 | 回填：L3 checklist §1 全部通过；下一优先收敛为 §2 F Forget 级联（W0-T2）；W0 仍未关闭 |
| v3 | 2026-12-08 | 富渲染无 unsafe-eval 抽检已过（Chrome；`tauri build` WebView 未复验）。同日：下一优先写明已并行、下一轮停新垂直；P2-5 对齐 W3（L2 已落地，残余换机 L3） |
| v3 | 2026-12-08 | 回填：W0/L3 checklist 复验未闭合（作废 11-30 虚签）；体验轨交叉引用同步 |
| v3 | 2026-11-30 | 纠偏：Skill M3 / 行数拆分已实施；下一优先收敛为 L3 + Chat-first；链 checklist；交叉引用 warm-personal-agent 体验轨 |
| v2 | 2026-11-25 | 回填 Phase 1–3 已实施；纠正 UTC/Forget/恢复基线；下一优先改为打磨 |
| v1 | 2026-11-24 | 初稿与分阶段方案锚点 |
