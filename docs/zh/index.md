# bonsai 中文文档索引

> AI / 人工默认从这里找入口。新方案 **MUST** 落在 `docs/<domain>/<version>/index.md`（见 `AGENTS.md` §7）；本页不重复正文。
>
> **指针核对**：2026-12-23 — 各领域以磁盘最新 `vN` 为准；能力矩阵文首 / §四为准（§三为历史快照）。主路径 opt-in / store 放锁 / IPC 收紧已合入；CI 含行数门禁与 clippy correctness/suspicious。

## 工程约束

- [`AGENTS.md`](../../AGENTS.md) — 全项目 MUST/SHOULD（含 §12 单文件 ≤700；本地可跑 `pnpm check:lines` / `pnpm clippy`）
- [`runbook-l3-acceptance/v1`](runbook-l3-acceptance/v1/index.md) — 发版前真机短清单（[执行勾选](runbook-l3-acceptance/v1/checklist.md)；**§1 + §2 2026-12-15 已全部通过**；**§K 换机仍待勾**；[真机尾巴剧本](runbook-l3-acceptance/v1/tails-playbook.md)）

## 架构路线

| 文档 | 说明 |
|---|---|
| [`roadmap-architecture-r2/v3`](roadmap-architecture-r2/v3/index.md) | **当前** R2 状态回填与下一优先（工程稳态轨；L3 §1+§2 已过；下一轮停新垂直） |
| [`roadmap-warm-personal-agent/v2`](roadmap-warm-personal-agent/v2/index.md) | **当前** 有温度 personal agent 体验轨（**W0 已闭合**；W1–W3 L2 已完成；换机 §K / W1-T5·T7 / W2-T7 真机尾巴；W4 触发驱动） |
| [`roadmap-warm-personal-agent/v1`](roadmap-warm-personal-agent/v1/index.md) | 历史（文首曾短暂写「W0 重新打开」，以 v2 / checklist 为准） |
| [`roadmap-architecture-r2/v2`](roadmap-architecture-r2/v2/index.md) | 历史（2026-11-25 回填） |
| [`roadmap-architecture-r2/v1`](roadmap-architecture-r2/v1/index.md) | 历史裁决 |
| [`roadmap-agent-capabilities.md`](roadmap-agent-capabilities.md) | 能力扩展主线（P2–P5；状态以文首 / 变更记录为准） |
| [`research-report.md`](research-report.md) | 立项调研 |

## 已版本化方案（优先读最新 vN）

