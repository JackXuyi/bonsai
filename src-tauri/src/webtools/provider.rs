//! Descriptors, ToolProvider, and settings gate for web tools.
use rusqlite::Connection;

use crate::agent_tools::{
    ToolAccess, ToolCall, ToolDescriptor, ToolKind, ToolOutput, ToolProvider,
};

use super::deepseek_search::{
    validate_deepseek_base_url, DeepSeekSearch, DEFAULT_DEEPSEEK_BASE_URL,
};
use super::search_fetch::{fetch_page, DuckDuckGoSearch, FetchedPage, WebSearchSource};
use super::{
    WebError, MAX_SEARCH_RESULTS, SEARCH_SUMMARY_CHARS, UNTRUSTED_FETCH, UNTRUSTED_SEARCH,
};

const SETTING_ENABLED: &str = "tools.web.enabled";
const SETTING_PROVIDER: &str = "tools.web.search_provider";
const SETTING_DEEPSEEK_KEY: &str = "tools.web.deepseek.api_key";
const SETTING_DEEPSEEK_BASE: &str = "tools.web.deepseek.base_url";

pub(crate) const PROVIDER_DDG: &str = "duckduckgo";
pub(crate) const PROVIDER_DEEPSEEK: &str = "deepseek";

pub(crate) fn web_enabled(conn: &Connection) -> bool {
    match crate::memory::db::get_setting(conn, SETTING_ENABLED) {
        Ok(Some(v)) => v == "1",
        _ => false, // 默认关（plan §3.1：知情开关）
    }
}

pub(crate) fn search_provider(conn: &Connection) -> &'static str {
    match crate::memory::db::get_setting(conn, SETTING_PROVIDER) {
        Ok(Some(v)) if v == PROVIDER_DEEPSEEK => PROVIDER_DEEPSEEK,
        _ => PROVIDER_DDG,
    }
}

fn deepseek_api_key(conn: &Connection) -> String {
    crate::memory::db::get_setting(conn, SETTING_DEEPSEEK_KEY)
        .ok()
        .flatten()
        .unwrap_or_default()
}

fn deepseek_base_url(conn: &Connection) -> String {
    match crate::memory::db::get_setting(conn, SETTING_DEEPSEEK_BASE) {
        Ok(Some(v)) if !v.trim().is_empty() => match validate_deepseek_base_url(&v) {
            Ok(ok) => ok,
            Err(_) => DEFAULT_DEEPSEEK_BASE_URL.to_string(),
        },
        _ => DEFAULT_DEEPSEEK_BASE_URL.to_string(),
    }
}

fn status_of(conn: &Connection) -> WebStatus {
    let key = deepseek_api_key(conn);
    WebStatus {
        enabled: web_enabled(conn),
        search_provider: search_provider(conn).to_string(),
        has_deepseek_api_key: !key.trim().is_empty(),
        deepseek_base_url: deepseek_base_url(conn),
    }
}

#[tauri::command]
pub fn web_status(
    store: tauri::State<'_, crate::memory::MemoryStore>,
) -> Result<WebStatus, String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    Ok(status_of(&conn))
}

#[derive(serde::Serialize)]
pub struct WebStatus {
    pub enabled: bool,
    pub search_provider: String,
    pub has_deepseek_api_key: bool,
    pub deepseek_base_url: String,
}

// 前端 commands 统一传 snake_case（见 `@/lib/types`）；Tauri 默认 camelCase
// 会把 `search_provider` 静默丢成 None，表现为「点 DeepSeek 切不过去」。
#[tauri::command(rename_all = "snake_case")]
pub fn web_set_config(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    enabled: Option<bool>,
    search_provider: Option<String>,
    deepseek_api_key: Option<String>,
    deepseek_base_url: Option<String>,
) -> Result<WebStatus, String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    if let Some(v) = enabled {
        crate::memory::db::set_setting(&conn, SETTING_ENABLED, if v { "1" } else { "0" })
            .map_err(|e| e.to_string())?;
    }
    if let Some(raw) = search_provider {
        let p = raw.trim();
        if p != PROVIDER_DDG && p != PROVIDER_DEEPSEEK {
            return Err(format!(
                "web_bad_provider:搜索后端只能是 {PROVIDER_DDG} 或 {PROVIDER_DEEPSEEK}"
            ));
        }
        crate::memory::db::set_setting(&conn, SETTING_PROVIDER, p).map_err(|e| e.to_string())?;
    }
    if let Some(key) = deepseek_api_key {
        // 空字符串 = 清除；省略字段（None）= 不改。
        crate::memory::db::set_setting(&conn, SETTING_DEEPSEEK_KEY, key.trim())
            .map_err(|e| e.to_string())?;
    }
    if let Some(raw) = deepseek_base_url {
        let normalized = validate_deepseek_base_url(&raw).map_err(|e| e.to_string())?;
        crate::memory::db::set_setting(&conn, SETTING_DEEPSEEK_BASE, &normalized)
            .map_err(|e| e.to_string())?;
    }
    Ok(status_of(&conn))
}

fn web_schema() -> String {
    r#"{"type":"object","properties":{"query":{"type":"string","description":"搜索关键词"},"count":{"type":"integer","description":"可选，返回条数（1-5，默认 3）"}},"required":["query"]}"#.into()
}

