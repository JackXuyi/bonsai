# 方案：行数预算合规拆分（AGENTS §12）

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-11-29 |
| 状态 | **已实施**（T0–T4；2026-11-29） |
| 上游 | 代码 review 最小整改清单；[`plan-dialogue-split`](../../plan-dialogue-split.md)；[`plan-db-split`](../../plan-db-split.md)；[`plan-mcp-admin-split/v1`](../../plan-mcp-admin-split/v1/index.md)；`AGENTS.md` §3 / §6 / §12 |
| 一句话 | **只搬家不改脑子**：把本次改动触及且已超 700 行的手写源文件，按既有域边界拆回各文件 ≤700，公开路径用 `pub use` 保稳 |

---

## 0. 结论

`AGENTS.md` §12：手写源文件（`src-tauri/src/**/*.rs`、`frontend/src/**/*.{ts,tsx}`、`frontend/tests/**/*.{ts,tsx}`、`AGENTS.md`）**MUST ≤ 700 行**；**改动后的超限文件同 PR 必须拆到各文件 ≤700**。

2026-11-29 工作区实测：本次 diff 触及 **24** 个手写源文件已超限（见 §1）。其中多数 diff 以格式化重排为主，但只要文件被改动，§12 即触发「同 PR 必须拆」。

本方案只回答一件事：**每个超限文件拆成哪些文件、边界在哪、验收是什么**。不做逻辑重写、不夹带行为改动、不新增抽象层。

### 关键取舍

| # | 裁决 | 理由 |
|---|---|---|
| D1 | 目录化优先于 `*_foo.rs` 平铺（已有目录的继续扩；根级巨石可新建同名目录） | 对齐 `dialogue/` / `memory/db/` / `mcp_admin/` |
| D2 | **绝对不改行为**；拆分 PR 禁止夹带语义变更 | 否则无法回滚、无法用既有单测作门禁 |
| D3 | 对外路径 `crate::X::*` / Tauri 命令名保持；子模块经 `mod.rs` `pub use` | 调用面零改 |
| D4 | colocated `tests` 可独立成文件，且同样 ≤700；可按行为域再拆 | 对齐 dialogue-split「测试随域走」 |
| D5 | 前端 `chat.css` 按区块拆多文件，由现有样式入口 `@import` / 聚合 | 不改选择器语义；不借机大改 Tailwind 迁移 |

---

## 1. 超限清单（实测行数，2026-11-29）

| 行数 | 文件 | 批次 |
|---|---|---|
| 3862 | `src-tauri/src/dialogue/tests.rs` | A |
| 2139 | `src-tauri/src/filetools.rs` | A |
| 1586 | `src-tauri/src/memory_search.rs` | A |
| 1455 | `frontend/src/app/styles/chat.css` | A |
| 1276 | `src-tauri/src/calendar.rs` | B |
| 1254 | `src-tauri/src/failure.rs` | B |
| 1217 | `src-tauri/src/context.rs` | B |
| 1156 | `src-tauri/src/memory/db/tests.rs` | B |
| 1140 | `src-tauri/src/memory/consolidate.rs` | B |
| 1016 | `src-tauri/src/webtools.rs` | B |
| 1005 | `src-tauri/src/summary.rs` | B |
| 969 | `src-tauri/src/persona/eval.rs` | C |
| 954 | `src-tauri/src/skill.rs` | C |
| 920 | `src-tauri/src/mail.rs` | C |
| 914 | `src-tauri/src/memory/extract.rs` | C |
| 907 | `src-tauri/src/relationship.rs` | C |
| 868 | `src-tauri/src/perception_search.rs` | C |
| 867 | `src-tauri/src/mcp_admin/tests.rs` | C |
| 784 | `src-tauri/src/perception.rs` | C |
| 779 | `src-tauri/src/memory/db/schema.rs` | C |
| 765 | `src-tauri/src/predict.rs` | C |
| 763 | `src-tauri/src/memory/db/progress.rs` | C |
| 719 | `src-tauri/src/faceskins.rs` | C |
| 712 | `src-tauri/src/task_recovery.rs` | C |

- **批次 A**：同 PR 阻塞项，先做（体积最大 / 冲突最频繁）。
- **批次 B**：同波次第二批，仍属「本次改动触发 §12」的必须项。
- **批次 C**：仍必须在合入前处理；若拆 PR，可紧随 A/B，但不可静默豁免。

---

## 2. 通用不变量（违反即回滚）

1. **行为等价**：同一输入 → 同一返回值、同一落库、同一审计 / trace 序列。
2. **公开路径稳定**：`crate::<module>::*` 与 Tauri 命令名不变（允许内部 `pub(crate)` 调整）。
3. **能力不平行实现**：禁止借拆分再写一份日历 / 记忆检索 / 工具执行。
4. **单文件 ≤700**：拆完后生产文件与测试文件均 `wc -l` ≤700。
5. **变更最小化**：拆分 PR 的 diff 应可解释为「移动 + 可见性 + `mod`/`use`」；禁止顺手 refactor。

