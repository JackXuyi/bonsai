//! web_search / web_fetch HTTP implementation and page extraction.
use std::io::Read;

use url::{form_urlencoded, Url};

use super::url_guard::validate_url;
use super::{
    WebError, CONNECT_TIMEOUT, MAX_REDIRECT_HOPS, MAX_RESPONSE_BYTES, SEARCH_CONNECT_TIMEOUT,
    SEARCH_TOTAL_TIMEOUT, TOTAL_TIMEOUT, USER_AGENT,
};


/// Codebase idiom is sync ureq (mcp.rs: "ureq-style sync"). Redirects are
/// DISABLED — each 3xx is re-validated through [`validate_url`] manually.
fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(CONNECT_TIMEOUT)
        .timeout(TOTAL_TIMEOUT)
        .redirects(0)
        .user_agent(USER_AGENT)
        .build()
}

/// 搜索专用 agent：同一套重定向/UA 约定，只是超时更短（理由见常量注释）。
pub(crate) fn search_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(SEARCH_CONNECT_TIMEOUT)
        .timeout(SEARCH_TOTAL_TIMEOUT)
        .redirects(0)
        .user_agent(USER_AGENT)
        .build()
}

fn map_ureq_error(e: ureq::Error) -> WebError {
    match e {
        ureq::Error::Status(code, resp) => WebError::http_status(code).with_body_note(resp),
        ureq::Error::Transport(t) => {
            // ureq 2.12 无独立 Timeout kind：超时以 Io 形态出现，靠消息识别。
            if t.kind() == ureq::ErrorKind::Io && t.to_string().contains("timed out") {
                WebError::timeout()
            } else {
                WebError::offline(t.to_string())
            }
        }
    }
}

impl WebError {
    pub(crate) fn with_body_note(mut self, resp: ureq::Response) -> Self {
        if let Ok(text) = resp.into_string() {
            let head: String = text.chars().take(120).collect();
            self.message = format!("{}（{}）", self.message, head.replace('\n', " "));
        }
        self
    }
}

pub(crate) fn content_type_ok(ct: &str) -> bool {
    let mime = ct.split(';').next().unwrap_or("").trim().to_lowercase();
    mime.is_empty()
        || mime.starts_with("text/")
        || matches!(
            mime.as_str(),
            "application/json"
                | "application/xml"
                | "application/xhtml+xml"
                | "application/atom+xml"
                | "application/rss+xml"
        )
}

/// Content-Length 前置拒绝 + take() 读取上限双保险。
fn read_capped(resp: ureq::Response) -> Result<String, WebError> {
    if let Some(len) = resp
        .header("content-length")
        .and_then(|v| v.trim().parse::<u64>().ok())
    {
        if len > MAX_RESPONSE_BYTES as u64 {
            return Err(WebError::too_large());
        }
    }
    let mut reader = resp.into_reader().take((MAX_RESPONSE_BYTES + 1) as u64);
    let mut buf = Vec::new();
    reader
        .read_to_end(&mut buf)
        .map_err(|e| WebError::offline(format!("响应读取中断（{e}）")))?;
    if buf.len() > MAX_RESPONSE_BYTES {
        return Err(WebError::too_large());
    }
    Ok(String::from_utf8_lossy(&buf).to_string())
}

// ---------------------------------------------------------------- fetch (plan §3.2/§3.3)

#[derive(Debug)]
pub struct FetchedPage {
    pub url: String,
    pub title: String,
    pub text: String,
    pub bytes: usize,
}

/// Fetch a page: validate → GET (manual redirect hops, each re-validated)
/// → content-type/size gates → scraper extraction. `text` is the extracted
/// main text, already whitespace-collapsed.
pub fn fetch_page(raw: &str) -> Result<FetchedPage, WebError> {
    let mut url = validate_url(raw)?;
    let agent = http_agent();
    for _hop in 0..=MAX_REDIRECT_HOPS {
        let resp = match agent.get(url.as_str()).call() {
            Ok(r) => r,
            // ureq 在 redirects(0) 下对 3xx 的返回形态（Status 错误或 Ok 响应）
            // 都按重定向处理——两种形态都覆盖，内核行为与库实现细节解耦。
            Err(ureq::Error::Status(code, resp)) if (300..400).contains(&code) => {
                follow_redirect(&mut url, resp.header("location"))?;
                continue;
            }
            Err(other) => return Err(map_ureq_error(other)),
        };
        if (300..400).contains(&resp.status()) {
            follow_redirect(&mut url, resp.header("location"))?;
            continue;
        }
        let ct = resp.header("content-type").unwrap_or("");
        if !content_type_ok(ct) {
            return Err(WebError::binary_type(ct));
        }
        let html = read_capped(resp)?;
        let (title, text) = extract_page_text(&html);
        if text.is_empty() {
            return Err(WebError::no_text());
        }
        return Ok(FetchedPage {
            url: url.as_str().to_string(),
            title,
            bytes: html.len(),
            text,
        });
    }
    Err(WebError::redirect_loop())
}

pub(crate) fn follow_redirect(url: &mut Url, location: Option<&str>) -> Result<(), WebError> {
    let loc = location.ok_or_else(WebError::bad_redirect)?;
    // 相对/绝对 Location 都由 url.join 解析；解析后的新 URL 重新过内核。
    let next = url
        .join(loc.trim())
        .map_err(|e| WebError::bad_url(&format!("重定向目标非法（{e}）")))?;
    *url = validate_url(next.as_str())?;
    Ok(())
}

