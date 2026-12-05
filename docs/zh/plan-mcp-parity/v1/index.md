# plan-mcp-parity v1 — 对齐 Cursor MCP 体验：补齐缺失能力再优化

| 文档信息 | 内容 |
|---|---|
| 版本 | **v1** |
| 日期 | 2026-12-05 |
| 状态 | **M1–M5 已实施；L3 真机验收通过**（v1 能力面闭环） |
| 对照 | [Cursor MCP 文档](https://cursor.com/docs/mcp)（Customize / Available Tools / OAuth / 协议能力） |
| 上游 | [`plan-agent-mcp-skill`](../../plan-agent-mcp-skill.md)；[`plan-capability-market/v2`](../../plan-capability-market/v2/index.md)；[`specs/agent/spec-s1…s6`](../../specs/agent/)；[`plan-chat-agent-inline/v2`](../../plan-chat-agent-inline/v2/index.md) |
| 一句话 | **先把 Cursor 侧用户可见的 MCP 能力按本机优先约束分期补齐；再做密度与交互优化，不做开放商店与企业分发。** |

---

## 0. 结论（建议拍板）

1. **目标**：在不违背 AGENTS（local-first、云端-only `tools[]`、能力一份权威、装≠启）的前提下，补齐与 Cursor **对话内工具可见性、连接状态、调试面、协议能力面、远程鉴权** 的体验差距。
2. **非目标（明确不做）**  
   - 开放社区商店 / cursor.directory 镜像 / 「角色商店」（宪法：skill/MCP 无社区商店）。  
   - 团队 Marketplace、企业 Allowlist、Cloud Agents 双登录态。  
   - Extension API（`registerServer`）与 VS Code 插件生态。  
   - 以 `mcp.json` **取代** DB 权威源（可增加 **导入/导出兼容**，权威仍在本机库）。  
   - 本地管线挂 `tools[]`（AGENTS 硬约束不变）。
3. **分期**：M1 展示与健康 → M2 对话工具面 → M3 协议面（Resources/Prompts）→ M4 远程鉴权（OAuth）→ M5 优化打磨。每期可独立合入；M4 可因隐私/攻击面单独豁免评审。
4. **优化后置**：M1–M4 能力面齐后再做 IA/密度优化（列表 live status、工具面板折叠、trace 与审批参数共用组件等），避免未齐能力时反复改壳。

---

## 1. 现状 vs Cursor（差距矩阵）

| 能力面 | Cursor | bonsai 现状 | 本方案归属 |
|---|---|---|---|
| 策展/市场安装 | Marketplace + OAuth 一键装 | 种子目录 + 装≠启 + Ask | **已有**（不扩开放店） |
| 启停不删 | Customize toggle | `mcp_server_toggle` | **已有** |
| 本机 CRUD / 扫描 | `mcp.json` + UI | 表单 + 扫描他端 | **已有** |
| stdio / Streamable HTTP | 有 | 有 | **已有** |
| SSE 传输 | 一等配置 | 文档写过回退，产品无独立项 | **M4 可选**（优先 HTTP+OAuth） |
| 对话 Available Tools | 聊天侧按 server 列工具 | 仅设置行展开 / 权限只读 | **M2** |
| 调用参数/结果内嵌展开 | 聊天内 | Ask 条 + message trace | **M2**（对齐并上提） |
| MCP 返回图片入上下文 | 有 | 无 | **M2** |
| 连接 live 状态 | 可见失败/超时 | 测试命令即时，无持续徽标 | **M1** |
| MCP Logs | Output → MCP Logs | 无专用面 | **M1** |
| Resources 浏览/引用 | 有 | 后端 `list_resources` + mount，无 UI | **M3** |
| Prompts 入口 | 有 | 无 | **M3** |
| Roots 确认 UI | 有 | 安装字段 `roots`，无 server-initiated 交互 | **M3 轻量** |
| Elicitation | 有 | 无 | **M3 后半 / 可裁** |
| MCP Apps（工具回 UI） | 有 | 无 | **非目标 v1**（工作量大，另案） |
| OAuth 远程登录 | 动态注册 + 静态 client | 仅 Header/env | **M4** |
| 项目/全局双配置 + 插值 | `mcp.json` + `${env:}` 等 | DB 权威 | **M1 导入导出**；插值 **M4 轻量** |
| 团队/企业策略 | 有 | 无 | **非目标** |

---

## 2. 设计原则

1. **信任边界**：OAuth token、refresh、client secret **MUST** 只存 Rust/本机加密存储；前端只见「已登录 / 过期 / 未登录」状态，不下发明文。  
2. **云端-only 工具**：Available Tools / Resources / Prompts 仅在 **云端对话** 挂载面展示；本地模式诚实提示「需开启云端」。  
3. **一份权威**：工具列表、连接状态、资源目录均以 Rust `mcp_admin` / `mcp` 为权威；前端不平行实现协议。  
4. **装≠启 / RK-04**：新装、导入、OAuth 装成后默认停用；启用才进对话 Available Tools。  
5. **变更最小化**：优先复用 `ToolArgsView`、message trace、`InlineApprovalBar`、`Badge variant=status`、设置分区模式；不新建第三套审计 UI。  
6. **单文件 ≤700 行**：新面按域拆（如 `McpToolsPanel`、`McpLogsPanel`、`mcp_oauth/`），禁止继续堆 `McpSection` / `mcp.rs`。

---

## 3. 分期方案

### M1 — 管理面：健康状态 + MCP Logs + 配置可携带（优先）

**用户价值**：列表一眼知道连没连上；排障有日志；可从 Cursor `mcp.json` 迁入而不丢配置。

#### 3.1.1 Live 连接状态

| 项 | 规格 |
|---|---|
| 状态枚举 | `disconnected` \| `connecting` \| `ready` \| `degraded` \| `error`（错误码沿用 `mcp_timeout` / `mcp_unreachable` / `mcp_missing_env`） |
| 权威 | Rust：启用时 connect 成功 → `ready`；list/call 失败可降为 `degraded`/`error`；停用 → `disconnected` |
| UI | `McpSection` / 目录已装行：`Badge variant="status"` + 短文案（未连接 / 连接中 / 就绪 / 异常） |
| 推送 | 事件 `mcp:server_status`（id, status, detail?）；设置页订阅；不阻塞 UI |
| 非做 | 不做全局心跳风暴；仅启用 server 在 connect/test/call 路径更新 |

#### 3.1.2 MCP Logs

| 项 | 规格 |
|---|---|
| 内容 | 连接、list_tools、call_tool 起止、超时、子进程 exit、HTTP 状态（**脱敏**：无 Authorization、无 env 值） |
| 存储 | 内存环形缓冲（如 500 条）+ 可选落本地日志文件（默认关，设置开关） |
| UI | 设置 · MCP 页或运维分区入口「MCP 日志」抽屉/面板；按 server 过滤；复制/清空 |
| 命令 | `mcp_logs_list` / `mcp_logs_clear`（只读列表，无密钥） |

#### 3.1.3 `mcp.json` 导入 / 导出（兼容 Cursor，不取代 DB）

| 项 | 规格 |
|---|---|
| 导入 | 解析 Cursor/Claude 风格 `mcpServers` map → 预览差异 → 写入本机（默认 **disabled**）；与既有 `mcp_discover` 合流或复用校验 |
| 导出 | 当前本机 servers → 标准 JSON（密钥占位或提示「含密钥需确认」） |
| 插值 | M1 **只原样保留字符串**；`${env:}` 解析放到 M4 |
| UI | 本机 MCP 工具栏「导入配置」「导出」 |

**验收（M1）**

- [x] 启用失败的 server 行显示「异常」而非静默像已就绪（`status` + `mcp:server_status`）  
- [x] call 失败更新状态；停用变「未连接」（挂载路径 + toggle）  
- [x] MCP 日志可见最近连接/调用行，且无明文 token（`mcp_logs_*` + 脱敏单测）  
- [x] 从一份 Cursor `mcp.json` 导入后列表出现对应项且默认停用（`mcp_config_*` + 单测）  
- [x] 真机：断网启用 / 粘贴导入 / 日志面板抽检（L3）  

---

### M2 — 对话面：Available Tools + 内嵌调用展开 + 图片结果

**用户价值**：对齐 Cursor「聊天里能看见/点到 MCP 工具」；调用过程可读。

#### 3.2.1 Available Tools 面板

| 项 | 规格 |
|---|---|
| 入口 | 云端对话 Composer 附近（建议与 `/` skill 同级工具区）：「工具」按钮 → 面板 |
| 内容 | 按 **已启用** MCP server 分组：工具名 + 一句话 summary + access 徽标（read/ask） |
| 交互 | 点击工具名 → 插入提示「请使用 \<server\>/\<tool\> …」或打开只读详情（schema 摘要）；**不**在前端直接 invoke 写工具 |
| 空态 | 未开云端 → 说明；无启用 MCP → 链到设置 MCP  
| 数据 | `mcp_enabled_catalog`（或复用 mount 前 inventory 只读命令）；与对话挂载同一权威过滤 |

#### 3.2.2 聊天内工具回合展示增强

| 项 | 规格 |
|---|---|
| 复用 | 现有 message trace / 气泡 tool meta；统一 `ToolArgsView` |
| 对齐 Cursor | 回合默认折叠一行（工具名 + outcome）；展开见参数键值 + 结果摘要；remote 标保留 |
| Ask | 保持 InlineApprovalBar；展开参数与面板同一组件 |

#### 3.2.3 MCP 图片结果

| 项 | 规格 |
|---|---|
| 协议 | `call_tool` 结果 `content[]` 含 `type=image`（base64 + mime） |
| 处理 | Rust 落临时/会话附件引用（不进明文审计全文）；前端气泡可预览缩略图 |
| 模型 | 云端多模态模型才把图片附进下一轮；否则仅 UI 展示 + 文字说明「已返回图片」 |
| 隐私 | 远程 MCP 图片同样标 remote；大图有体积上限（建议单张 ≤2MB，超出存文件只留引用） |

**验收（M2）**

- [x] 云端 + 已启用 MCP：Composer「工具」面板可见 tools；本地模式诚实提示（`mcp_enabled_catalog` + `McpToolsPanel`）  
- [x] 气泡「展开工具详情」拉 `turn_trace` 的 tool_call 步（参数 + 摘要）  
- [x] 图片 content 落盘 `mcp_images/`，trace 尾标 `[[mcp_images:…]]`，气泡预览走 `mcp_tool_image_data_url`（审计无整段 base64）  
- [x] 真机：云端启用 filesystem 点工具插入 + 含图 MCP 返回预览（L3）  

---

### M3 — 协议面：Resources / Prompts / Roots（轻量）

**用户价值**：不止 Tools；能浏览资源、选用 prompt 模板。

#### 3.3.1 Resources

| 项 | 规格 |
|---|---|
| 后端 | 已有 `list_resources` / mount `McpResourceSource`；补 `mcp_resources_list(server_id)` 管理命令 |
| UI | 设置行展开「资源」子表；对话 Available Tools 旁「资源」页签（只读名 + uri + 可选读入对话） |
| 读入 | 用户显式「引用到对话」→ 经云端管线注入（标 untrusted）；禁止静默全量灌入 |

#### 3.3.2 Prompts

| 项 | 规格 |
|---|---|
| 后端 | `prompts/list` + `prompts/get`（rmcp）；缓存策略对齐 tool_cache（短 TTL） |
| UI | Available Tools 面板「提示模板」：选 prompt → 填参数 → 插入 Composer 或作为本轮 system 附加段（**不改 L1**） |
| 权限 | 仅云端；写副作用仍走 Ask |

#### 3.3.3 Roots（轻量）

| 项 | 规格 |
|---|---|
| 范围 | server-initiated roots 请求 → 系统对话框确认路径范围（默认拒） |
| 配置 | 继续支持安装/编辑时的 `roots` 字段；与确认结果写回本机配置 |
| 非做 | 完整文件系统浏览器可后置 |

#### 3.3.4 Elicitation（可裁）

- **建议**：M3 只留接口与错误降级（收到 elicitation → 用户可见「该 MCP 需要额外信息，暂不支持」+ 日志）；完整表单流进 **M3.1 或 v2**。  
- 理由：与 Ask 审批易混淆，需单独交互设计。

**验收（M3）**

- [x] 含 resources 的 server：设置与对话可列出；引用后模型回合可见摘要  
  - 管理命令 `mcp_server_resources` / `mcp_resource_quote` / `mcp_protocol_catalog`  
  - 设置展开 `McpResourceSubtable`；Composer 面板「资源」页签（提示插入 + 显式引用）  
- [x] 含 prompts 的 server：可选模板填参插入 Composer  
  - `mcp_server_prompts` / `mcp_prompt_get` + 短 TTL 缓存；面板「提示」页签  
- [x] roots 请求默认拒绝且可日志复盘  
  - `BonsaiMcpHandler`：空 roots + 日志/`mcp:protocol_notice`；elicitation 降级 Decline + toast

---

### M4 — 远程鉴权：OAuth（+ 可选 SSE / 插值）

**用户价值**：接 Figma/Linear 类远程 MCP，不必手贴长期 token。

| 项 | 规格 |
|---|---|
| 流程 | 授权码 + PKCE；读 protected resource metadata；token + refresh 存本机 |
| 静态 client | 配置可选 `auth.CLIENT_ID` / `CLIENT_SECRET` / `scopes`（对齐 Cursor；secret 不下发前端） |
| UI | HTTP server 行：「登录」「退出」「令牌过期」状态；登录走系统浏览器 + localhost callback（Tauri） |
| 回调 | 固定 loopback（如 `http://127.0.0.1:<port>/mcp/oauth/callback`）；PR **MUST** 说明攻击面（AGENTS §1/§9） |
| SSE | 仅当目标 server 只提供 SSE 时加 transport 枚举；UI 与 HTTP 共用 OAuth/隐私条 |
| 插值 | stdio/http 配置支持 `${env:NAME}`、`${userHome}`；`envFile` 仅 stdio |
| 隐私 | 远程必显既有 D12 提示；OAuth 作用域展示给用户确认 |

**验收（M4）**

- [x] 假 OAuth AS 单测：PKCE 状态机 + token 刷新（`mcp_oauth/tests.rs`）  
- [x] 真机：至少 1 个公开远程 MCP 完成登录→启用→list_tools（L3）  
- [x] 退出后 header 无残留；前端状态为未登录  
  - token 存 `$APPDATA/mcp_oauth/`，不写 `headers_json`；`mcp_oauth_logout` 删文件  

**攻击面说明（合入须知）**

- Loopback 仅 `127.0.0.1:17890–17899` + `/mcp/oauth/callback`，短时单次 accept；校验 `state`；强制 PKCE S256。  
- `CLIENT_SECRET` / access / refresh **不下发 WebView**；导出与可携带包不打包 oauth 文件。  
- 系统浏览器打开授权 URL；不经 WebView 存 cookie。  
- 配置插值在 **Rust 连接路径**展开；`envFile` 仅 stdio，不覆盖已有 env 键。

---

### M5 — 优化（能力齐后）

在 M1–M4 稳定后做体验打磨，**不引入新协议**：

1. **信息架构**：MCP 设置页「目录 / 本机 / 日志」锚点与折叠记忆。  
2. **密度**：行内 status + 工具数 + 上次成功时间一排；长列表虚拟化若需要。  
3. **对话工具面板**：搜索、按 server 折叠、只显示本轮已挂载子集。  
4. **组件收敛**：状态徽标、ToolArgsView、日志行样式与 antd 原语一致。  
5. **性能**：启用 server 多时避免串行 connect 阻塞；后台并行 + 状态事件。  
6. **文案**：统一「未安装 / 未启用 / 就绪 / 异常」与目录 `Badge status`。

**验收（M5）**

- [x] 设置页 MCP：目录/本机/日志锚点；折叠状态 localStorage 记忆  
- [x] 本机行：status + 工具数 + 缓存时间一排；停用显示「未启用」  
- [x] 对话工具面板：搜索、按 server 折叠、已挂载过滤  
- [x] ToolArgsView / 日志行对齐 Badge + Tailwind 密度  
- [x] 启动重连并行 `connect_live`（写缓存仍串行持锁）  
- [ ] 超长列表虚拟化（暂未需要；server 数通常远小于阈值阈值）

---

## 4. 模块与落点（实施地图）

| 域 | 建议落点 | 备注 |
|---|---|---|
| 连接状态 | `mcp_admin/servers.rs` + 事件；`McpSection` / `MarketSection` 订阅 | 不把权威放前端 |
| 日志 | 新 `mcp_admin/logs.rs` 或 `mcp/logs.rs`；UI `McpLogsPanel.tsx` | ≤700 行拆分 |
| 导入导出 | 扩 `mcp_discover` 或 `mcp_admin/config_io.rs` | 与扫描预览共用 |
| Available Tools | `frontend/.../McpToolsPanel.tsx` + `lib/commands` | Composer 旁入口 |
| 图片结果 | `mcp.rs` 解析 content；对话附件管线 | 审计截断 |
| Resources/Prompts | `mcp_ops` + `mcp_admin/protocol`；`McpToolsPanel` 页签 / `McpResourceSubtable` | mount（`mcp_proto`）仍唯一对话注入权威；管理面只读/引用 |
| OAuth | `mcp_oauth/`（PKCE + loopback + `$APPDATA/mcp_oauth`） | 攻击面见 §3 M4；`McpOAuthControls` |
| 插值 / envFile | `mcp_expand` + `connect_and_cache` | `${env:}` / `${userHome}` / `~/` |

---

## 5. 决策点（需产品确认）

| ID | 问题 | 建议默认 |
|---|---|---|
| D1 | Available Tools 是否允许「一键调用」还是仅展示/插入提示 | **仅展示 + 插入提示**（执行仍走模型 + Ask） |
| D2 | MCP Logs 默认是否落盘 | **默认仅内存**；高级开关落盘 |
| D3 | Elicitation 是否进 v1 | **不进**；降级提示 + 日志 |
| D4 | MCP Apps | **v1 不做** |
| D5 | OAuth 是否允许自定义 redirect 端口 | **固定 loopback 端口范围**，减少配置面 |
| D6 | 导入 `mcp.json` 是否自动启用 | **否**（RK-04） |
| D7 | 本地对话是否显示 Available Tools 灰态 | **显示灰态 + 开云端引导**（避免以为没有 MCP） |

---

## 6. 风险与约束

| 风险 | 缓解 |
|---|---|
| OAuth / loopback 扩大攻击面 | 最小 scope；state/PKCE；PR 必写攻击面；token 不出 Rust |
| 工具面板泄露未启用 server | 只列 enabled；与 mount 过滤一致 |
| 日志误带密钥 | 结构化字段白名单；headers/env 强制 redact 单测 |
| `mcp.rs` / `McpSection` 超 700 行 | 同期拆分，禁止净增超限文件 |
| 与「无商店」叙事冲突 | 文档与 UI 文案用「目录 / 导入」，不用「商店 / 市场社区」 |

---

## 7. 测试与质量门

| 范围 | 要求 |
|---|---|
| Rust | 状态机、日志 redact、导入解析、OAuth PKCE（mock AS）、resources/prompts 列表 mock |
| 前端 | Tools 面板空态/云端/有工具；status 徽标；日志过滤；导入预览 |
| 机检 | `pnpm check`；`cd frontend && npx tsc --noEmit`；相关 vitest / lint |
| 真机 | 每里程碑对照 §3 验收清单；发版前挂 [`runbook-l3-acceptance/v1`](../../runbook-l3-acceptance/v1/index.md) |

---

## 8. 建议排期（相对顺序）

```text
M1 健康 + Logs + 导入导出     ← 立刻可做，风险低，排障收益大
M2 Available Tools + 展开 + 图  ← 对齐 Cursor 观感的核心
M3 Resources / Prompts / Roots ← 协议完整度
M4 OAuth（± SSE / 插值）       ← 攻击面评审后开
M5 优化打磨                     ← 能力冻结后再动 IA/密度
```

预估（粗）：M1 小；M2 中；M3 中；M4 大；M5 小–中。

---

## 9. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1 | 2026-12-05 | 初稿：对照 Cursor 列差距；M1–M5 分期；非目标与决策点 |
| v1 | 2026-12-05 | **M1 落地**：status/logs/config_io + 本机 MCP 工具栏（日志/导入/导出） |
| v1 | 2026-12-05 | **M2 落地**：Available Tools 面板、气泡工具展开、MCP 图片落盘预览 |
| v1 | 2026-12-05 | **M3 落地**：Resources/Prompts 管理命令与面板页签；Roots 默认拒 + Elicitation 降级通知 |
| v1 | 2026-12-05 | **M4 落地**：OAuth PKCE + loopback、token 本机文件、插值/envFile、HTTP 行登录 UI；SSE 枚举兼容（同 Streamable HTTP） |
| v1 | 2026-12-05 | **M5 落地**：设置锚点/折叠、行密度、工具面板搜索折叠、并行重连、文案与组件收敛 |
| v1 | 2026-12-05 | **L3 真机通过**：断网启用/导入/日志、云端工具面板与含图预览、远程 OAuth 登录→启用→list_tools；v1 闭环 |
| v1 | 2026-12-05 | 后继见 [`../v2`](../v2/index.md)（elicitation 完整表单 / roots 确认 / 虚拟化） |