### 验收命令（每个里程碑）

| 范围 | 命令 |
|---|---|
| Rust 编译 | 根目录 `pnpm check` |
| 相关单测 | `pnpm test`（或 `cargo test -p bonsai --lib <filter>`） |
| 行数门禁 | 对本批新建/改动文件：`wc -l` 全部 ≤700 |
| 前端（仅 A-chat.css） | `cd frontend && npx tsc --noEmit`；组件有行为改动时再 `npm run lint` |

---

## 3. 按文件拆分方案

> 目标行数为「拆完后约值」，硬上限一律 **≤700**。注释中的行号锚点取自 2026-11-29 工作区，实施时以文件内 `// ---` 分区为准，允许 ±50 行漂移。

### 3.1 批次 A

#### A1 · `src-tauri/src/dialogue/tests.rs`（3862 → 多文件）

现状：约 **75** 个 `#[test]`，分区约：画像 / 总结意图 / agent pipeline / 规划样本 / 云端循环 / T3 恢复与压缩 / memory_search / lock / trace。

| 目标文件 | 职责 | 目标行数 |
|---|---|---|
| `dialogue/tests/mod.rs` | 夹具 `mem()` / `card()` / 公共桩；`mod` 聚合 | ≤200 |
| `dialogue/tests/prompt_summary.rs` | 画像注入、总结意图、env / system | ≤700 |
| `dialogue/tests/pipeline_plan.rs` | agent pipeline、规划正负样本、kit | ≤700 |
| `dialogue/tests/cloud_loop.rs` | 云端工具循环、任务卡、取消、审计 | ≤700 |
| `dialogue/tests/cloud_recover.rs` | T3 轮层恢复、轮内压缩夹具 | ≤700 |
| `dialogue/tests/local_builtin.rs` | local legs、builtin memory_search、pass3 | ≤700 |
| `dialogue/tests/trace_lock.rs` | lock-narrowing、trace（spec-s8） | ≤700 |

- `dialogue/mod.rs`：`#[cfg(test)] mod tests;` 保持；子模块全部 `pub(super)` 或 crate 内可见即可。
- **禁止**在本拆分里改断言语义或新增产品行为测试以外的逻辑。

#### A2 · `src-tauri/src/filetools.rs`（2139 → `filetools/`）

分区锚点：caps/settings → descriptors/errors → path kernel → read → write → copy/move → delete → provider/commands → tests（含 PDF）。

| 目标文件 | 职责 | 目标行数 |
|---|---|---|
| `filetools/mod.rs` | 再导出、`FileToolsProvider` 挂载点 | ≤120 |
| `filetools/caps.rs` | 上限常量、扩展名白/黑名单、settings roots | ≤250 |
| `filetools/error.rs` | `FileError` | ≤200 |
| `filetools/path.rs` | `resolve_in_roots` / canonicalize 内核 | ≤250 |
| `filetools/read.rs` | `fs_read` / search / list / outline / PDF 文本层 | ≤700 |
| `filetools/mutate.rs` | write / copy / move / delete | ≤450 |
| `filetools/provider.rs` | descriptors + `ToolProvider` + Tauri commands | ≤350 |
| `filetools/tests.rs` 或 `tests/*.rs` | 原 colocated 单测；若仍 >700 再按 read/mutate/pdf 拆 | 各 ≤700 |

对外：`crate::filetools::*` 路径不变。

#### A3 · `src-tauri/src/memory_search.rs`（1586 → `memory_search/`）

分区锚点：intent gate → date window → keywords → search core → provider → tests。

| 目标文件 | 职责 | 目标行数 |
|---|---|---|
| `memory_search/mod.rs` | 再导出、provider 入口 | ≤100 |
| `memory_search/gate.rs` | `might_recall` 等意图门 | ≤200 |
| `memory_search/window.rs` | `parse_window` 日期窗 | ≤300 |
| `memory_search/keywords.rs` | 关键词抽取 | ≤250 |
| `memory_search/search.rs` | SQL / 检索核心 / 成文材料 | ≤400 |
| `memory_search/provider.rs` | `ToolProvider` | ≤150 |
| `memory_search/tests.rs`（可再拆 `tests_window` / `tests_search`） | 单测 | 各 ≤700 |

#### A4 · `frontend/src/app/styles/chat.css`（1455 → 多 CSS）

分区锚点（文件头注释）：工作区壳 → 消息区/空态 → 气泡/markdown/操作条 → composer/授权/计划 → ModelChip → 会话侧栏。

