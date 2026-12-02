//! Descriptors, ToolProvider, and settings gate for web tools.
use rusqlite::Connection;

use crate::agent_tools::{
    ToolAccess, ToolCall, ToolDescriptor, ToolKind, ToolOutput, ToolProvider,
};

use super::search_fetch::{fetch_page, DuckDuckGoSearch, FetchedPage, WebSearchSource};
use super::{
    WebError, FETCH_SUMMARY_CHARS, MAX_SEARCH_RESULTS, SEARCH_SUMMARY_CHARS, UNTRUSTED_FETCH,
    UNTRUSTED_SEARCH,
};


const SETTING_ENABLED: &str = "tools.web.enabled";

pub(crate) fn web_enabled(conn: &Connection) -> bool {
    match crate::memory::db::get_setting(conn, SETTING_ENABLED) {
        Ok(Some(v)) => v == "1",
        _ => false, // 默认关（plan §3.1：知情开关）
    }
}

#[tauri::command]
pub fn web_status(
    store: tauri::State<'_, crate::memory::MemoryStore>,
) -> Result<WebStatus, String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    Ok(WebStatus {
        enabled: web_enabled(&conn),
    })
}

#[derive(serde::Serialize)]
pub struct WebStatus {
    pub enabled: bool,
}

#[tauri::command]
pub fn web_set_config(
    store: tauri::State<'_, crate::memory::MemoryStore>,
    enabled: Option<bool>,
) -> Result<WebStatus, String> {
    let conn = store.inner().write_guard().map_err(|e| e.to_string())?;
    if let Some(v) = enabled {
        crate::memory::db::set_setting(&conn, SETTING_ENABLED, if v { "1" } else { "0" })
            .map_err(|e| e.to_string())?;
    }
    Ok(WebStatus {
        enabled: web_enabled(&conn),
    })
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
            detail: r#"{"type":"object","properties":{"url":{"type":"string","description":"要读取的网页 URL（http/https）"}},"required":["url"]}"#.into(),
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
    pub fn new() -> Self {
        Self {
            search: Box::new(DuckDuckGoSearch),
        }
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
            summary: format!("「{query}」没有搜索到结果"),
            full: String::new(),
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
        summary: crate::agent_tools::clip_chars(&summary, SEARCH_SUMMARY_CHARS),
        full,
    })
}

fn web_fetch_tool(args: &serde_json::Value) -> Result<ToolOutput, WebError> {
    let url = args
        .get("url")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|u| !u.is_empty())
        .ok_or_else(|| WebError::bad_url("缺少 url 参数"))?;
    let page = fetch_page(url)?;
    let summary = build_fetch_summary(&page);
    Ok(ToolOutput {
        summary,
        full: page.text,
    })
}

/// 纯函数（单测直调）：untrusted 首行 + 标题/URL 元数据 + 截断标记 + 正文。
pub(crate) fn build_fetch_summary(page: &FetchedPage) -> String {
    let truncated = page.text.chars().count() > FETCH_SUMMARY_CHARS;
    let title_note = if page.title.is_empty() {
        String::new()
    } else {
        format!("「{}」", page.title)
    };
    let mut summary = format!(
        "{UNTRUSTED_FETCH}\n网页：{title_note}\n来源 URL：{}\n",
        page.url
    );
    if truncated {
        summary.push_str("…[截断]\n");
    }
    summary.push_str(
        &page
            .text
            .chars()
            .take(FETCH_SUMMARY_CHARS)
            .collect::<String>(),
    );
    summary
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
