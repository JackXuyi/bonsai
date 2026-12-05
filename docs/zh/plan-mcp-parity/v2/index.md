# plan-mcp-parity v2 — Elicitation 完整表单 · Roots 确认 · 列表虚拟化

| 文档信息 | 内容 |
|---|---|
| 版本 | **v2** |
| 日期 | 2026-12-05 |
| 状态 | **M1–M3 代码已落地**（L3 真机待抽检） |
| 前序 | [`v1`](../v1/index.md)（M1–M5 已实施 + L3 真机通过；elicitation 降级 Decline；虚拟化未做；roots 默认拒） |
| 对照 | [MCP Elicitation](https://modelcontextprotocol.io/specification/2025-11-25/client/elicitation)；Cursor MCP 交互面 |
| 一句话 | **在 v1 能力面上，把协议交互从「拒/降级」升级为可完成的用户流，并把长列表性能做成可机检门槛。** |

---

## 0. 结论（建议拍板）

1. **目标**：补齐 v1 裁剪项——**form elicitation 完整表单**、**URL elicitation 轻量同意跳转**、**server-initiated roots 确认**、**目录/本机/工具面板超阈值虚拟化**；不重开商店/企业分发/MCP Apps。
2. **非目标（沿用并收紧）**  
   - MCP Apps（工具回 UI）→ 另案。  
   - 开放商店 / 团队 Marketplace / Extension API / `mcp.json` 取代 DB / 本地 `tools[]`。  
   - form 模式收集密码/API key/支付凭证（协议硬约束：敏感信息走 **URL mode**）。  
   - 把 elicitation 并入 Ask 审批条（易混淆；见 D1）。
3. **分期**：M1 Elicitation 表单 → M2 Roots 确认 + URL elicitation → M3 列表虚拟化与收口。每期可独立合入。
4. **信任边界**：表单内容经 Rust 校验再回 `ElicitResult`；URL 仅系统浏览器打开，**不经 WebView 存 cookie**；roots 路径 MUST 在 Rust enforce（与安装字段 `roots` 合流权威）。

---

## 1. 现状 vs 缺口（相对 v1）

| 能力面 | v1 终点 | v2 目标 |
|---|---|---|
| Form elicitation | 声明 capability + 一律 `Decline` + toast | 模态表单：Accept（带 content）/ Decline / Cancel |
| URL elicitation | 当 form 降级文案展示 | 独立同意卡：展示 host → 系统浏览器打开 → Cancel/Decline |
| Roots | `list_roots` 恒空 + 日志 | 弹确认：允许勾选/追加路径写回配置；拒则仍空 |
| 列表虚拟化 | 显式推迟（N 小） | 本机 MCP / 目录 / 工具面板行超阈值启用虚拟列表 |
| MCP Apps | 非目标 | **仍非目标** |

---

## 2. 设计原则

1. **与 Ask 分离（D1）**：`tool:approval_required` =「是否执行工具」；`mcp:elicitation` =「server 要额外结构化输入」。UI 文案、组件、事件名全部区分；禁止复用 `InlineApprovalBar` 壳硬塞字段。
2. **协议权威在 Rust**：`BonsaiMcpHandler::create_elicitation` / `list_roots` 仍是唯一应答点；前端只填表/确认，经 command 回填 oneshot。
3. **schema 子集**：仅 flat object + 原始类型（string/number/integer/boolean/enum）；超出能力字段 → 该字段只读提示或整单 Decline（D2）。
4. **超时与取消**：请求挂起有 deadline（建议 120s）；窗口关闭 / 用户 Cancel → `ElicitationAction::Cancel`；Decline → 操作可继续但无数据。
5. **单文件 ≤700**：新面 `McpElicitationDialog` / `McpRootsConfirmDialog`；handler 内 pending 表可拆 `mcp_elicit.rs`；虚拟列表抽 `VirtualRows`（或复用仓库既有列表原语，禁止再造第三套）。
6. **虚拟化门槛**：默认 **≥40 可见行** 或滚动容器高度触发；低于阈值保持现有 DOM（避免小列表复杂度税）。

---

## 3. 分期方案

### M1 — Form Elicitation 完整表单（优先）

**用户价值**：远程 MCP 要邮箱/选项/开关时不再「暂不支持」，可填完继续工具流。

#### 3.1.1 协议与运行时

| 项 | 规格 |
|---|---|
| 入口 | `create_elicitation(FormElicitationParams)` 不再立即 Decline |
| Pending | 内存表 `elicitation_id → oneshot::Sender<ElicitResult>`；绑定 `server_id` / `server_name` / deadline |
| 事件 | `mcp:elicitation`：`{ id, serverId, serverName, mode:"form", message, schema }`（schema 已消毒：无嵌套 object/array 复杂项） |
| 回执命令 | `mcp_elicitation_reply { id, action: accept\|decline\|cancel, content? }`；Accept 时 Rust 按 `requested_schema` 再校验 |
| 敏感探测 | schema 字段名/title 命中 password/secret/token/api_key 等 → **拒绝 Accept 路径**，UI 提示改用 URL 模式或 Decline（客户端自保，不依赖 server 守约） |
| Capability | 继续声明 `elicitation.form`；M1 **可不**声明 `url`（避免 server 发 URL 而 UI 未就绪） |

#### 3.1.2 UI

| 项 | 规格 |
|---|---|
| 组件 | `McpElicitationDialog`（模态；标明「来自 MCP · {serverName}」） |
| 字段 | 按 schema 渲染 Input / 数字 / Switch / Segmented(enum)；必填校验 |
| 动作 | 提交(=Accept) / 拒绝提供(=Decline) / 取消(=Cancel)；文案不用「允许执行」等 Ask 用语 |
| 空态/超时 | deadline 到 → 自动 Cancel + toast；日志一行可复盘 |
| 订阅 | `useAppEvents`：有 pending 则打开对话框；与现有 `mcp:protocol_notice` 降级 toast **互斥**（有完整流后不再 toast「暂不支持」） |

**验收（M1）**

- [x] 假 server 发 form elicitation：UI 出表单；Accept 后 `ElicitResult.content` 符合 schema  
  - `mcp_elicit` broker + `mcp:elicitation` + `McpElicitationDialog` + `mcp_elicitation_reply`  
- [x] Decline / Cancel / 超时路径单测覆盖；无泄露到 Ask 条  
- [x] 敏感字段名拒填 Accept（单测）  
- [ ] 真机：至少 1 个会 elicitation 的 MCP 走通填表继续（L3）

---

### M2 — Roots 确认 + URL Elicitation

**用户价值**：server 要路径范围时可显式授权；敏感交互可外跳浏览器。

#### 3.2.1 Roots 确认

| 项 | 规格 |
|---|---|
| 行为 | `list_roots` 收到请求 → 若配置已有 `roots` 且用户曾确认可直接返回；否则 emit `mcp:roots_request` 并挂起 |
| UI | `McpRootsConfirmDialog`：展示 server 名 + 建议路径列表；可勾选已有、或「添加目录」（系统选择器）；默认全不选=拒 |
| 写回 | 确认后写本机 server 配置 `roots`（权威仍 DB）；随后应答 `ListRootsResult` |
| 拒 | 用户取消 / 超时 → 空列表 + 日志（与 v1 行为一致） |
| 非做 | 完整文件系统浏览器；只系统目录选择器 |

#### 3.2.2 URL Elicitation

| 项 | 规格 |
|---|---|
| Capability | 声明 `elicitation.url` |
| UI | 同意卡：message + **清晰 host/domain**；「在浏览器打开」须二次确认 |
| 打开 | 复用 OAuth 路径的系统浏览器打开（`mcp_oauth/browser` 或等价）；不嵌 WebView |
| 回执 | 打开后客户端仍须发 Accept/Decline/Cancel（按协议：URL 模式不回传表单 content）；建议：用户点打开→Accept（无 content）；点拒绝→Decline；关卡→Cancel |
| 安全 | 仅 `http`/`https`；禁 `file:` / 自定义 scheme；host 展示用解析后的 authority |

**验收（M2）**

- [x] roots：确认后 `list_roots` 返回所选 file URI；拒则空；配置可持久  
  - `mcp_roots` + `mcp:roots_request` + `McpRootsConfirmDialog`；settings 键 `mcp.server_roots.<id>`  
- [x] URL：同意卡展示 host；打开走系统浏览器；非法 scheme 拒绝  
  - 声明 `elicitation.url`；`mcp_open_external_url`  
- [ ] 真机：各抽检 1 条（L3）

---

### M3 — 列表虚拟化与收口

**用户价值**：目录项 / 本机 MCP / 对话工具面板在几十～上百行时滚动不掉帧。

| 面 | 规格 |
|---|---|
| 本机 MCP 列表 | `McpSection` 行容器：`N ≥ 40` 启用虚拟窗口（固定行高或测量缓存） |
| 目录 `MarketSection` | 同阈值；搜索过滤后按可见集虚拟化 |
| 对话 `McpToolsPanel` | 按 server 分组展开后的 **工具行** 超阈值虚拟化；折叠 server 头保持实体 DOM |
| 实现约束 | 优先仓库已有虚拟列表 / 轻量自研 windowing；**MUST NOT** 为 MCP 单独引入重型表格库（AGENTS §6） |
| 测试 | 前端：阈值上下渲染行数断言（mock 60 行只挂载窗口+缓冲） |
| 回退 | `prefers-reduced-motion` 不改变虚拟化；仅影响动画 |

**验收（M3）**

- [x] 60 行 mock：DOM 节点数远小于 60（窗口+overscan）  
  - `computeVirtualWindow` / `VirtualList`；阈值 `MCP_VIRTUALIZE_THRESHOLD=40`  
- [x] 搜索 / 折叠与虚拟化共存无空白洞（本机展开时抬高阈值避免错位）  
- [x] 低于阈值行为与 v1 一致（无回归）

---

## 4. 模块与落点

| 域 | 落点 | 备注 |
|---|---|---|
| Pending / reply | `mcp_elicit.rs` + `mcp_handler` 改挂起 | oneshot + deadline；command 注册 `lib.rs` |
| Roots 挂起 | `mcp_handler` + 小模块或并入 `mcp_elicit` | 与 form 共用 pending 基础设施可，类型分开 |
| 事件 / 命令 | `commands.ts` + `types/agent.ts` | `mcp:elicitation` / `mcp:roots_request` / `mcp_elicitation_reply` / `mcp_roots_reply` |
| 表单 UI | `McpElicitationDialog.tsx` | 字段渲染与 schema 子集对齐 |
| Roots UI | `McpRootsConfirmDialog.tsx` | 系统目录选择器 |
| 虚拟列表 | `frontend/src/components/ui/` 或 `lib/virtualRows.ts` + 三处消费 | 阈值常量一处定义 |
| 日志 | 既有 `mcp_admin/logs` | Accept/Decline/Cancel / roots 决策一行；content 脱敏 |

---

## 5. 决策点

| ID | 问题 | 建议默认 |
|---|---|---|
| D1 | Elicitation 是否复用 Ask 条 | **否**；独立对话框与事件 |
| D2 | schema 含不支持类型时 | **整单可填字段渲染 + 不支持字段标注**；若无任何可填字段则自动 Decline 并 notice |
| D3 | M1 是否声明 url capability | **否**；M2 再声明，避免半截体验 |
| D4 | roots 确认是否记住「总是允许该 server」 | **v2 不做长期信任开关**；仅写回本次所选 roots 列表 |
| D5 | 虚拟化阈值 | **40 行**；可在实现时用常量 `MCP_VIRTUALIZE_THRESHOLD` |
| D6 | URL Accept 语义 | 用户确认打开浏览器即 Accept（无 content）；不自动轮询外站完成态 |

---

## 6. 风险与约束

| 风险 | 缓解 |
|---|---|
| 与 Ask 抢焦点 | 同时 pending 时 elicitation 优先于工具审批展示（或排队）；文案强制区分 |
| 表单被用来骗密钥 | 敏感字段名启发式拦截 + 规范要求 URL mode；UI 警示「勿在此填密码/令牌」 |
| Handler 异步挂起阻塞 rmcp | oneshot + timeout；禁止在持锁路径 `block_on` UI |
| 虚拟化与折叠/搜索不同步 | 单一派生可见列表再喂 window；测折叠态 |
| 行数超 700 | 同期拆分，禁止堆进 `McpSection` / `mcp_handler` |

---

## 7. 测试与质量门

| 范围 | 要求 |
|---|---|
| Rust | pending 状态机；schema 校验 Accept；敏感名拒；超时 Cancel；roots 写回 |
| 前端 | 表单必填/enum；Decline；虚拟列表窗口断言 |
| 机检 | `pnpm check`；`cd frontend && npx tsc --noEmit`；相关 vitest / lint |
| 真机 | M1/M2 对照 §3；发版前挂 [`runbook-l3-acceptance/v1`](../../runbook-l3-acceptance/v1/index.md) |

---

## 8. 建议排期

```text
M1 Form elicitation 完整表单   ← 协议交互主缺口；优先
M2 Roots 确认 + URL elicitation ← 安全面与路径授权
M3 列表虚拟化 + 收口           ← 性能门槛；可与 M2 部分并行
```

预估（粗）：M1 中；M2 中；M3 小–中。

---

## 9. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v2 | 2026-12-05 | 初稿：承接 v1 裁剪项；M1 表单 / M2 roots+URL / M3 虚拟化；决策点 D1–D6 |
| v2 | 2026-12-05 | **M1–M3 落地**：form/url elicitation、roots 确认、VirtualList；L3 待抽检 |
