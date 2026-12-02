# plan-agent-seams v1 — 基础能力缝

| 文档信息 | 内容 |
|---|---|
| 版本 | **v1** |
| 日期 | 2026-12-01 |
| 状态 | **已落地**（2026-12-02；`pnpm check` + 相关 `cargo test --lib` + 前端 `sessionPolicy` 已绿） |
| 上游 | 与 DeepSeek Harness（`dsh` master，开发者预览）的差异对照；[`AGENTS.md`](../../../../AGENTS.md) 信任边界 / 模型调用 / 能力一份权威；[`roadmap-agent-capabilities.md`](../../roadmap-agent-capabilities.md)（G-16 仍不做）；[`plan-files/v3`](../../plan-files/v3/index.md)；[`plan-skill-slash/v1`](../../plan-skill-slash/v1/index.md)；[`plan-context.md`](../../plan-context.md) |
| 排期关系 | 不改 [`roadmap-architecture-r2/v3`](../../roadmap-architecture-r2/v3/index.md) 的当前优先（L3 / Chat-first）。本方案是能力 backlog，按 M0→M5 串行落地 |
| 一句话 | 把「编译期工具清单 + 对话里拼上下文」收成六条可挂载的缝：注册、会话日志、执行世界、按需 skill、MCP 协议面、只收窄的权限预设。不引入 Cordis，不把本地聊天接上工具 |

---

## 0. 结论

Harness 的可替换性来自插件树。bonsai 要的是同一条纪律的最小形态：**新能力登记进一个挂载表，模型看见的历史从一张日志推导，文件和命令共用一套已有的授权目录。**

进程内静态登记就够。动态库、profile/bundle、HMR、SDK、无头入口都不做。

---

## 1. 现状锚点

| 现状 | 位置 | 对本方案的约束 |
|---|---|---|
| 内置工具是编译期 `Vec`，设置页与回合各读一次 | `agent_tools::builtin_tools`；`mcp_admin::build_agent_kit` | 两处条件必须收成同一张挂载表，否则还会漂 |
| 回合 kit 已经「每轮新建」 | `AgentKit` | 卸载 = 下一轮 `mount` 返回空。不做回合中热拔 |
| skill 正文注入 system，最多 2 个；`execute` 返回 `unsupported` | `skill::SIMULTANEOUS_SKILLS`；`cloud_util::skill_section` | `/` pin 的产品语义保留，注入机制在 M3 换掉 |
| 引擎包（日/周总结）故意不进通用 skill 段 | `SkillPack` / `AgentKit.engine_skills` | 继续排除，避免占掉 2 个正文名额 |
| 对话原文在 `events`，喂巩固与成长 | `memory/db` `events` | 工具协议**不得**写入 `events` |
| 模型历史由 `events` 配成 `Turn` 再交给 `context::build` | `context/assemble.rs` | 预算、digest、最近 2 轮保留都留在 `context` |
| `sessions.digest` 是记忆侧摘要 | `sessions.digest` / `digest_upto_event_id` | 与模型日志里的压缩摘要是两件事 |
| 文件边界是授权 roots + `resolve_in_roots` | `filetools` | workspace 只是指向其中某一个 root，不另建白名单 |
| `fs_write` 只创建、拒绝已存在文件 | `filetools/mutate.rs` | `fs_edit` 是更新路径，不改写 `fs_write` |
| 写操作 `ToolAccess::Ask`，且 `session_allow` 按工具名跳过后续询问 | `AskFirstGate` | 预设不能把 Ask 降成自动；`shell_exec` 不参加 `session_allow` |
| MCP 只有 `list_tools` / `call_tool` | `mcp.rs` | 资源、说明、列表刷新、取消是增量 |
| 本地零 `tools[]`；记忆/感知强制召回是代码层 | `dialogue` / AGENTS | 挂载表在本地仍可被设置页读取，本地聊天不挂可执行工具 |
| 接近 700 行的文件 | `cloud_loop.rs` 633、`runtime.rs` 589、`agent_tools.rs` 586、`skill/mod.rs` 564、`mcp.rs` 510 | 新逻辑进新文件；这些文件只做接线，禁止再净增撑破 |

---

## 2. 目标与非目标

### 2.1 目标

| # | 目标 | 完成判据 |
|---|---|---|
| G1 | 内置、skill、MCP 都是 `MountSource`，回合与设置页读同一张表 | 启用条件只写在 source 里 |
| G2 | 云端模型历史只从 `model_log` 推导 | 对话管线不再自己拼一份工具痕迹 |
| G3 | 会话可选一个已授权目录为 workspace；`fs_edit` 改已有文件；`shell_exec` 在该目录跑 argv | 越界路径与越界命令都拒绝 |
| G4 | skill 目录只含摘要；正文经 `skill_load` 进入，每轮最多 2 份 | system 里不再出现 skill 正文 |
| G5 | MCP 补上资源读取、服务器说明、列表刷新失败保留旧缓存、取消在 1 秒内回到模型 | 密钥与 header 不回前端 |
| G6 | 会话预设只能从目录里拿掉工具，不能把 Ask 改成自动 | `read_only` 下写工具既不可见也不会执行 |

