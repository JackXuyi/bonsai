# 方案：个人助手任务执行与交付（Task Delivery）

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-03 |
| 状态 | **M0–M5 已实施**（2026-12-04）— 任务交付主线闭合 |
| 上游 | [`plan-planning.md`](../../plan-planning.md)；[`plan-autonomy-phase3/v1`](../../plan-autonomy-phase3/v1/index.md)；[`plan-chat-agent-inline/v1`](../../plan-chat-agent-inline/v1/index.md) / [`v2`](../../plan-chat-agent-inline/v2/index.md)；[`plan-files.md`](../../plan-files.md) / [`v2`](../../plan-files/v2/index.md) / [`v3`](../../plan-files/v3/index.md)；[`plan-app-workspace-memory/v1`](../../plan-app-workspace-memory/v1/index.md)（**并入本方案 M0**）；[`plan-jobs/v1`](../../plan-jobs/v1/index.md)；[`roadmap-agent-capabilities.md`](../../roadmap-agent-capabilities.md) G-09 / C5；WorkBuddy 对比结论（任务执行与交付差距） |
| 定位约束 | 桌面养成系 **个人助手**（非办公工作台）；本地优先 / 云端 opt-in；本地零 `tools[]`；能力一份权威；Ask-first；Chat-first；**不**引入多 Agent / Computer Use / 云端 7×24 托管 |
| 一句话 | **在现有「计划外壳 + `cloud_tool_loop`」上补齐「模式 → 默认落盘 → 产物验收」三层，让个人任务能交得出本地可打开的结果，而不是再造一套 WorkBuddy** |

---

## 0. 一句话结论

WorkBuddy 的「任务执行与交付」差距，拆开其实是六件事。bonsai **已有内核**（云端 FC、结构化计划、任务恢复、`fs_*`、会话 workspace、内联 Ask、计划进度入聊），缺的是**个人助手语境下的产品闭合**：

| WorkBuddy 卖点 | bonsai 现状 | 本方案补法（个人助手形） |
|---|---|---|
| Ask / Plan / Craft 模式 | `tool_preset` + `plan_confirm` 半成品，Composer 无一等模式 | **M1**：会话级 Ask / Plan / Do |
| 任务独立 workspace + 默认可写 | 用户 roots 默认空；会话 workspace 可选 | **M0**：应用内 `workspace/` 默认落点（吸收 workspace 草案） |
| 右侧结果区 / 可验收产物 | 写成功只在 tool 摘要与审计里 | **M2**：聊天旁路 **产物条** + 会话产物清单 |
| 多任务并行工作台 | 多会话已有，缺「干活」心智 | **M5**：会话=任务槽；并行靠多会话，不做第二任务栏 |
| PPT / 报表 / 深度调研工厂 | 无垂直办公交付链 | **M4**：个人交付 Skill 包（笔记/整理/清单/周记），**不做企业 PPT 工厂** |
| 关客户端仍跑 / IM 遥控 | jobs 仅内置巩固/提醒/日报 | **明确不做云托管与 IM 遥控**；用户定时派活另立方案 |

**不做第二套 ReAct / 任务引擎**。执行仍只走 `execute_audited`；本方案只加模式闸门、默认落盘、产物投影与验收 UI。

---

## 1. 产品定位：个人助手交付，不是办公工作台

### 1.1 成功标准（用户可感知）

用户说完一句个人任务后，应能：

1. **看懂当前模式**（只问 / 先计划 / 直接干）；
2. **知道东西写到了哪**（默认应用工作区，或会话绑定目录）；
3. **在聊天里验收产物**（路径、打开/在访达显示、再改一版），而不必钻设置审计；
4. **中断后续得上**（复用已有 `task_resume`）；
5. **并行多件私事**靠多开会话，每会话一份 workspace 与模式。

### 1.2 典型任务（本期对焦）

| 场景 | 期望交付物 |
|---|---|
| 「把这段聊天整理成笔记」 | `workspace/notes/*.md`，产物条可打开 |
| 「整理下载里上周的截图到归档」 | 用户授权目录内整理结果 + 清单 md |
| 「根据记忆写一份本周小结」 | `workspace/exports/weekly-*.md`（可再走既有日报/周报） |
| 「先别改文件，告诉我你会怎么整理」 | Ask / Plan 模式：只读或只出计划，零写盘 |
| 「按这份计划开干」 | Plan → 用户确认 → Do，续跑同一 plan |

