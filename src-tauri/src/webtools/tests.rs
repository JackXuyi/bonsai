use crate::agent_tools::{ToolCall, ToolProvider};
use url::Url;

use super::*;

fn code_of(r: Result<Url, WebError>) -> &'static str {
    r.unwrap_err().code
}

/// plan §3.2 八类反例（全部网络无关：字面 IP / 环回名 / 非法 scheme）。
#[test]
fn kernel_rejects_all_ssrf_counterexamples() {
    // 环回（IPv4 字面量 + localhost 名 + IPv6 字面量 + IPv4-mapped v6）
    for url in [
        "http://127.0.0.1:11434/",
        "http://localhost/anything",
        "http://localhost:8080/x",
        "http://[::1]/",
        "http://[::ffff:127.0.0.1]/",
        "http://foo.localhost/x",
    ] {
        assert_eq!(code_of(validate_url(url)), "web_private_host", "url: {url}");
    }
    // 私网段（RFC1918 / CGNAT / 链路本地 / 未指定 / IPv6 ULA）
    for url in [
        "http://192.168.1.1/admin",
        "http://10.0.0.5/x",
        "http://172.16.0.1/x",
        "http://169.254.169.254/latest/meta-data",
        "http://100.64.0.1/x",
        "http://0.0.0.0/x",
        "http://[fd00::1]/",
        "http://[fe80::1]/",
    ] {
        assert_eq!(code_of(validate_url(url)), "web_private_host", "url: {url}");
    }
    // scheme 白名单
    assert_eq!(
        code_of(validate_url("file:///etc/passwd")),
        "web_bad_scheme"
    );
    assert_eq!(
        code_of(validate_url("ftp://example.com/x")),
        "web_bad_scheme"
    );
    // 端口白名单
    assert_eq!(
        code_of(validate_url("http://8.8.8.8:8080/")),
        "web_bad_port"
    );
    // scheme 合法但域名解析不出来 → 明确离线报错，不虚构
    assert_eq!(
        code_of(validate_url("http://bonsai-nonexistent.invalid/")),
        "web_offline"
    );
}

/// 公网字面 IP 放行（不需要 DNS）；域名用 .invalid 测失败路径，避免
/// 单测触网。
#[test]
fn kernel_allows_public_literal_ips() {
    for url in ["http://8.8.8.8/dns-query", "https://93.184.216.34/"] {
        assert!(validate_url(url).is_ok(), "url: {url}");
    }
}

/// SSRF 顺序铁律：内核在任何网络 I/O 之前拒绝环回目标——本地监听一个
/// 端口但从不 accept，若内核放行，请求会真的打进来。
#[test]
fn fetch_rejects_loopback_before_any_connection() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let err = fetch_page(&format!("http://127.0.0.1:{port}/x")).unwrap_err();
    assert_eq!(err.code, "web_private_host");
    // 期间无任何连接到达（没有 accept 线程，连接成功必挂起——错误码
    // 已证明在 connect 之前就被内核拦截）。
}

/// 重定向解析：相对 Location join 到新 URL，新 URL 重新过内核
/// （公网页 302 到内网 = 经典 SSRF 绕法）。
#[test]
fn redirect_locations_reenter_the_kernel() {
    // 基址用公网字面 IP，零 DNS——本机若把 example.com 劫持到
    // 198.18/15（基准网段），字面量路径仍稳定。
    let base = validate_url("https://93.184.216.34/a/b/").unwrap();
    // 相对路径
    let mut u = base.clone();
    follow_redirect(&mut u, Some("page.html")).unwrap();
    assert_eq!(u.as_str(), "https://93.184.216.34/a/b/page.html");
    // 绝对但指向环回 → 拒绝
    let mut u = base.clone();
    assert_eq!(
        follow_redirect(&mut u, Some("http://127.0.0.1:8080/"))
            .unwrap_err()
            .code,
        "web_private_host"
    );
    // 缺 Location → 显式报错
    let mut u = base.clone();
    assert_eq!(
        follow_redirect(&mut u, None).unwrap_err().code,
        "web_bad_redirect"
    );
}