### 2.2 非目标

- Cordis、动态库插件、运行时热加载、多 profile、SDK / ACP / 无头入口。
- 子代理、Agent Teams、Computer Use、浏览器自动化、SSH、LSP、PTC、workflow 引擎。
- 操作系统沙箱（Seatbelt / bwrap）。触发条件见 §8。
- 浏览器 OAuth 登录舞蹈。HTTP 头仍只存在 Rust 的服务器行里；状态接口继续不回传原值。
- 把 `sessions.digest` 并进模型日志，或把工具事件写进 `events`。
- 本地聊天挂 `tools[]` 或注入 skill。
- 放宽 `SIMULTANEOUS_SKILLS`、让 `fs_write` 覆盖已有文件、让预设或 `session_allow` 跳过 Ask。
- 改动现有 `fs_write` / `fs_delete` 的「本会话允许」行为。更严的只有新的 `shell_exec`。

---

## 3. 裁决

### D1 注册表是进程内静态表

```text
MountSource::settings_descriptors(conn)  → 设置页，不受本轮语句影响
MountSource::mount(ctx) -> Vec<Provider> → 本轮；空 = 未挂载
```

`mount/inventory.rs` 里一个函数列出全部分源。新增能力 = 新模块实现 trait + 在该函数加一行。`builtin_tools()` 改为调用各 source 的 `settings_descriptors`，禁止再手写第二份 `Vec`。

`build_agent_kit` 只做：构造 `MountCtx`、依次 `mount`、装审批门。记忆召回、感知、文件 roots、网页开关、日历/邮件的云端条件，搬进各自 source，行为与现在一致。

回合中途不卸载。关 MCP、关开关，下一轮生效。

### D2 本地零工具保持

`MountCtx.cloud == false` 时，除今天已经存在的记忆/感知强制召回腿外，source 的 `mount` 返回空。设置页仍展示描述，避免「本地列表空白、云端才出现」的两套清单。

### D3 模型可见历史单独一张表

`events` 继续做记忆与感知的事实来源。新建 `model_log`（不进 `ACTIVITY_KINDS`，巩固不读）：

| 列 | 含义 |
|---|---|
| `session_id` + `seq` | 会话内单调序号，唯一 |
| `kind` | `user` / `assistant` / `tool_call` / `tool_result` / `compaction` |
| `payload` | JSON。工具行含 name、参数摘要、结果摘要；**不**写密钥、header、env |
| `ts` | 写入时间 |

系统提示仍每次由人格与各段装配，不进 `model_log`。调试用的 `turn_trace` / `trace_steps` 仍是旁路，**不是**推导来源。

读路径只有 `derive_messages(session_id)`：按 seq 折叠；遇到 `compaction` 则丢掉它之前的行，保留摘要行。`context::build` 仍负责预算与「至少留最近 2 轮」。

旧会话：某会话的 `model_log` 为空时，打开会话时把该会话已有的 user/assistant `events` 按顺序回填。回填不出当年没落库的工具消息，工具痕迹仍只在 trace 里。回填完成后，该会话只读 `model_log`。M1 结束时删除「从 events 直接配模型历史」的路径，不留长期双读开关。

### D4 workspace 复用文件授权

`sessions.workspace` 为空或等于某一条已规范化的 `tools.fs.roots`。选中、清空都在 Rust 校验。用户去掉某个 root 时，指向它的 workspace 一并清空。

文件工具与 `shell_exec` 的工作目录用这个路径。未选 workspace 时，文件工具行为与今天相同（全部 roots）；`shell_exec` 拒绝执行。

### D5 命令不是 shell 字符串

`shell_exec` 参数是 `argv: string[]`（1..=8 段，每段 ≤ 1024 字符）。用 `std::process::Command` 直接执行，不经过 `sh` / `bash` / `zsh`。

- `argv[0]` 拒绝 `sh` `bash` `zsh` `dash`，拒绝含 `..` 的路径。
- 可执行文件只从 `/bin`、`/usr/bin` 和 workspace 内解析。
- 环境清空后只放 `PATH=/usr/bin:/bin`、`HOME`、`LANG`、`TMPDIR`（workspace 下的 `.bonsai-tmp-shell`，用完不删目录本身，单次输出文件随超时清理）。
- 工作目录 = workspace 的规范路径。
- 超时默认 15 秒，上限 30 秒。合并输出截断到 16_000 字符（与本地 MCP 摘要同量级）。
- 设置 `tools.shell.enabled` 默认关。关、或没有 workspace → source 不挂载，模型看不见这个工具。
- 每次调用都 Ask。审批卡展示 argv。**不**读取 `session_allow`，卡上不提供「本会话允许」。