### 1.3 明确非目标

| 不做 | 理由 |
|---|---|
| WorkBuddy 式侧栏多任务工作台 + 右侧大结果区 | 与 Chat-first / 养成系主界面冲突；用会话 + 轻量产物条代替 |
| 预置 PPT / 海报 / 商业报表工厂 | 垂直重；个人助手优先文本与文件整理；需要时走 Skill/MCP |
| 云端 7×24 关客户端托管 | 违反本地优先与隐私默认；长任务用本机 jobs（另案） |
| IM 远程遥控（微信/Slack 等） | 攻击面与信任边界另立方案 |
| 多 Agent / 专家团 | roadmap 明确不做；与一人设冲突 |
| Computer Use / 浏览器自动化 | 缓做；本方案交付靠 `fs_*` / web 只读 / 既有工具 |
| 本地模型挂 `tools[]` 执行任务 | AGENTS 硬约束；复杂任务诚实要求云端 |
| 一揽子批准整份计划所有写操作 | Ask-first 宪法；仅「本会话此工具」已落地 |
| 覆盖写 / 递归删除 | 沿 plan-files；新建不覆盖 |

---

## 2. 现状锚点（代码事实）

| 事实 | 位置 | 含义 |
|---|---|---|
| `cloud_tool_loop` + 计划轮 + 状态桥 + 有界恢复 | `dialogue/cloud_loop.rs` | **执行内核已有**；勿重写 |
| `tasks.plan_json` / `plan_mode` / `confirm_mode` | schema ≥ v14；`audit.rs` | Plan 模式可挂 `confirm_mode=manual` |
| `plan_confirm` 默认 auto；Plan 强制 manual | `cloud_loop.rs` `plan_confirm_gate` + `PlanConfirmCard` | M3：确认卡三按钮；确认后 promote→Do |
| 计划进度已入聊（推翻旧 D6） | `plan-chat-agent-inline/v1`；`planStore`；`PlanStepsView` | 进度面复用；本方案加**产物面** |
| `sessions.workspace` + `tool_preset`（standard / read_only） | schema v24/v25；`session_set_workspace` | 模式与落点的会话钩子已在 |
| `fs_*` 用户 roots 默认空 → 常无法写 | `filetools` / `plan-files` | **交付断点**；需应用内默认 workspace |
| `tool_calls` 记路径侧信息、不记正文 | 审计表 | 产物清单可投影，无需第二审计 |
| `task_resume` / 写步骤幂等 | autonomy phase3 | 中断续跑已有；交付方案消费它 |
| 内联 Ask +「本会话允许」 | chat-agent-inline v2 | 写盘审批心智已建立 |
| 应用内 workspace 草案未合入 | `plan-app-workspace-memory/v1` | **本方案 M0 吸收并裁决** |

---

## 3. 总体架构

```text
Composer：模式 Ask | Plan | Do  +  （可选）会话 workspace 提示
        │
        ▼
会话状态：run_mode + tool_preset + plan_confirm + workspace
        │
        ▼
cloud_tool_loop（不重写）
  ├─ Ask  → kit 只挂 Read；禁止 write/shell；可不进计划轮
  ├─ Plan → 强制计划轮；confirm_mode=manual；确认前零副作用工具（仅读）
  └─ Do   → 现有默认：计划按需；confirm auto；写走 Ask / 工作区策略
        │
        ▼
execute_audited → fs_*（默认 location=workspace）/ 其它工具
        │
        ▼
tool_calls 审计 ──投影──▶ Artifacts（本回合 / 本会话 / 今日）
        │
        ├─▶ 聊天内产物条（打开 / 访达显示 / 「再改一版」）
        └─▶ task_finish → 日 memory 追加（引擎写，吸收 workspace 草案）
```

**分层原则**：