/// 设置页「内置工具」清单与模型视图共用的单源（与 memory_search/filetools
/// 同一模式）。描述标明外发面；外发边界由挂载开关决定（plan-context/v1）。
pub fn builtin_descriptors() -> Vec<ToolDescriptor> {
    vec![
        ToolDescriptor {
            name: "web_search".into(),
            summary: "搜公开网页的标题/链接/摘要（不是本地记忆或文件；搜索词离机）".into(),
            detail: web_schema(),
            kind: ToolKind::Builtin,
            remote: false,
            access: ToolAccess::Read,
        },
        ToolDescriptor {
            name: "web_fetch".into(),
            summary: "按 URL 拉取公开网页正文（需 http/https；不是本地文件；内容离机）".into(),
            detail: r#"{"type":"object","properties":{"url":{"type":"string","description":"要读取的网页 URL（http/https）"},"offset":{"type":"integer","description":"可选，从第 N 个字符续读"},"max_chars":{"type":"integer","description":"可选，本段最多字符（默认 2000，上限 2400）"}},"required":["url"]}"#.into(),
            kind: ToolKind::Builtin,
            remote: false,
            access: ToolAccess::Read,
        },
    ]
}

/// 挂载条件（build_agent_kit）：`tools.web.enabled`。开关在挂载层生效，
/// 关闭时 tools[] 里根本看不到 web 工具（与 filetools 同语义）。
pub struct WebToolsProvider {
    pub(crate) search: Box<dyn WebSearchSource>,
}

impl WebToolsProvider {
    /// 单测 / 默认：DuckDuckGo（无 key）。
    pub fn new() -> Self {
        Self {
            search: Box::new(DuckDuckGoSearch),
        }
    }

    /// 按 settings 快照搜索后端（DeepSeek key 在此快照，不读模型配置）。
    pub fn from_settings(conn: &Connection) -> Self {
        let search: Box<dyn WebSearchSource> = match search_provider(conn) {
            PROVIDER_DEEPSEEK => Box::new(DeepSeekSearch {
                api_key: deepseek_api_key(conn),
                base_url: deepseek_base_url(conn),
            }),
            _ => Box::new(DuckDuckGoSearch),
        };
        Self { search }
    }
}

impl Default for WebToolsProvider {
    fn default() -> Self {
        Self::new()
    }
}

fn web_search_tool(
    search: &dyn WebSearchSource,
    args: &serde_json::Value,
) -> Result<ToolOutput, WebError> {
    let query = args
        .get("query")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .ok_or_else(WebError::bad_query)?;
    let count = args
        .get("count")
        .and_then(|v| v.as_u64())
        .map(|c| (c as usize).clamp(1, MAX_SEARCH_RESULTS))
        .unwrap_or(3);
    let hits = search.search(query, count)?;
    if hits.is_empty() {
        return Ok(ToolOutput {
            display: Vec::new(),
            summary: format!("「{query}」没有搜索到结果"),
            full: String::new(),
            images: Vec::new(),
        });
    }
    let mut summary = format!("{} 条结果：", hits.len());
    for h in hits.iter().take(3) {
        summary.push_str(&format!(" 「{}」", h.title));
    }
    let full = format!(
        "{UNTRUSTED_SEARCH}\n{}",
        serde_json::to_string_pretty(&hits).unwrap_or_default()
    );
    Ok(ToolOutput {
        display: crate::dialogue::display_blocks::project_web_hits(query, &hits)
            .into_iter()
            .collect(),
        summary: crate::agent_tools::clip_chars(&summary, SEARCH_SUMMARY_CHARS),
        full,
        images: Vec::new(),
    })
}

fn web_fetch_tool(args: &serde_json::Value) -> Result<ToolOutput, WebError> {
    let url = args
        .get("url")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|u| !u.is_empty())
        .ok_or_else(|| WebError::bad_url("缺少 url 参数"))?;
    // 忽略 offset：同轮续读由 execute_audited + body_cache 切段，避免重抓。
    let page = fetch_page(url)?;
    let summary = build_fetch_summary(&page);
    Ok(ToolOutput {
        display: Vec::new(),
        summary,
        full: page.text,
        images: Vec::new(),
    })
}

/// 纯函数（单测直调）：元数据头；正文分页改由 `tool_paging` / execute_audited。
pub(crate) fn build_fetch_summary(page: &FetchedPage) -> String {
    let title_note = if page.title.is_empty() {
        String::new()
    } else {
        format!("「{}」", page.title)
    };
    format!(
        "{UNTRUSTED_FETCH}\n网页：{title_note}\n来源 URL：{}\n{}",
        page.url, page.text
    )
}

impl ToolProvider for WebToolsProvider {
    fn descriptors(&self) -> Vec<ToolDescriptor> {
        builtin_descriptors()
    }

    fn execute(&self, call: &ToolCall) -> Result<ToolOutput, String> {
        match call.name.as_str() {
            "web_search" => {
                web_search_tool(self.search.as_ref(), &call.args).map_err(|e| e.to_string())
            }
            "web_fetch" => web_fetch_tool(&call.args).map_err(|e| e.to_string()),
            _ => Err("unsupported".into()),
        }
    }
}