### D6 `fs_edit` 只做唯一片段替换

参数 `path`、`old_string`、`new_string`。`old_string` 在文件中恰好出现一次，否则 `fs_edit_not_unique` 或 `fs_edit_missing`，文件不改。目标必须已存在、是普通文件、落在 roots 内。结果字节数沿用 `MAX_WRITE_BYTES`。权限 Ask。不创建文件、不删文件。

### D7 skill 正文改为工具结果

目录段只列 id 与 description（最多 24 条，description 沿用现有摘要截断）。模型调用 `skill_load`（`ToolAccess::Read`）取正文。成功取回的正文每轮最多 2 份，超出返回 `skill_budget`，不把正文放进结果。

Composer `/` pin 改为：引擎在模型开口前对通过校验的 id 执行 `skill_load`，结果写入 `model_log`。pin 占用当轮名额。引擎包仍由 `summary` 读取，不进目录、不进 `skill_load`。

M3 同一改动里删除 `skill_section` 的正文注入。不保留「系统提示一份、工具再一份」。

### D8 MCP 协议面增量

- 至少一个已连接服务器声明了资源时，才挂 `mcp_resources_list` 与 `mcp_resource_read`。名字带服务器名。只读文本；二进制拒绝。stdio 摘要预算 16_000，http 200。结果包上与网页相同的 untrusted 标记。
- 已连接服务器的 instructions 进入系统提示：单服务器 ≤ 2KB，合计 ≤ 4KB，外层标明 untrusted，与 L1 冲突时以 L1 为准。
- 工具列表：连接成功与设置页刷新时重拉。若所用 rmcp 版本能订 `tools/list_changed`，订上。刷新失败**保留**上一份 `tool_cache`。
- `dialogue_cancel` 置位后，在途 `call_tool` 在 1 秒内向模型返回 `mcp_cancelled`。当前 SDK 若不能中止 RPC，后台仍受现有 60 秒上限约束，不新增无界等待。
- 列表、状态、审计不回传 header、env、token。

### D9 预设只收窄

`sessions.tool_preset`：`standard`（默认，等于今天）或 `read_only`。

`read_only` 在挂载之后、进入目录之前，丢掉 `access != Read` 的描述符。执行入口再查一次，防止目录被绕过。预设不能把 Ask 改成自动，也不能把 `shell_exec` 放进 `session_allow`。

---

## 4. 不变量

1. WebView 不可信。workspace、preset、pin id、argv、路径都在 Rust 拒绝非法值。
2. 密钥、header、env、token 只留在 Rust，不进 `model_log`、审计摘要、前端状态。
3. 本地聊天零 `tools[]`、零 skill 正文。
4. 写与 `shell_exec` 保持 Ask。预设与会话白名单不能降级这条。
5. 能力一份实现：文件仍在 `filetools`，命令在新的 `shell` 模块，技能加载在 `skill`，MCP 连接在 `mcp`。挂载表只决定「本轮给不给模型看」。
6. `events` 仍是记忆事实；`model_log` 只服务模型回放。
7. 长调用（命令、MCP、读资源）不持有 DB 写锁。
8. 改动后的手写源文件 ≤ 700 行。新行为放新文件。

---

## 5. 分期

每期单独可合并。前一期的测试仍绿，才开下一期。

### M0 注册缝

无新用户可见能力。

- 新增 `src-tauri/src/mount/`：`MountCtx`、`MountSource`、`inventory`。
- 现有内置、skill、MCP 各一个 source，挂载条件从 `build_agent_kit` 搬出。
- `builtin_tools()` 改为汇总 `settings_descriptors`。
- 验收：设置页清单与「条件满足时的 kit 目录」来自同一次登记；关掉文件/网页/某个 MCP 后下一轮目录里没有对应名字；本地 `cloud=false` 的可执行目录仍为空（强制召回腿除外）。

### M1 会话日志

- `SCHEMA_VERSION` 升到 24：`model_log`，以及 `sessions.workspace`（M2 用，避免再升一次版本只加一列）。
- 用户句、助手句、工具调用与结果在写入现有 `events` / `tool_calls` 的同时追加 `model_log`。
- 打开旧会话时按 D3 回填。
- 云端历史改为 `derive_messages` → `context::build`。
- 验收：同一会话重开后，工具调用顺序与参数摘要仍在；压缩行之前的内容不进模型历史；巩固单测仍只看见 `events` 里的对话，看不见 `tool_call`；空 `model_log` 的旧会话回填后能继续聊。