1. **模式是闸门，不是新引擎** — 只改挂载集与确认门，循环体不动。
2. **产物是审计投影** — UI 只读 `tool_calls` + 已知成功写路径；禁止平行「交付物表」除非投影不够再开 M+。
3. **默认落盘在应用沙箱** — 降低「先授权目录才能干活」的冷启动；用户目录仍逐个授权。
4. **Chat-first** — 产物条贴在回合旁，不做办公 IDE 三栏。

---

## 4. 核心设计

### 4.1 运行模式（Ask / Plan / Do）

| 模式 | 用户心智 | 挂载 / 闸门 | 计划行为 |
|---|---|---|---|
| **Ask** | 只问不改 | `tool_preset=read_only`；禁 `fs_write` / copy/move/delete / `shell_exec` / 有副作用 MCP | 不强制计划；有计划也只读执行 |
| **Plan** | 先想清楚再动手 | 同 Ask 的工具集，**另**允许产出/更新 `plan_json` | **强制**计划轮；`confirm_mode=manual`；确认前禁止写 |
| **Do** | 直接干活 | `tool_preset=standard`；写仍 Ask-first（工作区策略见 §4.2） | 现有 `plan_intent`；默认 `confirm_mode=auto` |

**存储**：

- 权威：`sessions` 增 `run_mode TEXT NOT NULL DEFAULT 'do'`（`'ask'|'plan'|'do'`），或 settings 按会话 KV；**推荐列**以便列表展示。
- 派生：写 `run_mode` 时同步 `tool_preset` + 本轮 `plan_confirm` 覆盖（Do→auto，Plan→manual，Ask→忽略确认门）。
- Composer 分段控件切换；切换**不**清历史，但清空未确认的 pending plan（若有）。

**与既有 `tool_preset` 关系**：`run_mode` 为产品概念；`tool_preset` 为挂载实现。禁止两处各写一套互斥逻辑——`build_agent_kit` 只读会话最终 preset。

**本地路径**：任意模式下本地仍零工具；多步/要写盘 → 诚实提示开云端。Ask 在本地仅等于「纯聊 + 记忆/感知召回腿」。

### 4.2 默认交付落点（应用工作区）— 吸收并裁决 workspace 草案

落地 [`plan-app-workspace-memory/v1`](../../plan-app-workspace-memory/v1/index.md) 的 M0 子集，并拍板其开放题：

| 议题 | 本方案裁决 |
|---|---|
| 总开关 | `tools.fs.enabled` 默认 **开**（仅暴露应用 `workspace/`；用户 roots 仍默认空） |
| 工作区写是否 Ask | **工作区内新建：Read 档直行**（降低交付摩擦）；**用户授权 root 内写：仍 Ask**；覆盖写仍禁止 |
| `location=workspace` | **做**：`fs_write` / `fs_read` 支持相对路径 + `location`；Rust 拼到 `app_data/workspace/` 再过 `resolve_in_roots` |
| 日 memory | **做**：`task_finish` 引擎追加 `app_data/memory/YYYY-MM-DD.md` |
| 会话 `workspace` 列 | 若用户绑定目录 → 该会话默认读写优先该目录（仍须在 roots 或等于绑定路径且已授权）；未绑定 → 应用工作区 |

目录布局沿用草案：

```text
app_data/
  workspace/          # 模型默认可读写沙箱
    exports/
    notes/
  memory/             # 引擎投影，模型只读（可选挂载）
  reports/            # 既有，不动
```

**安全不变量**：不可逃出 `workspace/`；symlink 逃逸拒绝；不暴露 sqlite / skills / keys。

### 4.3 产物面（Artifacts）

#### 数据

```rust
pub struct Artifact {
    pub path: String,
    pub op: &'static str,      // "write" | "copy" | "move" …
    pub task_id: Option<String>,
    pub session_id: String,
    pub created_at: String,
    pub bytes: Option<u64>,
}
```

投影函数（权威一份，建议 `filetools` 旁或 `memory/db/audit`）：

- `task_artifacts(conn, task_id)`
- `session_artifacts(conn, session_id, limit)`
- `day_artifacts(conn, day)`

只认成功的写家族工具（`fs_write` / `fs_copy` / 未来同族）；路径从审计 args 解析；**无正文**。

