//! 固定 loopback 回调（攻击面：仅 127.0.0.1 + 短时监听 + state 校验）。

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// D5：固定端口范围，减少配置面。
pub const CALLBACK_PORT_START: u16 = 17890;
pub const CALLBACK_PORT_END: u16 = 17899;

pub struct CallbackServer {
    pub port: u16,
    pub redirect_uri: String,
    rx: mpsc::Receiver<CallbackResult>,
}

#[derive(Debug, Clone)]
pub struct CallbackResult {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
}

impl CallbackServer {
    pub fn bind() -> Result<Self, String> {
        let mut last = "oauth_bind".to_string();
        for port in CALLBACK_PORT_START..=CALLBACK_PORT_END {
            match TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], port))) {
                Ok(listener) => {
                    let _ = listener.set_nonblocking(false);
                    let (tx, rx) = mpsc::channel();
                    thread::spawn(move || {
                        if let Ok((stream, _)) = listener.accept() {
                            let _ = handle_conn(stream, tx);
                        }
                    });
                    return Ok(Self {
                        port,
                        redirect_uri: format!("http://127.0.0.1:{port}/mcp/oauth/callback"),
                        rx,
                    });
                }
                Err(e) => last = format!("oauth_bind:{port}:{e}"),
            }
        }
        Err(last)
    }

    pub fn wait(self, timeout: Duration) -> Result<CallbackResult, String> {
        self.rx
            .recv_timeout(timeout)
            .map_err(|_| "oauth_callback_timeout".into())
    }
}

fn handle_conn(mut stream: TcpStream, tx: mpsc::Sender<CallbackResult>) -> Result<(), String> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = [0u8; 4096];
    let n = stream.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]);
    let line = req.lines().next().unwrap_or("");
    // GET /mcp/oauth/callback?code=...&state=... HTTP/1.1
    let path = line.split_whitespace().nth(1).unwrap_or("");
    let result = parse_query(path);
    let body = if result.error.is_some() || result.code.is_none() {
        "<!doctype html><title>登录失败</title><p>授权未完成，可关闭此页回到阿盆。</p>"
    } else {
        "<!doctype html><title>已登录</title><p>授权完成，可关闭此页回到阿盆。</p>"
    };
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = tx.send(result);
    Ok(())
}

pub fn parse_query(path_and_query: &str) -> CallbackResult {
    let q = path_and_query.split_once('?').map(|(_, q)| q).unwrap_or("");
    let mut code = None;
    let mut state = None;
    let mut error = None;
    for part in q.split('&') {
        let mut it = part.splitn(2, '=');
        let k = it.next().unwrap_or("");
        let v = it.next().unwrap_or("");
        let v = urlencoding_decode(v);
        match k {
            "code" => code = Some(v),
            "state" => state = Some(v),
            "error" => error = Some(v),
            _ => {}
        }
    }
    CallbackResult { code, state, error }
}

fn urlencoding_decode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(h), Some(l)) = (from_hex(b[i + 1]), from_hex(b[i + 2])) {
                out.push((h << 4 | l) as char);
                i += 3;
                continue;
            }
        }
        if b[i] == b'+' {
            out.push(' ');
        } else {
            out.push(b[i] as char);
        }
        i += 1;
    }
    out
}

fn from_hex(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_callback_query() {
        let r = parse_query("/mcp/oauth/callback?code=abc%201&state=s1");
        assert_eq!(r.code.as_deref(), Some("abc 1"));
        assert_eq!(r.state.as_deref(), Some("s1"));
    }
}