| 领域 | 最新 |
|---|---|
| Reliability / Intelligence / Autonomy | `plan-reliability-phase1/v1` · `plan-intelligence-phase2/v1` · `plan-autonomy-phase3/v1` |
| Chat-first / presence / agent inline | `plan-chat-first-ui/v3` · `plan-presence-im/v4` · `plan-chat-agent-inline/v2` · [`plan-settings-split/v3`](plan-settings-split/v3/index.md)（已实施：Skill 右栏五枚 tab + 搜索；[v2](plan-settings-split/v2/index.md) 三 tab 页头未实施；[v1](plan-settings-split/v1/index.md) 双栏已实施） |
| 设置页控件行布局 | [`design-settings-layout/v1`](design-settings-layout/v1/index.md)（左标签 / 右数值；`PolicyControlRow`） |
| 设置页布局与颜色 | [`design-settings-layout/v3`](design-settings-layout/v3/index.md)（**已实施**：结构不变，只调间距与颜色；[v2](design-settings-layout/v2/index.md) 的导航改版不采用） |
| 页面布局与颜色质感 | [`design-optimization/v6-layout-color-polish`](design-optimization/v6-layout-color-polish/index.md)（**已实施**：结构不变；[预览](../../design/layout-color-polish.html)） |
| Files / mail / calendar FC | `plan-files/v3` · `plan-mail/v2` · `plan-calendar-cloud-fc/v1` · `plan-mail-cloud-fc/v1` |
| Personal Agent S1（办事入口 + 日历最小创建） | [`plan-personal-agent-s1/v1`](plan-personal-agent-s1/v1/index.md)（**L2 已实施**：云端+做 CTA；`calendar_create` Ask；M2 真机待） |
| Personal Agent S2（邮件发送 + 办完汇报） | [`plan-personal-agent-s2/v1`](plan-personal-agent-s2/v1/index.md)（**L2 已实施**：`mail_send` Ask；`delivery` 气泡；M2 真机待） |
| Personal Agent S3（Remind/Digest 进 action_rank） | [`plan-personal-agent-s3/v1`](plan-personal-agent-s3/v1/index.md)（**L2 已实施**：Remind≫Digest≫Ambient；真机待） |
| Personal Agent S4（换机 L3 + 未读汇总 Job） | [`plan-personal-agent-s4/v1`](plan-personal-agent-s4/v1/index.md)（**L2 已实施**：`mail_unread_digest`；换机 §K 待勾） |
| Jobs / skill auto | `plan-jobs/v1` · [`plan-skill-auto-extract/v4`](plan-skill-auto-extract/v4/index.md)（**部分实施**：M4 T2/T4/T5 + M5 + M6；T1/T3 未做；[v3](plan-skill-auto-extract/v3/index.md) 的 M3 已实施） |
| 数据可携带 | [`plan-data-portability/v1`](plan-data-portability/v1/index.md)（W3；密钥零导出；replace=暂存+重启） |
| Composer `/` 引 skill | [`plan-skill-slash/v1`](plan-skill-slash/v1/index.md)（已实施） |
| 外部 Skill 安装 | [`plan-skill-external/v1`](plan-skill-external/v1/index.md)（目录 / zip / GitHub，兼容 Agent Skills 包） |
| 应用升级 | [`plan-app-updater/v1`](plan-app-updater/v1/index.md)（**已实施** T0–T3；发版需 updater 签名 secret） |
| Web Search DeepSeek | [`plan-web-deepseek-search/v1`](plan-web-deepseek-search/v1/index.md)（**已实施 CI**；真机双路径待验；独立 Key，不复用 `llm_cloud_entries`） |
| Cloud forced recall | [`plan-cloud-forced-recall/v3`](plan-cloud-forced-recall/v3/index.md)（**已落地**：资料注入，不伪造 tool_call；[v2](plan-cloud-forced-recall/v2/index.md) M1、[v1](plan-cloud-forced-recall/v1/index.md) 历史） |
| Capability domain forced edges | [`plan-perception-forced-edge/v3`](plan-perception-forced-edge/v3/index.md)（P0+P1 Router 已实施，默认关；[v2](plan-perception-forced-edge/v2/index.md) / [v1](plan-perception-forced-edge/v1/index.md) 历史） |
| 行数预算合规拆分 | [`plan-line-budget-split/v1`](plan-line-budget-split/v1/index.md)（已实施；AGENTS §12） |
| Tailwind 样式迁移 | [`plan-tailwind-migration/v1`](plan-tailwind-migration/v1/index.md)（**域迁移完成**：语义 CSS 只剩 token/reset/高亮白名单；preflight 仍关；全 tab 截图未签） |
| 权限分级 + 审计 UI | 设置分区 `access` / `audit`（P4-2 成品化；权威见 [`roadmap-agent-capabilities`](roadmap-agent-capabilities.md) P4-2） |
| Agent 扩展缝 | [`plan-agent-seams/v1`](plan-agent-seams/v1/index.md)（**已落地** M0–M5：注册 / 会话日志 / 执行世界 / skill / MCP / 权限预设） |
| MCP / Skill 能力目录 | [`plan-capability-market/v2`](plan-capability-market/v2/index.md)（设置索引拆 MCP/Skill；目录嵌页内；[v1](plan-capability-market/v1/index.md) 数据面/Ask） |
| MCP 对齐 Cursor 体验 | [`plan-mcp-parity/v2`](plan-mcp-parity/v2/index.md)（**M1–M3 已落地**：Elicitation 表单 / Roots / URL / 虚拟化；L3 待抽检）；[`v1`](plan-mcp-parity/v1/index.md)（M1–M5 + L3 已闭环） |
| 微信本地聊天（只读） | [`plan-wechat-sidecar/v1`](plan-wechat-sidecar/v1/index.md)（裁决：不进 core / 不内置工具；经设置 · MCP 接入社区只读服务；市场已收录两款，默认停用） |
| 记忆分层 + 会话压缩 | [`plan-memory-layers/v1`](plan-memory-layers/v1/index.md)（**已实施** M0–M4；X/Y/Z + C0/C1/C2） |
| Tool 结果分段续读 | [`plan-tool-result-paging/v1`](plan-tool-result-paging/v1/index.md)（**已实施** M0–M3；全工具 A/B/C；真机 M4 待抽检） |
| 任务执行与交付 | [`plan-task-delivery/v1`](plan-task-delivery/v1/index.md)（**M0–M5 已实施**：工作区 · 模式 · 产物条 · Plan 确认 · 个人 Skill · 会话沙箱） |
| 产物右侧预览 | [`plan-artifact-preview/v1`](plan-artifact-preview/v1/index.md)（**已实施** M0–M2：点文件名只读预览；窄窗浮层；不编辑） |
| Markdown 富渲染 | [`plan-md-rich-render/v2`](plan-md-rich-render/v2/index.md)（**已实施** M0–M5；2026-12-08 Chrome 同 CSP 抽检过 mermaid/markmap/公式，`tauri build` WebView 未复验；[v1](plan-md-rich-render/v1/index.md) 历史） |
| 消息结构化展示 | [`plan-chat-structured-display/v2`](plan-chat-structured-display/v2/index.md)（**已实施** M1–M3 L2：搜索 / 日程卡挂正文下、`turn_trace.blocks_json` 落库回放；真机待验；[v1](plan-chat-structured-display/v1/index.md) 调研底稿） |
| HTML 生成 / 预览 / 下载 | [`plan-html-preview/v2`](plan-html-preview/v2/index.md)（**已实施** M1–M3：产物栏 HTML 铺满）；[`v1`](plan-html-preview/v1/index.md)（生成 / 相对图 / 另存；M0 待 L3） |
| 人格页 3D 形象 | [`plan-persona-3d/v3`](plan-persona-3d/v3/index.md)（**P0–P3 工程齐**；品牌 GLB 待入库）；契约 [`v2`](plan-persona-3d/v2/index.md)（L0–L7）；外发 brief [`brief-fatfish-3d/v1`](brief-fatfish-3d/v1/index.md)；spec：[`specs/persona-3d`](specs/persona-3d/README.md)。Live2D [`plan-persona-live2d/v2`](plan-persona-live2d/v2/index.md) 为历史裁决 |
| 上下文预算 | [`plan-context/v1`](plan-context/v1/index.md)（**已落地** P0–P2：128k 软预算 / 目录分裁 / 资料注入） |
| 会话观测 | [`plan-llm-call-trace/v1`](plan-llm-call-trace/v1/index.md)（P0+P1 已实施；P2 待）· [`plan-session-stats/v2`](plan-session-stats/v2/index.md)（**已实施**：底栏 Token 用量 / 上下文拆段弹层；[v1](plan-session-stats/v1/index.md) 历史） |
| 屏幕 / PDF / 注入 / 能力线 | [`plan-screen-l2/v1`](plan-screen-l2/v1/index.md)（已实施；真机待勾）· [`plan-pdf-read/v1`](plan-pdf-read/v1/index.md)（M0–M1 已落地）· [`plan-external-content/v1`](plan-external-content/v1/index.md)（已实施）· [`plan-ability-line/v1`](plan-ability-line/v1/index.md)（已实施） |
| 其它 | `plan-mcp-admin-split/v1` · `plan-app-workspace-memory/v1`（草案，已由 task-delivery 吸收）等 |

