# spec-m2 — WebCard UI + 可携带 + 验收

> 依赖：spec-m1。目标：WebCard 可选后端与独立 Key；导出剔除密钥；真机双路径可走通。

## 1. 前端

- `WebStatus`：`enabled` / `search_provider` / `has_deepseek_api_key` / `deepseek_base_url`（snake_case，对齐 `@/lib/types`）
- `webSetConfig`：可选 `search_provider` / `deepseek_api_key` / `deepseek_base_url`
- `WebCard`：总开关保留；`Segmented` 切 DuckDuckGo / DeepSeek；DeepSeek 下 API Key（已保存留空=不改）+ 清除 + 高级 base_url
- 文案：DeepSeek Key **与云端模型配置无关**；缺 key 时状态行 danger

## 2. 可携带

- `SECRET_SETTING_KEYS` += `tools.web.deepseek.api_key`
- `SETTINGS_ALLOWLIST` += `tools.web.enabled` / `tools.web.search_provider` / `tools.web.deepseek.base_url`
- portability 单测断言 SECRET 含新 key

## 3. 文档

- [`plan-web.md`](../../plan-web.md) 顶部指针 → plan-web-deepseek-search/v1
- 方案状态随实施更新

## 4. 测试 / 验收

1. [x] WebCard：默认关文案；切 DeepSeek 见 Key 区；缺 key 危险态；setConfig 透传 provider（`WebCard.test.tsx`）
2. [x] CI：前端 vitest + `tsc --noEmit`
3. [ ] 真机（非 CI）：DDG 路径；DeepSeek + web key；模型 key 有而 web key 无 → 搜索 `web_auth`
