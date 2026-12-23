//! 假 OAuth AS：PKCE 校验 + 授权码兑换 + refresh。

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use sha2::{Digest, Sha256};

use super::pkce;
use super::store::{self, access_valid, now_unix};
use super::token::{self, ExchangeRequest, RefreshRequest};

struct FakeAs {
    port: u16,
    /// expected code_challenge
    challenge: Arc<Mutex<Option<String>>>,
    codes: Arc<Mutex<Vec<(String, String)>>>, // code -> verifier? we store challenge
}

impl FakeAs {
    fn spawn() -> Self {
        let listener = TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0))).unwrap();
        let port = listener.local_addr().unwrap().port();
        let challenge = Arc::new(Mutex::new(None));
        let codes = Arc::new(Mutex::new(Vec::new()));
        let challenge_t = challenge.clone();
        let codes_t = codes.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let _ = handle(stream, &challenge_t, &codes_t);
            }
        });
        thread::sleep(Duration::from_millis(50));
        Self {
            port,
            challenge,
            codes,
        }
    }

    fn token_url(&self) -> String {
        format!("http://127.0.0.1:{}/token", self.port)
    }
}

fn handle(
    mut stream: std::net::TcpStream,
    challenge: &Arc<Mutex<Option<String>>>,
    codes: &Arc<Mutex<Vec<(String, String)>>>,
) -> Result<(), ()> {
    let req = read_request(&mut stream);
    let first = req.lines().next().unwrap_or("");
    if first.starts_with("POST /token") {
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
        let form = parse_form(body);
        let grant = form.get("grant_type").map(String::as_str).unwrap_or("");
        let json = if grant == "authorization_code" {
            let code = form.get("code").cloned().unwrap_or_default();
            let verifier = form.get("code_verifier").cloned().unwrap_or_default();
            let mut hasher = Sha256::new();
            hasher.update(verifier.as_bytes());
            let calc = URL_SAFE_NO_PAD.encode(hasher.finalize());
            let expect = challenge.lock().unwrap().clone().unwrap_or_default();
            let known = codes.lock().unwrap().iter().any(|(c, _)| c == &code);
            if calc != expect || !known {
                http_json(&mut stream, 400, r#"{"error":"invalid_grant"}"#);
                return Ok(());
            }
            http_json(
                &mut stream,
                200,
                r#"{"access_token":"at-1","refresh_token":"rt-1","token_type":"Bearer","expires_in":3600,"scope":"mcp"}"#,
            );
        } else if grant == "refresh_token" {
            let rt = form.get("refresh_token").cloned().unwrap_or_default();
            if rt != "rt-1" {
                http_json(&mut stream, 400, r#"{"error":"invalid_grant"}"#);
                return Ok(());
            }
            http_json(
                &mut stream,
                200,
                r#"{"access_token":"at-2","token_type":"Bearer","expires_in":3600}"#,
            );
        } else {
            http_json(&mut stream, 400, r#"{"error":"unsupported"}"#);
        };
        let _ = json;
        return Ok(());
    }
    http_json(&mut stream, 404, r#"{"error":"not_found"}"#);
    Ok(())
}

/// 读到完整的 header + Content-Length body 再交给解析。
/// 单次 `read` 在 Linux 上可能只拿到 header（或半个 body），会误报 invalid_grant。
fn read_request(stream: &mut std::net::TcpStream) -> String {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let n = stream.read(&mut chunk).unwrap_or(0);
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        let Some(head_end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else {
            continue;
        };
        let head = String::from_utf8_lossy(&buf[..head_end]);
        let content_len = head
            .lines()
            .find_map(|l| {
                let (k, v) = l.split_once(':')?;
                if k.eq_ignore_ascii_case("content-length") {
                    v.trim().parse::<usize>().ok()
                } else {
                    None
                }
            })
            .unwrap_or(0);
        if buf.len() >= head_end + 4 + content_len {
            break;
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn http_json(stream: &mut std::net::TcpStream, status: u16, body: &str) {
    let reason = if status == 200 { "OK" } else { "ERR" };
    let resp = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
}

fn parse_form(body: &str) -> std::collections::HashMap<String, String> {
    let mut m = std::collections::HashMap::new();
    for part in body.split('&') {
        if let Some((k, v)) = part.split_once('=') {
            m.insert(
                k.to_string(),
                url::form_urlencoded::parse(v.as_bytes())
                    .map(|(_, v)| v.into_owned())
                    .next()
                    .unwrap_or_else(|| v.to_string()),
            );
            // simpler: percent-decode via form_urlencoded on whole body
        }
    }
    // Prefer proper decode of whole body:
    m.clear();
    for (k, v) in url::form_urlencoded::parse(body.as_bytes()) {
        m.insert(k.into_owned(), v.into_owned());
    }
    m
}

#[test]
fn pkce_exchange_and_refresh_against_fake_as() {
    let asrv = FakeAs::spawn();
    let pair = pkce::generate_pkce().unwrap();
    *asrv.challenge.lock().unwrap() = Some(pair.challenge.clone());
    let code = "test-code-1";
    asrv.codes
        .lock()
        .unwrap()
        .push((code.into(), pair.verifier.clone()));

    let secrets = token::exchange_code(ExchangeRequest {
        token_endpoint: &asrv.token_url(),
        code,
        redirect_uri: "http://127.0.0.1:17890/mcp/oauth/callback",
        client_id: "client",
        client_secret: None,
        code_verifier: &pair.verifier,
        resource: None,
    })
    .expect("exchange");
    assert_eq!(secrets.access_token.as_deref(), Some("at-1"));
    assert_eq!(secrets.refresh_token.as_deref(), Some("rt-1"));
    assert!(access_valid(&secrets, now_unix()));

    let refreshed = token::refresh_token(RefreshRequest {
        token_endpoint: &asrv.token_url(),
        refresh_token: "rt-1",
        client_id: "client",
        client_secret: None,
        resource: None,
    })
    .expect("refresh");
    assert_eq!(refreshed.access_token.as_deref(), Some("at-2"));
    assert_eq!(refreshed.refresh_token.as_deref(), Some("rt-1"));

    let dir = std::env::temp_dir().join(format!("bonsai_oauth_flow_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    store::save(&dir, "s1", &secrets).unwrap();
    assert_eq!(store::load(&dir, "s1").access_token.as_deref(), Some("at-1"));
    store::clear(&dir, "s1").unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}
