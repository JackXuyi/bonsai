# spec-m1 — DeepSeek Search 后端 + settings

> 依赖：[`plan-web.md`](../../plan-web.md) 已落地的 `webtools` / `WebSearchSource` / `cloud && tools.web.enabled`。
> 目标：保留 DDG；新增独立配置的 DeepSeek Search API 后端；**禁止**复用 `llm_cloud_entries`。

## 1. Settings KV

| Key | 默认 | 说明 |
|---|---|---|
| `tools.web.enabled` | `"0"` | 保留总开关 |
| `tools.web.search_provider` | `"duckduckgo"` | `duckduckgo` \| `deepseek` |
| `tools.web.deepseek.api_key` | 空 | **SECRET**；仅 deepseek 需要 |
| `tools.web.deepseek.base_url` | `https://api.deepseek.com` | https origin；无 path、无 userinfo |

## 2. 模块

- `webtools/deepseek_search.rs`：`DeepSeekSearch { api_key, base_url }` + `parse_deepseek_results` + `validate_deepseek_base_url` + `clip_search_query`
- `WebToolsProvider::from_settings(conn)`：按 provider 注入 `DuckDuckGoSearch` 或 `DeepSeekSearch`（挂载时快照 key）
- `mount/inventory.rs`：`from_settings(ctx.conn)` 替换 `new()`
- `WebStatus` / `web_set_config`：扩展 provider、has_deepseek_api_key、deepseek_base_url；set 支持 patch key / base_url / provider
- 错误码：`web_auth` / `web_billing` / `web_rate_limited`；既有 `web_*` 保留
- HTTP：`ureq` POST `{base}/v1/tools/search`，`need_content: false`，`count` 仍帽 1–5；query 截断至 128 字
- `SearchHit`：`snippet` ← DeepSeek `summary` 优先，否则短 `snippet`

## 3. 测试清单（CI）

1. `parse_deepseek_results` fixture：summary 优先、空 results、count 帽
2. `validate_deepseek_base_url`：拒 http / 带 path / userinfo；默认可过
3. `clip_search_query`：>128 截断
4. **隔离**：`llm_cloud_entries` 有 key、web key 空、provider=deepseek → `web_auth`
5. provider=duckduckgo 不要求 web key（from_settings 仍为 DDG）
6. `web_set_config` 非法 base_url → Err；空字符串清 key → `has_deepseek_api_key=false`
7. 既有 DDG / SSRF / provider_search 测回归绿

## 4. 验收

- [x] `pnpm check` / 相关 `cargo test`（`webtools::` + portability allowlist）绿
- [x] grep 确认 `webtools/` 无路径从 `llm_cloud_entries` 读 web key
- [ ] 真机：DeepSeek provider + 独立 key 搜通；模型 key 有而 web key 无 → `web_auth`