/// Content-Type 闸门：文本类放行，二进制拒绝，空按 html 处理。
#[test]
fn content_type_gate() {
    for ct in [
        "text/html; charset=utf-8",
        "text/plain",
        "application/json",
        "",
    ] {
        assert!(content_type_ok(ct), "ct: {ct}");
    }
    for ct in [
        "application/zip",
        "image/png",
        "video/mp4",
        "application/octet-stream",
    ] {
        assert!(!content_type_ok(ct), "ct: {ct}");
    }
}

/// 启发式提取 fixture：title 收集、script/nav/footer 剔除、空白折叠。
#[test]
fn extraction_strips_chrome_and_keeps_body() {
    let html = r#"<html><head><title>  测试
    页面 </title><style>body{color:red}</style></head>
    <body><nav><p>导航链接文本不应出现</p></nav>
    <script>var evil = "script 文本不应出现";</script>
    <h1>标题一</h1>
    <p>第一段 内容，含 多余空白。</p>
    <footer><p>页脚不应出现</p></footer>
    <p>第二段。</p>
    </body></html>"#;
    let (title, text) = extract_page_text(html);
    assert_eq!(title, "测试 页面");
    assert_eq!(text, "标题一\n第一段 内容，含 多余空白。\n第二段。");
}

/// 提取兜底：无正文 → 调用方转 web_no_text（不返回空串让模型编造）。
#[test]
fn extraction_empty_body_is_detectable() {
    let (_, text) = extract_page_text("<html><body></body></html>");
    assert!(text.is_empty());
}

/// DDG 结果链接解包：uddg 跳转包装 → 真实目标；直接外链原样；内部
/// 链接与奇怪 scheme 丢弃。
#[test]
fn ddg_href_resolution() {
    assert_eq!(
        resolve_result_href("//duckduckgo.com/l/?uddg=https%3A%2F%2Ftokio.rs%2F&rut=abc"),
        "https://tokio.rs/"
    );
    assert_eq!(
        resolve_result_href("https://example.com/page?a=1"),
        "https://example.com/page?a=1"
    );
    // uddg 指向非 http(s) scheme → 丢弃
    assert_eq!(
        resolve_result_href("//duckduckgo.com/l/?uddg=javascript%3Aalert(1)"),
        ""
    );
    // DDG 内部页（无 uddg）→ 丢弃
    assert_eq!(resolve_result_href("//duckduckgo.com/y.js?ad=1"), "");
    assert_eq!(resolve_result_href(""), "");
}

/// parse_ddg fixture：按 DDG HTML 多年稳定的结构写，锁解析行为。
#[test]
fn parse_ddg_fixture() {
    let html = r##"
    <html><body>
    <div class="result results_links results_links_default web-result">
      <h2 class="result__title"><a class="result__a" href="//duckduckgo.com/l/?uddg=https%3A%2F%2Ftokio.rs%2F&amp;rut=abc">Tokio - 官方站</a></h2>
      <a class="result__snippet" href="#">Rust 的异步运行时，包含 多行  摘要文本</a>
    </div>
    <div class="result">
      <h2><a class="result__a" href="https://example.com/guide">直接外链结果</a></h2>
      <a class="result__snippet">这是一段摘要</a>
    </div>
    <div class="result">
      <h2><a class="result__a" href="//duckduckgo.com/y.js">内部链接无标题目标</a></h2>
      <a class="result__snippet">应被丢弃</a>
    </div>
    </body></html>"##;
    let hits = parse_ddg(html, 5);
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].title, "Tokio - 官方站");
    assert_eq!(hits[0].url, "https://tokio.rs/");
    assert_eq!(hits[0].snippet, "Rust 的异步运行时，包含 多行 摘要文本");
    assert_eq!(hits[1].url, "https://example.com/guide");
    // count 生效
    assert_eq!(parse_ddg(html, 1).len(), 1);
}