### M2 执行世界

- 设置或会话里选择 workspace（只能选已授权 root）。
- `filetools/edit.rs`：`fs_edit`，Ask。
- 新模块 `src-tauri/src/shell/`：`shell_exec`，默认关，规则见 D5。
- 验收：未授权路径 `fs_edit` → `fs_outside_roots`，文件不变；`old_string` 出现 0 次或 2 次不落盘；`shell_exec` 在关、无 workspace、`argv[0]` 为 `bash`、参数含 `..` 时不启动进程；允许后进程 cwd 是 workspace，超时必返回；审批拒绝不启动进程。

### M3 skill 按需加载

- 目录段 + `skill_load`。`/` pin 改为引擎预调用。
- 删除正文注入。
- `plan-skill-slash` 的单测改到新语义：pin 的包出现在 `model_log` 的 `tool_result`，不出现在 system。
- 验收：启用超过 2 个包时 system 只有摘要；第 3 次 `skill_load` 得到 `skill_budget`；引擎包不会被 `skill_load` 取出；本地模式不挂该工具，UI 仍提示技能仅云端可用。

### M4 MCP 协议面

- 资源两工具、instructions 段、列表刷新保留旧缓存、取消 1 秒返回。
- 逻辑放 `mcp` 的新文件，`mcp.rs` 只加转发。
- 验收：无资源的服务器不出现资源工具；刷新失败后目录仍是上一份；header 不在任何命令返回值里；取消标志置位后 `execute` 在 1 秒内返回 `mcp_cancelled`。

### M5 权限预设

- `sessions.tool_preset`，schema 升到 25。
- 目录过滤 + 执行复查。
- 验收：`read_only` 的目录与执行都没有 Ask 工具；`standard` 与今天一致；预设值非法时 Rust 拒绝写入并保持原值；`shell_exec` 在 `standard` 下仍每次询问。

---

## 6. 落点

| 期 | 新文件 | 只允许接线的旧文件 |
|---|---|---|
| M0 | `src-tauri/src/mount/` | `mcp_admin/runtime.rs`、`agent_tools.rs` |
| M1 | `memory/db/model_log.rs`、`context/derive.rs` | `schema.rs`、`cloud_loop.rs` |
| M2 | `filetools/edit.rs`、`shell/` | `filetools/provider.rs`、设置页已有工具区 |
| M3 | `skill/load.rs` | `cloud_util.rs`、`skill/mod.rs` |
| M4 | `mcp/resources.rs`（或同级新文件） | `mcp.rs` |
| M5 | 过滤函数放 `mount/` | 会话设置 UI |

前端：workspace 与预设做在现有工具设置 / 会话区，经 `src/lib/` 的 invoke 封装。叶子组件不直接调 Tauri。新组件带最小测试。

每期质量门：相关 `cargo test`；动到前端则 `cd frontend && npx tsc --noEmit` 与相关 `npm run test`。真机项（Ask 卡、取消、shell 超时）写在该期 PR 里，未跑就标明。

---

## 7. 风险

| 编号 | 风险 | 应对 |
|---|---|---|
| R1 | `model_log` 与画面上的对话分叉 | M1 完成标准是单读路径；回填只跑一次 |
| R2 | `shell_exec` 变成任意命令执行 | 默认关、argv 而非 shell、目录锁死、每次 Ask、不进会话白名单 |
| R3 | 换掉 skill 注入后，依赖「正文在 system」的包变弱 | M3 与 slash 单测同 PR；正文仍在当轮工具结果里，模型看得到 |
| R4 | `cloud_loop.rs` 已 633 行 | M1 把历史读取抽到 `context/derive.rs`，循环文件只留调用 |
| R5 | rmcp 没有列表变更通知或取消令牌 | 刷新走连接/手动；取消保证的是模型侧 1 秒返回，文档写明后台仍受 60 秒上限 |

---

## 8. 明确后做（有触发条件才开新版本）

| 项 | 触发 |
|---|---|
| Seatbelt 进程约束 | M2 的 argv 策略被真实绕过（例如允许的 `/bin` 程序能写出 roots 外），或默认模型升级到能稳定做多步命令 |
| 浏览器 OAuth | 第一个必须用授权码才能连上的 HTTP MCP，且用户明确要启用 |
| 动态插件 | 出现第二个进程外、又不是 MCP 的能力来源。在那之前静态 `inventory` 足够 |

---

## 9. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-12-01 | 初稿：六条缝的裁决、分期与非目标。对照 DeepSeek Harness 的基础执行面，不迁移其插件运行时 |
