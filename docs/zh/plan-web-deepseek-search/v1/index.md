# 方案：DeepSeek Web Search（独立配置 · 保留现网）

| 文档信息 | 内容 |
|---|---|
| 版本 | v1 |
| 日期 | 2026-12-09 |
| 状态 | **已实施（CI）**；真机双路径待验（spec：[`specs/web-deepseek-search`](../../specs/web-deepseek-search/README.md)） |
| 上游 | [`plan-web.md`](../../plan-web.md)（G-06 / P3-3 已落地）；[`plan-tool-result-paging/v1`](../../plan-tool-result-paging/v1/index.md)；[`plan-data-portability/v1`](../../plan-data-portability/v1/index.md)；[`plan-retry.md`](../../plan-retry.md) |
| 外部依据 | [DeepSeek Search & Fetch](https://api-docs.deepseek.com/guides/search/)；[Search API](https://api-docs.deepseek.com/api/search/)；[Web Tools](https://api-docs.deepseek.com/guides/web_tools/)（**本期不采用**） |
| 定位约束 | 本地零 `tools[]`；能力一份权威（Builtin `web_search`）；知情开关默认关；密钥不上前端明文、不进导出包；**不复用** `llm_cloud_entries` |
| 一句话 | **保留 DDG + 总开关；在同一 `web_search` 上增加可选 DeepSeek Search 后端，API Key 与云端模型配置完全独立** |

---

## 0. 背景与动机

### 0.1 现状（代码事实）

| 项 | 值 |
|---|---|
| 模块 | `src-tauri/src/webtools/`（Builtin，非 MCP） |
| 工具 | `web_search` + `web_fetch`，`ToolAccess::Read` |
| 挂载 | `cloud && tools.web.enabled`（默认关） |
| 搜索后端 | `DuckDuckGoSearch` → `html.duckduckgo.com` + `scraper` |
| 抓取 | 本机 `ureq` + `validate_url` SSRF + 启发式正文 |
| 可插拔 | `WebSearchSource` trait（[`plan-web.md`](../../plan-web.md) §3.5 预留换后端） |
| UI | `WebCard`：仅总开关 + 外发知情文案 |
| 设置 | 仅 `tools.web.enabled` |

### 0.2 DeepSeek 两条能力（易混淆）

| 能力 | 形态 | 谁执行 | 计费要点 | 与 bonsai 契合度 |
|---|---|---|---|---|
| **Search & Fetch API** | `POST /v1/tools/search`、`/v1/tools/fetch` | **客户端（引擎）** | 成功且有结果按次计费 | **高** — 塞进 `WebSearchSource` |
| **Web Tools** | `deepseek_web_search` / `deepseek_read_url` | **DeepSeek 服务端**；模型自治 | 搜索本身多不计次，主要算 token | **低** — 旁路 Builtin / 审计 / 开关 |

官方指引：对话机器人用 Web Tools；**agent / 自有代码用 Search & Fetch**。bonsai 的 `cloud_tool_loop` 属于后者。

### 0.3 为何不走服务端 Web Tools

1. 破坏「能力一份权威」：现有 `web_search`、skill-auto、审计、重试均假设引擎执行。
2. `tools.web.enabled` 只管 Builtin 挂载；server tool 塞进 chat body 需重做门控。
3. 文档绑定 `deepseek-flash` 等，收窄多模型 / 自定义 entry 兼容面。
4. 结果形态为 `server_tool_use` / citations，不是 `SearchHit` + untrusted 首行。
5. 与现有 FC 循环（自有 `tools[]`、`tool_choice`）并存复杂度高。

### 0.4 本轮产品裁决（相对早期「整库换 DeepSeek、复用模型 Key」草稿）

| 项 | 裁决 |
|---|---|
| 当前配置 | **全部保留**（总开关、DDG、本机 `web_fetch`、WebCard 骨架） |
| DeepSeek Search | **可选后端**，可配置、可切换 |
| API Key | **独立 settings**；**禁止**读 / 绑 / 回退 `llm_cloud_entries` |

---

## 1. 目标与非目标

### 目标

1. 保留现有 Web 检索默认路径：知情总开关 + DDG HTML 搜索 + 本机 fetch。
2. 同一 Builtin `web_search` 支持选择 **DeepSeek Search API**。
3. DeepSeek Search 使用**独立 API Key** 与可选 base URL；与对话云端模型配置**零耦合**。
4. 工具名、JSON schema、`cloud && tools.web.enabled` 挂载、untrusted、审计契约不变。
5. 密钥不进导出包、不下发明文到前端、不写日志明文。
6. 文档版本化落本目录；不覆盖 [`plan-web.md`](../../plan-web.md) 历史正文（可在其顶部加一行指针）。

### 非目标（本期不做）

| 不做 | 理由 |
|---|---|
| 启用 `deepseek_web_search` server tool | 见 §0.3 |
| 本地模式挂 web | AGENTS：本地零 `tools[]` |
| 复用 / 同步 `llm_cloud_entries` | 本轮明确裁决 |
| 退役 DuckDuckGo | 保留零 key 路径与现网行为 |
| 本期将 `web_fetch` 改为 DeepSeek Fetch API | 本机 SSRF 内核仍有价值；Fetch 可二期 |
| 第三个搜索后端（Tavily / Serper 等） | 变更最小化；trait 位仍预留 |
| 默认打开 web 总开关 | 外发面知情同意不变 |
| 图片搜索 | Search API 暂不支持 |

---

## 2. 配置模型（权威）

### 2.1 Settings KV（SQLite `settings`）

| Key | 类型 | 默认 | 说明 |
|---|---|---|---|
| `tools.web.enabled` | `"0"` / `"1"` | `"0"` | **保留**，总开关 |
| `tools.web.search_provider` | string | `"duckduckgo"` | `duckduckgo` \| `deepseek` |
| `tools.web.deepseek.api_key` | string | 空 | **密钥**；仅 DeepSeek provider 需要 |
| `tools.web.deepseek.base_url` | string | `https://api.deepseek.com` | 可选；须 https；见 §2.4 拼接规则 |

### 2.2 不变量（MUST）

1. **禁止**从 `llm_cloud_entries`、active cloud、环境变量中的模型 Key 推导 web Key。
2. `search_provider=deepseek` 且 api_key 为空 → `web_search` 执行返回 `web_auth`（可操作文案）；**不得**静默成功或虚构结果。总开关仍可打开。
3. `search_provider=duckduckgo` 时**忽略** DeepSeek key（不校验、不外发）。
4. `SECRET_SETTING_KEYS` **必须**纳入 `tools.web.deepseek.api_key`（导出剔除，与 `llm_cloud_entries` 同档）。
5. `web_status` 回前端：只给 `hasDeepseekApiKey: bool`（或等价），**禁止**回传 Key 全文。
6. `deepseekBaseUrl` 写入前 **运行时校验**（https、host 非空、无 userinfo）；失败返回可区分错误，**不得**假装已保存。

### 2.3 命令与类型

```ts
type WebSearchProvider = "duckduckgo" | "deepseek";

type WebStatus = {
  enabled: boolean;
  searchProvider: WebSearchProvider;
  /** deepseek 专用；永不回传明文 */
  hasDeepseekApiKey: boolean;
  deepseekBaseUrl: string;
};

// web_set_config：按字段 patch；均可选
{
  enabled?: boolean;
  searchProvider?: WebSearchProvider;
  deepseekApiKey?: string;   // 空字符串 = 清除；省略 = 不改
  deepseekBaseUrl?: string;  // 省略 = 不改；非法 → Err
}
```

前端 Key 交互对齐云端 / MCP 惯例：已保存则输入框留空表示不改；清除走显式动作。

### 2.4 base_url 拼接

- 存储形态：**origin**，默认 `https://api.deepseek.com`（**不含**路径 `/v1`）。
- 代码固定请求：`{base_url}/v1/tools/search`。
- 与模型 entry 常见的 `https://api.deepseek.com/v1` **刻意分开**，避免和对话 base 混用；UI/文档写清「此处填主机根，不要抄模型里的 /v1」。

---

## 3. 架构

```
   WebCard（总开关 + provider + DeepSeek Key）
            │
            ▼
   settings KV（§2.1）
            │
   WebSource.mount：cloud && tools.web.enabled
            │
            ▼
   WebToolsProvider::from_settings(conn)
            │  快照 provider +（若 deepseek）api_key / base_url
            │
        ┌───┴────┐
        ▼        ▼
  DuckDuckGo   DeepSeekSearch ──Bearer──► {base}/v1/tools/search
  Search                                    │
        │                                   │
        └──────────► SearchHit ─────────────┘
                         │
              untrusted + summary/full
                         │
              cloud_tool_loop / execute_audited

   web_fetch：仍本机 ureq + validate_url（本期不变）

   llm_cloud_entries ──╳──► 禁止作为 web Key 来源
```

### 3.1 Provider 构造

```rust
pub struct WebToolsProvider {
    search: Box<dyn WebSearchSource>,
}

impl WebToolsProvider {
    pub fn from_settings(conn: &Connection) -> Self {
        let search: Box<dyn WebSearchSource> = match search_provider(conn) {
            SearchProvider::DuckDuckGo => Box::new(DuckDuckGoSearch),
            SearchProvider::DeepSeek => Box::new(DeepSeekSearch {
                api_key: deepseek_api_key(conn).unwrap_or_default(),
                base_url: deepseek_base_url(conn),
            }),
        };
        Self { search }
    }
}
```

- `mount/inventory.rs`：`WebToolsProvider::new()` → `from_settings(ctx.conn)`。
- Key 在挂载时快照，避免 `execute` 路径再碰模型配置；与现同步 `execute` / `spawn_blocking` 一致。

### 3.2 保持不变的契约

| 契约 | 说明 |
|---|---|
| 工具名 / schema | `web_search`：`query` + 可选 `count`（1–5，默认 3） |
| 挂载门控 | 仅云端 + `tools.web.enabled` |
| untrusted | `UNTRUSTED_SEARCH` 首行仍由 provider 注入 |
| 审计 | `tool_calls`；正文不落库；`mask_secrets` |
| `web_fetch` | 本机抓取 + SSRF 四不变量 |
| skill-auto / context retain | 仍认工具名 `web_search` |

---

## 4. DeepSeekSearch 行为

### 4.1 请求

| 项 | 规则 |
|---|---|
| Method / URL | `POST {base_url}/v1/tools/search` |
| Auth | `Authorization: Bearer <tools.web.deepseek.api_key>` |
| `query` | trim；1–128 Unicode（官方上限）；超长截断到 128 或 `web_bad_query`（实施选定一种并单测钉死） |
| `count` | 继续帽在 **1–5**（与现 schema 一致；官方允许 1–50） |
| `need_content` | **`false`**：搜索只给摘要；全文仍走 `web_fetch` |
| `ori_question` | 一期不传 |
| `localization` | 不传（不把用户 IP 当默认本地化） |

HTTP 客户端：继续 **`ureq` 同步**；**不新增** cargo 依赖。`scraper` 一期仍留给 `web_fetch` / DDG。

### 4.2 响应 → `SearchHit`

DeepSeek 单条含 `rerank_score` / `title` / `url` / `snippet` / `summary` / `content` / `site_name` / `date` / `authority` 等。

模型可见 `full` JSON 建议：

```json
{
  "title": "...",
  "url": "https://...",
  "snippet": "<优先 summary，否则短 snippet>",
  "date": "2026-06-01T00:00:00+00:00",
  "site_name": "Example News",
  "rerank_score": 2.4,
  "authority": 3
}
```

映射规则：

- `snippet` ← `summary`（约 600–800 字，供模型）若空则回退短 `snippet`
- **不把** `content` 塞进 search 结果（`need_content=false`）
- `site_icon` 可不入上下文
- 空 `results` → 与现网一致：`「{query}」没有搜索到结果`（**无命中 ≠ 失败**；官方：空结果不按次计费）

`ToolOutput.summary` 可继续用标题列表，可选附带站名。

### 4.3 错误映射

| HTTP / 情况 | 错误码 | 重试 |
|---|---|---|
| 网络 / 连接失败 | `web_offline` | 是（现有 Transport） |
| 超时 / 504 / 408 | `web_timeout` | 是 |
| 401 / key 空 | `web_auth` | 否 |
| 402 | `web_billing` | 否 |
| 429 | `web_rate_limited` | 可选纳入 web 重试（最多仍 2 次尝试） |
| 其它 4xx | `web_search_failed` | 否 |
| 5xx | `web_search_failed` 或按 timeout 类 | 可与现 web 策略对齐 |

文案须可操作（如指向 Web 检索卡配置 Key），且经 `mask_secrets`。

### 4.4 与模型 Key 隔离（MUST 单测）

构造：`llm_cloud_entries` 含合法 DeepSeek Key，但 `tools.web.deepseek.api_key` 为空，且 `search_provider=deepseek` → **必须** `web_auth`，**不得**搜成功。

---

## 5. UI（WebCard 增量）

总开关与现网骨架保留；`enabled` 后展开 provider；仅 DeepSeek 显示 Key 区：

```
┌ Web 检索 ──────────────────────── [总开关] ┐
│ 搜索后端  ( ) DuckDuckGo  ( ) DeepSeek      │
│                                             │
│ ── 仅 DeepSeek 选中时 ──                     │
│ API Key  [••••••••    ]  [保存] / [清除]    │
│ 接口地址 [https://api.deepseek.com]（高级） │
│ ⓘ 此 Key 仅用于网页搜索，与「云端模型」配置无关 │
│                                             │
│ 知情文案随 provider 切换（见下）              │
└─────────────────────────────────────────────┘
```

知情文案：

| Provider | 文案要点 |
|---|---|
| DDG | 搜索词 → DuckDuckGo；网页内容 → 已配置云端模型总结 |
| DeepSeek | 搜索词 → DeepSeek 搜索服务；**本 Key ≠ 云端模型 Key**；正文总结仍走对话云端模型 |

状态行：选中 DeepSeek 且未配 Key → `tone=danger`：「DeepSeek Search 未配置 API Key」。

---

## 6. 代码改动清单

### 6.1 保留不动

- `DuckDuckGoSearch` / `parse_ddg` / DDG 相关单测
- `web_fetch` + `validate_url` SSRF 内核
- `tools.web.enabled` 默认关、仅云端挂载
- 工具名 `web_search` / 参数 schema
- 无新 cargo 依赖

### 6.2 新增 / 修改

| 区域 | 内容 |
|---|---|
| `webtools/search_fetch.rs` | `DeepSeekSearch` 实现 `WebSearchSource` |
| `webtools/provider.rs` | provider / key / base_url 读写；`WebStatus` 扩展；`from_settings` |
| `webtools/mod.rs` | 错误码、模块注释、导出 |
| `webtools/tests.rs` | 映射 fixture；401/空结果；**隔离单测**；保留 DDG 测 |
| `mount/inventory.rs` | `from_settings(ctx.conn)` |
| `dialogue/cloud_util.rs` | 可选：`should_retry` 纳入 429 |
| `portability/manifest.rs` | `SECRET_SETTING_KEYS` += `tools.web.deepseek.api_key` |
| 前端 `WebCard.tsx`、types、commands、测试 | provider + Key UI 与文案 |
| [`plan-web.md`](../../plan-web.md) | 顶部一行指针指向本文（不改写历史章节） |

行数：改动后各手写源文件仍须 ≤700（AGENTS §12）。

---

## 7. 隐私、信任边界与攻击面

| 条款 | 做法 |
|---|---|
| Local-first / 知情 | 默认关；文案写明所选搜索后端与模型 Key 分离 |
| 信任边界 | Key 仅 Rust；前端最多 `hasDeepseekApiKey`；日志 / 审计 `mask_secrets` |
| 云端-only | 挂载条件不变 |
| 能力单点 | 仍 Builtin `web_search`；前端不平行实现搜索 |
| 可携带 | 导出剔除 web DeepSeek Key；导入不把密钥当普通 settings 带入 |
| PR 须说明 | 出站新增 `api.deepseek.com`（仅 provider=deepseek）；独立密钥存储面 +1 |

---

## 8. 里程碑

| 里程碑 | 内容 | 验收 |
|---|---|---|
| **M0** | 本方案落盘（本文） | 文档 review |
| **M1** | settings + `DeepSeekSearch` + 与 `llm_cloud` 隔离单测 | `pnpm check` + webtools 单测 |
| **M2** | `from_settings` 接线；DDG 路径回归 | mount / cloud_loop 相关测绿 |
| **M3** | WebCard provider/Key UI + 前端测 | `tsc` / 相关 test / lint |
| **M4** | portability SECRET + 真机 | 见 §9 |

预估：M1–M3 约 0.5–1 人日量级（契约不变）；M4 半日。

---

## 9. 测试计划

### 9.1 单测（无外网）

- 合法 DeepSeek JSON → `SearchHit` 映射（`summary` 优先）
- 空 `results` → 友好「无结果」
- query 超长 → 截断或 `web_bad_query`（与实现一致）
- HTTP 401 / 402 / 429 / 500 fixture → 对应错误码
- **隔离**：模型 Key 有、web Key 无 → `web_auth`
- provider=duckduckgo 时不要求 web Key
- descriptor 仍暴露 `web_search` / `web_fetch`
- portability：SECRET 列表含新 key；导出包无明文

### 9.2 真机 / 回归

- DDG + web on + 云端：行为与今天一致
- DeepSeek + 已配 web Key：能搜并引用 URL
- DeepSeek + 未配 web Key（模型 Key 仍在）：明说缺 Key，不编造
- web off：tools[] 无 web
- 本地模式：不挂载
- `web_fetch` SSRF 单测全绿
- skill-auto / context 对 `web_search` 名称假设不变

---

## 10. 风险与缓解

| 风险 | 缓解 |
|---|---|
| DeepSeek 按次计费（有结果才计） | 默认 provider=DDG；总开关默认关；count≤5 |
| 用户误把模型 Key / base（含 `/v1`）填进 Web 卡 | UI 说明 + base 校验/拼接约定；错误可区分 |
| `summary` 更长 → token 涨 | 条数帽 5；`compact_tool_result`；必要时再裁 snippet |
| 双 Key 心智负担 | WebCard 明确「与云端模型无关」；状态行缺 Key 提示 |
| 服务端 Web Tools 更「深度」 | 另开方案；**不替代**本期 Builtin 权威实现 |

---

## 11. 实施默认值（已拍板 + 默认）

### 已拍板

| # | 裁决 |
|---|---|
| 1 | 保留当前 DDG + 总开关配置 |
| 2 | 支持 DeepSeek web search **独立配置** |
| 3 | **不复用**模型中的 DeepSeek 配置 |

### 实施默认（无异议按此做）

| # | 默认 |
|---|---|
| A | 默认 `search_provider` = `duckduckgo` |
| B | `base_url` 可编辑（高级），默认 `https://api.deepseek.com` |
| C | `need_content=false`；`web_fetch` 仍本机 |
| D | provider=deepseek 且无 key：允许开总开关，搜索时 `web_auth`（挂载层不静默摘工具） |
| E | base_url 存 origin，代码拼 `/v1/tools/search` |

---

## 12. 二期（明确不在本期）

1. DeepSeek **Fetch API** 替换或降级本机 `web_fetch`（知情文案须写清正文经 DeepSeek 中转）。
2. 仅 `deepseek-flash` 路径试验服务端 `deepseek_web_search`（深度思考搜索）——旁路方案，不得替换 Builtin 权威。
3. `ori_question` 从当前 user turn 注入以改善检索。
4. WebCard「今日搜索 N 次」用量提示。