/// mock 搜索源：provider 分发 + count clamp + summary 截断 + untrusted。
struct MockSearch(Vec<SearchHit>);
impl WebSearchSource for MockSearch {
    fn search(&self, _q: &str, count: usize) -> Result<Vec<SearchHit>, WebError> {
        Ok(self.0.iter().take(count).cloned().collect())
    }
}

fn hit(i: usize) -> SearchHit {
    SearchHit {
        title: format!("结果{i}"),
        url: format!("https://example.com/{i}"),
        snippet: format!("摘要{i}"),
    }
}

#[test]
fn provider_search_dispatch_and_gates() {
    let p = WebToolsProvider {
        search: Box::new(MockSearch((0..10).map(hit).collect())),
    };
    let call = |name: &str, args: serde_json::Value| ToolCall {
        name: name.into(),
        args,
    };

    // 缺 query → 结构化报错
    assert_eq!(
        p.execute(&call("web_search", serde_json::json!({})))
            .unwrap_err(),
        "web_bad_query: 缺少搜索关键词 query"
    );
    // 正常路径：count clamp 到 5，full 带 untrusted 首行
    let out = p
        .execute(&call(
            "web_search",
            serde_json::json!({"query": "rust", "count": 99}),
        ))
        .unwrap();
    assert!(out.full.starts_with(UNTRUSTED_SEARCH));
    assert!(out.full.contains("\"url\""));
    assert!(out.summary.contains("5 条结果"));
    assert_eq!(out.display.len(), 1);
    let block = serde_json::to_value(&out.display[0]).unwrap();
    assert_eq!(block["kind"], "web_hits");
    assert_eq!(block["query"], "rust");
    assert_eq!(block["hits"].as_array().unwrap().len(), 5);
    // 空结果 → 诚实「没有搜索到」，不是编造
    let p0 = WebToolsProvider {
        search: Box::new(MockSearch(vec![])),
    };
    let out = p0
        .execute(&call("web_search", serde_json::json!({"query": "x"})))
        .unwrap();
    assert!(out.summary.contains("没有搜索到"));
    assert!(out.display.is_empty(), "empty results must not project a card");
    // 未知工具名 → unsupported（沿用 skill 语义）
    assert_eq!(
        p.execute(&call("web_delete", serde_json::json!({})))
            .unwrap_err(),
        "unsupported"
    );
}

#[test]
fn provider_fetch_arg_validation() {
    let p = WebToolsProvider::default();
    let call = |args: serde_json::Value| ToolCall {
        name: "web_fetch".into(),
        args,
    };
    // 缺 url
    assert!(p
        .execute(&call(serde_json::json!({})))
        .unwrap_err()
        .starts_with("web_bad_url"));
    // 内网 URL 在执行前被内核拦截（不触网）
    let err = p
        .execute(&call(serde_json::json!({"url": "http://127.0.0.1:1/x"})))
        .unwrap_err();
    assert!(err.starts_with("web_private_host"));
    // file scheme
    let err = p
        .execute(&call(serde_json::json!({"url": "file:///etc/passwd"})))
        .unwrap_err();
    assert!(err.starts_with("web_bad_scheme"));
}

/// fetch summary：untrusted 首行 + 标题/URL；正文完整留给 tool_paging。
#[test]
fn fetch_summary_shape() {
    let mut page = FetchedPage {
        url: "https://example.com/a".into(),
        title: "示例页".into(),
        text: "正文".repeat(100),
        bytes: 0,
    };
    let summary = build_fetch_summary(&page);
    assert!(summary.starts_with(UNTRUSTED_FETCH));
    assert!(summary.contains("「示例页」"));
    assert!(summary.contains("来源 URL：https://example.com/a"));
    assert!(summary.contains(&page.text));
    page.title = String::new();
    page.text = "短正文".into();
    let summary = build_fetch_summary(&page);
    assert!(summary.ends_with("短正文"));
}