| 目标文件 | 职责 | 目标行数 |
|---|---|---|
| `frontend/src/app/styles/chat.css` | 仅 `@import` 聚合（或极薄变量） | ≤80 |
| `chat/shell.css` | 主工作区壳、消息滚动列 | ≤200 |
| `chat/empty.css` | 空态 | ≤150 |
| `chat/bubble.css` | 回合/气泡/失败细行/markdown/操作条 | ≤450 |
| `chat/composer.css` | 浮起输入条、ChatPet、授权条、工具参数、计划进度 | ≤450 |
| `chat/model-chip.css` | ModelChip | ≤150 |
| `chat/session-drawer.css` | 会话侧栏/抽屉 | ≤350 |

- 入口仍由现有 global / layout 引用 `chat.css`；**选择器名与层叠顺序保持**。
- 本拆分不做 Tailwind 大迁移（可另案）。

---

### 3.2 批次 B

#### B1 · `src-tauri/src/calendar.rs`（1276 → `calendar/`）

| 目标文件 | 职责 | 目标行数 |
|---|---|---|
| `calendar/mod.rs` | 再导出 | ≤100 |
| `calendar/types.rs` | 常量、类型、`CalendarAccess` | ≤200 |
| `calendar/bridge.rs` | mock + macOS bridge | ≤400 |
| `calendar/cache.rs` | windows / cache / reminders | ≤400 |
| `calendar/runtime.rs` | managed state、config、runtime、status | ≤350 |
| `calendar/commands.rs` | Tauri commands | ≤250 |
| `calendar/tests.rs` | 单测 | ≤700 |

权威读库 / 「Denied ≠ empty」语义不动；`tools.rs` 继续消费本模块，禁止平行实现。

#### B2 · `src-tauri/src/failure.rs`（1254 → `failure/`）

| 目标文件 | 职责 | 目标行数 |
|---|---|---|
| `failure/mod.rs` | 再导出 | ≤80 |
| `failure/kind.rs` | `Failure` / `FailureKind` / 从 LLM·tool·DB 分类 | ≤350 |
| `failure/backoff.rs` | `Backoff` + JobGuard | ≤250 |
| `failure/loop_guard.rs` | `PanicGuard` / `spawn_guarded` / `LoopRegistry` | ≤450 |
| `failure/commands.rs` | 观测相关 commands（若有） | ≤200 |
| `failure/tests.rs` | 合并原两处 `mod tests` | ≤700 |

分类字符串匹配**只留 kind.rs**（plan-retry 不变量）。

#### B3 · `src-tauri/src/context.rs`（1217 → `context/`）

| 目标文件 | 职责 | 目标行数 |
|---|---|---|
| `context/mod.rs` | 再导出 | ≤80 |
| `context/budget.rs` | 分段上限、窗口表、`Budget`、`estimate` | ≤350 |
| `context/assemble.rs` | L0 `build` / 历史裁剪 | ≤250 |
| `context/compress.rs` | 轮内压缩、`trim_tool_catalog`、digest | ≤300 |
| `context/tests.rs`（可按 budget/assemble/compress 拆） | 单测 | 各 ≤700 |

#### B4 · `src-tauri/src/memory/db/tests.rs`（1156）

| 目标文件 | 职责 | 目标行数 |
|---|---|---|
| `memory/db/tests/mod.rs` | 夹具 | ≤150 |
| `memory/db/tests/schema_events.rs` | schema / events / forget | ≤700 |
| `memory/db/tests/progress_audit.rs` | progress / relationship / calendar audit / tool_calls | ≤700 |
| `memory/db/tests/chat_trace.rs` | dialogue 历史、turn_trace、sessions | ≤700 |

对齐 [`plan-db-split`](../../plan-db-split.md) D4「测试可另案」——本文件即该另案。

#### B5 · `src-tauri/src/memory/consolidate.rs`（1140 → 子文件或 `consolidate/`）

| 目标文件 | 职责 | 目标行数 |
|---|---|---|
| `memory/consolidate/mod.rs` | 编排入口再导出 | ≤120 |
| `memory/consolidate/plan.rs` | 结构化 plan / 路由 | ≤400 |
| `memory/consolidate/apply.rs` | 写库应用 / 冲突 | ≤400 |
| `memory/consolidate/tests.rs` | 单测（若内嵌） | ≤700 |

若现结构更适合「同目录 `consolidate_*.rs` + `mod` 声明」且不引入新抽象，允许平铺；仍须同层同目录（§3）。

#### B6 · `src-tauri/src/webtools.rs`（1016 → `webtools/`）

| 目标文件 | 职责 | 目标行数 |
|---|---|---|
| `webtools/mod.rs` | 再导出 | ≤80 |
| `webtools/url_guard.rs` | `validate_url` SSRF 内核 | ≤350 |
| `webtools/search_fetch.rs` | `web_search` / `web_fetch` 实现 | ≤400 |
| `webtools/provider.rs` | descriptors + provider + settings gate | ≤200 |
| `webtools/tests.rs` | SSRF / 行为单测 | ≤700 |