#### UI（Chat-first）

1. **回合产物条**：该 `task_id` 若有写成功 → 消息流底部卡片列出路径；操作：打开 / 在访达显示 / 「按这个再改一版」（预填 Composer）。
2. **会话抽屉小节「产物」**：本会话近期产物列表（只读）。
3. **设置 · 文件卡**：今日读写计数改走同一投影（与 workspace 草案对齐）。

**不做**：独立 IDE 式结果大区；产物正文应用内编辑器（v1 用系统默认应用打开）。

### 4.4 Plan → 确认 → Do（补齐 manual 门）

`plan-planning` D1 扩展位落地：

| 状态 | 行为 |
|---|---|
| Plan 模式产出计划 | 聊天内 **计划确认卡**（复用 `PlanStepsView`）：「按此执行」/「先改计划」/「取消」 |
| 「按此执行」 | 该会话切到 Do（或临时 `confirm_mode=auto` 续跑）；`task_resume` 或同轮放行执行写工具 |
| 「先改计划」 | 用户自然语言反馈 → 再跑计划轮更新 `plan_json` |
| Do + auto | 现状：有计划直接干 |
| Ask | 无确认卡；无写 |

确认卡是**控制面气泡/挂件**，不把逐步 tool 过程当 assistant 正文落库（沿 chat-agent-inline）。

### 4.5 并行：会话即任务槽（M5）— **已实施**

| WorkBuddy | bonsai |
|---|---|
| 新建任务 + 侧栏任务列表 | **新建会话**；标题可用 goal 前缀 |
| 每任务独立文件夹 | `sessions.workspace` 或回落应用 `workspace/sessions/<id>/`（`effective_workspace`） |
| 多任务进度总览 | 会话列表角标：`hasActivePlan` / `artifactCount` |

**并行互踩（裁决）**：未绑用户目录时，`location=workspace` 落到 `workspace/sessions/<session_id>/`（含 notes/exports）；已绑目录则共享应用 `workspace/`，任务目录走绝对路径。

### 4.6 个人交付 Skill（M4）

以 **Skill 包** 扩展交付形态，不进 Rust 垂直格式工厂：

| Skill | 状态 | 产出约定 |
|---|---|---|
| `personal-notes` | **已预置** | 结构化 markdown → `notes/`（`location=workspace`） |
| `file-triage` | **已预置** | 列表 + 建议归档；写/移仍经工具与 Ask；清单可落 `exports/triage-*.md` |
| `weekly-review` | **已预置** | 记忆 + `location=memory` 日记忆 → `exports/weekly-*.md` |
| `inbox-zero-light` | 缓做 | 下载目录整理（需用户 root）；未本期预置 |

落点：`src-tauri/resources/skills/<id>/SKILL.md`，启动由 `skill::seed_on_startup` 种入（旗标 `task_delivery_skills_seeded`，首次并入 `skill_enabled`）。Composer `/` 可 pin。

约束：Skill 仅云端注入；**不**平行实现 fs；复杂格式（docx/pptx）若要做，优先 MCP/外部工具，本方案不承诺。

---

## 5. 里程碑与验收

| 里程碑 | 交付 | 验收直觉 | 依赖 |
|---|---|---|---|
| **M0** 默认工作区 | `workspace/` 挂载、`location=workspace`、日 memory 引擎写、工作区写直行 | 云端开、无用户 root，「写一份小结」落在应用目录且可打开 | plan-files；吸收 workspace 草案 |
| **M1** 模式切换 | Composer Ask/Plan/Do；会话 `run_mode`；kit 按模式挂载 | Ask 下模型无法写文件；Do 下可写工作区 | M0；`tool_preset` |
| **M2** 产物条 | 投影 API + 聊天产物条 + 访达显示/打开 | 写成功后回合下出现路径，一点即开 | M0；审计字段稳定 |
| **M3** Plan 确认 | manual 确认卡 + 确认后执行 | Plan 先出步骤，点确认才写盘 | M1；planStore / resume |
| **M4** 个人 Skill 包 | ≥2 个预置 Skill + 文档约定路径（**已实施** 3 包） | `/personal-notes` 等落到 `notes/` / `exports/` | M0–M2；skill slash |
| **M5** 并行会话落点 | 会话子目录或绑定 workspace；列表轻量状态（**已实施**） | 两会话同时导出不互相覆盖 | M0；session UI |