## 扁平 `plan-*.md`（历史实施记录）

下列文件多为早期落盘；**已实施**者以文首状态为准，细节以代码与上表版本化为准。新增量请建 `docs/<domain>/vN/`，勿继续加长 flat 正文。

`plan-memory` · `plan-persona` · `plan-predict` · `plan-morph` · `plan-relationship` · `plan-onboarding` · `plan-calendar` · `plan-agent-mcp-skill` · `plan-dialogue-split` · `plan-db-split` · `plan-store-lock` · `plan-structured-routing` · `plan-skill-auto-extract`（M0–M2；M3 见 v3，质量与抽象见 v4）· `plan-task-card`（**已实施**；后继见 planning / autonomy）· `plan-planning`（**已实施** T1–T7）· 及其余 `docs/zh/plan-*.md`

## 下一产品优先（非新垂直能力）

Chat-first 主路径稳态（opt-in / busy 锁 / `llm:ready` / store 放锁 / IPC）→ [L3 清单](runbook-l3-acceptance/v1/index.md) / [执行勾选](runbook-l3-acceptance/v1/checklist.md)（**§K 换机**）→ 触及巨模块再拆。工程权威排期见 [`roadmap-architecture-r2/v3`](roadmap-architecture-r2/v3/index.md)：**富渲染与样式已并行；S1–S4 写闭环 L2 已落地，下一轮仍停新垂直**。

温暖感体验排期见 [`roadmap-warm-personal-agent/v2`](roadmap-warm-personal-agent/v2/index.md)（W1–W3 **L2** 已完成；**W0 已闭合**；W4 触发驱动；换机 L3 与 W1/W2 真机尾巴另排）。

Personal Agent 写闭环：[`s1`](plan-personal-agent-s1/v1/index.md) · [`s2`](plan-personal-agent-s2/v1/index.md) · [`s3`](plan-personal-agent-s3/v1/index.md) · [`s4`](plan-personal-agent-s4/v1/index.md)（均 **L2 已实施**；真机 / §K 待勾）。