fn mem_conn() -> rusqlite::Connection {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    crate::memory::db::init_schema_for_test(&conn).unwrap();
    conn
}

#[test]
fn parse_deepseek_prefers_summary_and_respects_count() {
    let json = r#"{
      "results": [
        {
          "title": "A",
          "url": "https://a.example/",
          "snippet": "短",
          "summary": "长摘要给模型"
        },
        {
          "title": "B",
          "url": "https://b.example/",
          "snippet": "只有短",
          "summary": ""
        },
        {
          "title": "",
          "url": "https://skip.example/",
          "snippet": "无标题丢弃"
        }
      ]
    }"#;
    let hits = parse_deepseek_results(json, 5).unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].snippet, "长摘要给模型");
    assert_eq!(hits[1].snippet, "只有短");
    assert_eq!(parse_deepseek_results(json, 1).unwrap().len(), 1);
    assert!(parse_deepseek_results(r#"{"results":[]}"#, 3)
        .unwrap()
        .is_empty());
}

#[test]
fn deepseek_base_url_and_query_gates() {
    assert_eq!(
        validate_deepseek_base_url("https://api.deepseek.com/").unwrap(),
        DEFAULT_DEEPSEEK_BASE_URL
    );
    assert_eq!(
        validate_deepseek_base_url("http://api.deepseek.com")
            .unwrap_err()
            .code,
        "web_bad_base_url"
    );
    assert_eq!(
        validate_deepseek_base_url("https://api.deepseek.com/v1")
            .unwrap_err()
            .code,
        "web_bad_base_url"
    );
    assert_eq!(
        validate_deepseek_base_url("https://user:pass@api.deepseek.com")
            .unwrap_err()
            .code,
        "web_bad_base_url"
    );
    let long: String = "字".repeat(200);
    assert_eq!(clip_search_query(&long).chars().count(), 128);
}

/// MUST：模型云端 Key 存在也不能当作 Web Search Key。
#[test]
fn deepseek_search_ignores_llm_cloud_entries() {
    let conn = mem_conn();
    crate::memory::db::set_setting(
        &conn,
        "llm_cloud_entries",
        r#"[{"id":"x","apiKey":"sk-model-only-key"}]"#,
    )
    .unwrap();
    crate::memory::db::set_setting(&conn, "tools.web.search_provider", "deepseek").unwrap();
    // 故意不写 tools.web.deepseek.api_key
    let p = WebToolsProvider::from_settings(&conn);
    let err = p
        .execute(&ToolCall {
            name: "web_search".into(),
            args: serde_json::json!({"query": "hello"}),
        })
        .unwrap_err();
    assert!(
        err.starts_with("web_auth:"),
        "must not fall back to model key, got {err}"
    );
}

#[test]
fn from_settings_defaults_to_duckduckgo() {
    let conn = mem_conn();
    // 无 provider 设置 → DDG；执行缺 query 仍走 provider 门（证明已挂载搜索源）
    let p = WebToolsProvider::from_settings(&conn);
    let err = p
        .execute(&ToolCall {
            name: "web_search".into(),
            args: serde_json::json!({}),
        })
        .unwrap_err();
    assert_eq!(err, "web_bad_query: 缺少搜索关键词 query");
}

#[test]
fn search_provider_setting_roundtrip() {
    let conn = mem_conn();
    assert_eq!(crate::webtools::provider::search_provider(&conn), "duckduckgo");
    crate::memory::db::set_setting(&conn, "tools.web.search_provider", "deepseek").unwrap();
    assert_eq!(crate::webtools::provider::search_provider(&conn), "deepseek");
    let p = WebToolsProvider::from_settings(&conn);
    let err = p
        .execute(&ToolCall {
            name: "web_search".into(),
            args: serde_json::json!({"query": "x"}),
        })
        .unwrap_err();
    assert!(err.starts_with("web_auth:"), "deepseek without key → {err}");
}