**建议开工序**：M0 → M1 → M2 → M3；M4 可与 M3 并行；M5 在 M0 后随时可插。

每里程碑最小测试：

- Rust：路径闸门 / 模式挂载矩阵 / 产物投影解析；
- 前端：模式切换与产物条渲染；
- 真机：云端一轮「整理成笔记」从发话到访达打开。

---

## 6. 不变量（违反即回滚）

| ID | 不变量 |
|---|---|
| I1 | 不新增第二执行循环；动作只经 `execute_audited` |
| I2 | 本地 chat 永不挂 `tools[]`；交付能力云端专属 |
| I3 | 用户授权 root 内写 / 删改类仍 Ask-first；禁止计划一揽子放行 |
| I4 | 产物 UI 只投影审计，不另写权威「交付表」（除非投影证伪再开版） |
| I5 | 应用工作区不可逃逸；不暴露密钥与 sqlite |
| I6 | 外部/用户文件正文不直写 `facts`（G-12）；日 memory 是投影 |
| I7 | Chat-first：产物与确认在聊内；不做办公三栏主界面 |
| I8 | 不引入多 Agent、云托管任务、IM 遥控（本方案范围外） |

---

## 7. 裁决（2026-12-03 按推荐锁定）

| # | 问题 | 裁决 |
|---|---|---|
| Q1 | 工作区内 `fs_write` 是否免 Ask？ | **是**（仅新建）；用户 root 仍 Ask |
| Q2 | `tools.fs.enabled` 是否默认开并挂应用 workspace？ | **是**（未显式关闭时默认开） |
| Q3 | 并行会话是否强制子目录 `workspace/sessions/<id>/`？ | **Do 模式未绑目录时强制**（M5；M0 不建子目录） |
| Q4 | Plan 确认后是否自动切 Do？ | **是**（本会话；M3） |
| Q5 | 产物「打开」用系统默认应用还是 WebView 预览？ | **系统默认**（M2） |
| Q6 | 是否本期做用户可配「定时派活」job？ | **否**（归 jobs 扩展另案） |

M0 开工范围：应用 `workspace/` + `location=workspace` + 工作区写免 Ask + `task_finish` 日 memory；不含 Ask/Plan/Do UI、产物条、Plan 确认卡。

---

## 8. 文档与索引义务

- 本页为 Task Delivery 权威；[`plan-app-workspace-memory/v1`](../../plan-app-workspace-memory/v1/index.md) 保留为历史草案，文首加「已由 plan-task-delivery/v1 吸收」。
- 实施后回填 [`docs/zh/index.md`](../../index.md)、[`roadmap-agent-capabilities.md`](../../roadmap-agent-capabilities.md)（G-09 增强备注，不新开 G 编号除非评审要求）。
- 触及 `cloud_loop` / `filetools` / 会话表时遵守 AGENTS §12 行数上限，优先拆 colocated 模块。

---

## 9. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-12-03 | 初稿：相对 WorkBuddy「任务执行与交付」差距的个人助手补齐方案；吸收 workspace 草案为 M0 |
| v1.1 | 2026-12-03 | Q1–Q4 锁定；开始实施 M0 |
| v1.2 | 2026-12-03 | **M0 落地**：应用 workspace 默认挂载、`location=workspace`、工作区写免 Ask、`task_finish` 日 memory、FsStatus/FileCard 文案 |
| v1.3 | 2026-12-03 | **M1 落地**：`sessions.run_mode` + Composer 问/想/做；Ask/Plan→read_only，Plan 强制计划轮+manual 确认 |
| v1.4 | 2026-12-04 | **M4 落地**：预置 `personal-notes` / `file-triage` / `weekly-review`；`task_delivery_skills_seeded` 一种一次并默认并入 `skill_enabled` |
| v1.5 | 2026-12-04 | **M5 落地**：未绑目录时 `location=workspace` → `workspace/sessions/<id>/`；会话列表产物数 / 计划中角标 |