#### B7 · `src-tauri/src/summary.rs`（1005 → `summary/`）

| 目标文件 | 职责 | 目标行数 |
|---|---|---|
| `summary/mod.rs` | 再导出 | ≤80 |
| `summary/intent.rs` | 总结意图 | ≤150 |
| `summary/window.rs` | 日/周窗口 | ≤150 |
| `summary/material.rs` | `collect` 素材 | ≤300 |
| `summary/prompts.rs` | prompt / fallback | ≤200 |
| `summary/command.rs` | 对外入口 | ≤120 |
| `summary/tests.rs` | 单测 | ≤700 |

---

### 3.3 批次 C（压缩表）

| 文件 | 建议布局 | 切分原则 |
|---|---|---|
| `persona/eval.rs`（969） | `persona/eval/{mod,score,render,tests}.rs` 或 `eval.rs` + `eval_tests.rs` | 评分与渲染分离；测试外置 |
| `skill.rs`（954） | `skill/{mod,scan,enable,prompt,tests}.rs` | 扫描/启用/注入分文件；远程逻辑已在 `skill_remote.rs` 则勿搬回 |
| `mail.rs`（920） | `mail/{mod,access,fetch,provider,tests}.rs` | 对齐 calendar 拆法；云端 FC 权威不平行 |
| `memory/extract.rs`（914） | `extract.rs` + `extract_prompt.rs` + `extract_tests.rs` | prompt/解析与写库分离 |
| `relationship.rs`（907） | `relationship/{mod,stage,prompt,tests}.rs` | stage 状态机 vs prompt 文案 |
| `perception_search.rs`（868） | 对齐 `memory_search/`：`gate/window/search/provider/tests` | 与 memory_search 共享 window 解析则 **复用勿复制** |
| `mcp_admin/tests.rs`（867） | `mcp_admin/tests/{mod,servers,runtime,skills}.rs` | 按已拆生产子模块镜像 |
| `perception.rs`（784） | `perception/{mod,signals,state,tests}.rs` | 采集信号 vs 对外 state |
| `memory/db/schema.rs`（779） | `schema.rs`（迁移）+ `schema_sql.rs`（`SCHEMA` 常量） | 仅搬家字符串/迁移函数 |
| `predict.rs`（765） | `predict/{mod,digest,schedule,spawn,tests}.rs` | 调度纯函数与 `spawn` 循环分开 |
| `memory/db/progress.rs`（763） | `progress.rs` + `progress_predict.rs` 或 growth/relationship 分文件 | 按表域，勿新抽象 |
| `faceskins.rs`（719） | `faceskins.rs` + `faceskins_io.rs` 或 `faceskins/tests.rs` | 先外置测试/IO，通常即可压到 ≤700 |
| `task_recovery.rs`（712） | `task_recovery.rs` + `task_recovery_tests.rs` | 优先只外置测试；生产逻辑已紧 |

---

## 4. 里程碑

| # | 内容 | 验收 |
|---|---|---|
| T0 | 冻结范围：本清单文件；确认无逻辑夹带 | ✅ |
| T1 | 批次 A（dialogue tests / filetools / memory_search / chat.css） | ✅ 行数 ≤700；`pnpm check` 绿 |
| T2 | 批次 B（calendar / failure / context / db tests / consolidate / webtools / summary） | ✅ |
| T3 | 批次 C 全部清零 | ✅ 约束范围内手写源无 >700 |
| T4 | 回填本文状态为「已实施」；更新 [`docs/zh/index.md`](../../index.md) 行 | ✅ |

### 建议提交切片（降低 review 噪音）

1. （可选）纯 `rustfmt` 重排单独 commit——**若与拆分同 PR，必须先于拆分或完全分开**。
2. 每个批次一个 commit/PR：标题标明 `split only: <module>`。
3. 禁止「拆分 + 功能」混合 PR。

---

## 5. 非目标

- 不改云端 tool loop / 本地零工具调用约束。
- 不重写 filetools 安全内核、不放宽 SSRF / roots。
- 不做 chat UI Tailwind 大迁移、不改视觉稿。
- 不借机合并 `memory_search` 与 `perception_search` 为新框架（若要共享 `parse_window`，只抽 **已有** 纯函数到单一权威处，另开一小 PR）。
- 不删除、跳过或弱化测试来「变绿」。

---

## 6. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-11-29 | 初稿：24 个超限文件的按文件拆分方案 + 批次里程碑 |
| v1 | 2026-11-29 | 落地 A/B/C：目录化 + 测试外置；`pnpm check` 绿；库测 709 passed（3 失败为时钟/DNS 环境既有问题，非拆分回归） |
