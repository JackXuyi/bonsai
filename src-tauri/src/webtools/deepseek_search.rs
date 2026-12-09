//! DeepSeek Search API backend (`POST /v1/tools/search`).
//! Independent of `llm_cloud_entries` — key comes only from tools.web.deepseek.*.
use serde::Deserialize;
use url::Url;

use super::search_fetch::{search_agent, SearchHit, WebSearchSource};
use super::WebError;

pub const DEFAULT_DEEPSEEK_BASE_URL: &str = "https://api.deepseek.com";
pub const DEEPSEEK_QUERY_MAX_CHARS: usize = 128;

pub struct DeepSeekSearch {
    pub api_key: String,
    pub base_url: String,
}

impl WebSearchSource for DeepSeekSearch {
    fn search(&self, query: &str, count: usize) -> Result<Vec<SearchHit>, WebError> {
        if self.api_key.trim().is_empty() {
            return Err(WebError::auth(
                "请在 Web 检索中配置 DeepSeek Search API Key（与云端模型 Key 无关）",
            ));
        }
        let q = clip_search_query(query);
        if q.is_empty() {
            return Err(WebError::bad_query());
        }
        let endpoint = format!(
            "{}/v1/tools/search",
            self.base_url.trim_end_matches('/')
        );
        let body = serde_json::json!({
            "query": q,
            "count": count,
            "need_content": false,
        });
        let resp = search_agent()
            .post(&endpoint)
            .set("Authorization", &format!("Bearer {}", self.api_key.trim()))
            .set("Content-Type", "application/json")
            .send_json(body)
            .map_err(map_deepseek_ureq)?;
        let status = resp.status();
        let text = resp
            .into_string()
            .map_err(|e| WebError::search_failed(format!("读取响应失败（{e}）")))?;
        if !(200..300).contains(&status) {
            return Err(map_deepseek_http(status, &text));
        }
        parse_deepseek_results(&text, count)
    }
}

fn map_deepseek_ureq(e: ureq::Error) -> WebError {
    match e {
        ureq::Error::Status(code, resp) => {
            let note = resp.into_string().unwrap_or_default();
            map_deepseek_http(code, &note)
        }
        ureq::Error::Transport(t) => {
            if t.kind() == ureq::ErrorKind::Io && t.to_string().contains("timed out") {
                WebError::timeout()
            } else {
                WebError::offline(t.to_string())
            }
        }
    }
}

fn map_deepseek_http(code: u16, body: &str) -> WebError {
    let head: String = body.chars().take(120).collect::<String>().replace('\n', " ");
    let note = if head.is_empty() {
        String::new()
    } else {
        format!("（{head}）")
    };
    match code {
        401 | 403 => WebError::auth(format!("鉴权失败 HTTP {code}{note}")),
        402 => WebError::billing(format!("账户余额不足 HTTP {code}{note}")),
        408 | 504 => WebError::timeout(),
        429 => WebError::rate_limited(format!("搜索限流 HTTP {code}{note}")),
        _ if (500..600).contains(&code) => {
            WebError::search_failed(format!("服务端错误 HTTP {code}{note}"))
        }
        _ => WebError::search_failed(format!("HTTP {code}{note}")),
    }
}

#[derive(Debug, Deserialize)]
struct DeepSeekSearchResponse {
    #[serde(default)]
    results: Vec<DeepSeekHit>,
}

#[derive(Debug, Deserialize)]
struct DeepSeekHit {
    #[serde(default)]
    title: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    snippet: String,
    #[serde(default)]
    summary: String,
}

/// 纯函数：JSON → SearchHit（summary 优先写入 snippet）。
pub(crate) fn parse_deepseek_results(json: &str, count: usize) -> Result<Vec<SearchHit>, WebError> {
    let parsed: DeepSeekSearchResponse = serde_json::from_str(json).map_err(|e| {
        WebError::search_failed(format!("响应不是合法 JSON（{e}）"))
    })?;
    let mut hits = Vec::new();
    for h in parsed.results.into_iter().take(count) {
        let title = collapse_ws(&h.title);
        let url = h.url.trim().to_string();
        let snippet = {
            let long = collapse_ws(&h.summary);
            if !long.is_empty() {
                long
            } else {
                collapse_ws(&h.snippet)
            }
        };
        if title.is_empty() || url.is_empty() {
            continue;
        }
        hits.push(SearchHit {
            title,
            url,
            snippet,
        });
    }
    Ok(hits)
}

fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn clip_search_query(query: &str) -> String {
    query
        .trim()
        .chars()
        .take(DEEPSEEK_QUERY_MAX_CHARS)
        .collect()
}

/// 仅接受 https origin（无 path / userinfo）。返回规范化字符串（无尾 `/`）。
pub(crate) fn validate_deepseek_base_url(raw: &str) -> Result<String, WebError> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(WebError::bad_base_url("不能为空"));
    }
    let u = Url::parse(trimmed).map_err(|e| WebError::bad_base_url(&format!("无法解析（{e}）")))?;
    if u.scheme() != "https" {
        return Err(WebError::bad_base_url("仅支持 https"));
    }
    if !u.username().is_empty() || u.password().is_some() {
        return Err(WebError::bad_base_url("不能包含用户名/密码"));
    }
    let Some(host) = u.host_str() else {
        return Err(WebError::bad_base_url("缺少主机名"));
    };
    let path = u.path();
    if path != "/" && !path.is_empty() {
        return Err(WebError::bad_base_url(
            "请填主机根地址（如 https://api.deepseek.com），不要带 /v1 路径",
        ));
    }
    if u.query().is_some() || u.fragment().is_some() {
        return Err(WebError::bad_base_url("不能包含 query/fragment"));
    }
    let port = match u.port() {
        Some(p) => format!(":{p}"),
        None => String::new(),
    };
    Ok(format!("https://{host}{port}"))
}