// ---------------------------------------------------------------- extraction (plan §3.4)

/// 启发式正文提取（plan §3.4：克制，不做 readability 密度打分）。
/// 剔除 script/style/nav/footer/aside/noscript 内的文本，按 DOM 顺序收集
/// 段落级元素的文本，空白折叠。
pub(crate) fn extract_page_text(html: &str) -> (String, String) {
    use scraper::{ElementRef, Html, Selector};

    const STRIP_TAGS: &[&str] = &[
        "script", "style", "noscript", "nav", "footer", "aside", "header",
    ];

    let doc = Html::parse_document(html);
    let title = doc
        .select(&Selector::parse("title").unwrap())
        .next()
        .map(|t| collapse_ws(&t.text().collect::<String>()))
        .unwrap_or_default();

    let content_sel =
        Selector::parse("p, h1, h2, h3, h4, h5, h6, li, td, blockquote, pre").unwrap();
    let inside_stripped = |el: &ElementRef| {
        el.ancestors().any(|a| match a.value() {
            scraper::Node::Element(e) => STRIP_TAGS.contains(&e.name()),
            _ => false,
        })
    };
    let mut lines: Vec<String> = Vec::new();
    for el in doc.select(&content_sel) {
        if inside_stripped(&el) {
            continue;
        }
        let text = collapse_ws(&el.text().collect::<String>());
        if !text.is_empty() && lines.last().map(|l| l != &text).unwrap_or(true) {
            lines.push(text);
        }
    }
    (title, lines.join("\n"))
}

fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ---------------------------------------------------------------- search (plan §3.5)

#[derive(Debug, Clone, serde::Serialize)]
pub struct SearchHit {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

/// 搜索后端 trait（plan §3.5 可插拔）：v1 = DuckDuckGo HTML（无 key），
/// 反爬/结构变化一律显式报错，绝不降级到编造。
pub trait WebSearchSource: Send + Sync {
    fn search(&self, query: &str, count: usize) -> Result<Vec<SearchHit>, WebError>;
}

pub struct DuckDuckGoSearch;

impl WebSearchSource for DuckDuckGoSearch {
    fn search(&self, query: &str, count: usize) -> Result<Vec<SearchHit>, WebError> {
        let target = format!(
            "https://html.duckduckgo.com/html/?q={}",
            form_urlencoded::Serializer::new(String::new())
                .append_pair("q", query)
                .finish()
        );
        let url = validate_url(&target)?;
        let resp = search_agent()
            .get(url.as_str())
            .call()
            .map_err(|e| match e {
                // DDG 反爬（429/403）是「搜索失败」而非「网络离线」，错误码分离。
                ureq::Error::Status(code, resp) => {
                    WebError::search_failed(format!("HTTP {code}")).with_body_note(resp)
                }
                other => WebError::search_failed(map_ureq_error(other).to_string()),
            })?;
        let html = read_capped(resp)?;
        Ok(parse_ddg(&html, count))
    }
}

/// DDG HTML 解析（纯函数，fixture 单测锁行为）。结果条目形如
/// `div.result > a.result__a`（标题+链接）+ `a.result__snippet`（摘要）。
pub(crate) fn parse_ddg(html: &str, count: usize) -> Vec<SearchHit> {
    use scraper::{Html, Selector};

    let doc = Html::parse_document(html);
    let result_sel = Selector::parse("div.result, div.web-result").unwrap();
    let link_sel = Selector::parse("a.result__a").unwrap();
    let snip_sel = Selector::parse("a.result__snippet, div.result__snippet").unwrap();

    let mut hits = Vec::new();
    for el in doc.select(&result_sel).take(count) {
        let Some(a) = el.select(&link_sel).next() else {
            continue;
        };
        let title = collapse_ws(&a.text().collect::<String>());
        let href = a.value().attr("href").unwrap_or_default();
        let url = resolve_result_href(href);
        let snippet = el
            .select(&snip_sel)
            .next()
            .map(|s| collapse_ws(&s.text().collect::<String>()))
            .unwrap_or_default();
        if !title.is_empty() && !url.is_empty() {
            hits.push(SearchHit {
                title,
                url,
                snippet,
            });
        }
    }
    hits
}

/// DDG 的结果链接是 `//duckduckgo.com/l/?uddg=<encoded>&rut=...` 跳转包装：
/// 解出 uddg 真实目标；直接外链原样返回；DDG 内部链接与奇怪 scheme 丢弃。
pub(crate) fn resolve_result_href(href: &str) -> String {
    let href = href.trim();
    let absolute = match href.strip_prefix("//") {
        Some(rest) => format!("https://{rest}"),
        None => href.to_string(),
    };
    let Ok(u) = Url::parse(&absolute) else {
        return String::new();
    };
    if u.domain()
        .map(|d| d.ends_with("duckduckgo.com"))
        .unwrap_or(false)
    {
        let target = u
            .query_pairs()
            .find(|(k, _)| k == "uddg")
            .map(|(_, v)| v.into_owned());
        match target {
            Some(t) => match Url::parse(&t) {
                Ok(parsed) if matches!(parsed.scheme(), "http" | "https") => t,
                _ => String::new(),
            },
            None => String::new(), // ddg 内部页（非结果），丢弃
        }
    } else if matches!(u.scheme(), "http" | "https") {
        absolute
    } else {
        String::new()
    }
}
