//! 本地 / 远程图片 → data URL（plan-md-rich-render M4）。
//! 路径门与产物打开同源；远程走 webtools::validate_url，禁私网。

use std::io::Read;
use std::path::Path;
use std::time::Duration;

use base64::Engine;
use rusqlite::Connection;

use super::resolve_openable;
use crate::webtools::validate_url;

pub const MAX_IMAGE_BYTES: usize = 2 * 1024 * 1024;
const MAX_REDIRECT_HOPS: u8 = 3;
const FETCH_TIMEOUT: Duration = Duration::from_secs(10);
const USER_AGENT: &str = "bonsai-media/0.2";

const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "svg"];

pub fn is_image_ext(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| {
            IMAGE_EXTENSIONS
                .iter()
                .any(|x| x.eq_ignore_ascii_case(e))
        })
        .unwrap_or(false)
}

fn mime_for_ext(ext: &str) -> &'static str {
    match ext.to_lowercase().as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        _ => "image/png",
    }
}

fn ext_lower(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

pub(crate) fn encode_data_url_for_preview(mime: &str, bytes: &[u8]) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    format!("data:{mime};base64,{b64}")
}

fn encode_data_url(mime: &str, bytes: &[u8]) -> String {
    encode_data_url_for_preview(mime, bytes)
}

/// 本地已授权路径 → data URL。
pub fn media_data_url(
    app_data: &Path,
    conn: &Connection,
    path: &str,
) -> Result<String, String> {
    let resolved = resolve_openable(app_data, conn, path)?;
    if !is_image_ext(&resolved) {
        return Err("media_unsupported:不支持的图片类型".into());
    }
    let meta = std::fs::metadata(&resolved).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            "artifact_not_found:找不到该文件".to_string()
        } else {
            format!("artifact_read:{e}")
        }
    })?;
    if meta.len() > MAX_IMAGE_BYTES as u64 {
        return Err("media_too_large:图片超过 2MB".into());
    }
    let bytes = std::fs::read(&resolved).map_err(|e| format!("artifact_read:{e}"))?;
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err("media_too_large:图片超过 2MB".into());
    }
    let mime = mime_for_ext(&ext_lower(&resolved));
    Ok(encode_data_url(mime, &bytes))
}

fn looks_like_image(bytes: &[u8], mime: &str) -> bool {
    if mime.starts_with("image/") {
        return true;
    }
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        return true;
    }
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return true;
    }
    if bytes.starts_with(b"GIF8") {
        return true;
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return true;
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(64)]).to_lowercase();
    head.contains("<svg")
}

/// 远程 URL → data URL；私网 / 非图拒绝。
pub fn media_fetch_url(raw: &str) -> Result<String, String> {
    let mut url = validate_url(raw).map_err(|e| {
        let msg = e.to_string();
        if msg.contains("私网") || msg.contains("localhost") || msg.contains("环回") {
            format!("media_blocked:{msg}")
        } else {
            format!("media_fetch_failed:{msg}")
        }
    })?;

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(FETCH_TIMEOUT)
        .timeout(FETCH_TIMEOUT)
        .redirects(0)
        .user_agent(USER_AGENT)
        .build();

    let mut hops = 0u8;
    loop {
        let resp = match agent.get(url.as_str()).call() {
            Ok(r) => r,
            Err(ureq::Error::Status(code, resp)) if (300..400).contains(&code) => {
                let loc = resp
                    .header("location")
                    .ok_or_else(|| "media_fetch_failed:重定向缺少 Location".to_string())?
                    .to_string();
                let next = url
                    .join(&loc)
                    .map_err(|e| format!("media_fetch_failed:坏重定向（{e}）"))?;
                hops += 1;
                if hops > MAX_REDIRECT_HOPS {
                    return Err("media_fetch_failed:重定向过多".into());
                }
                url = validate_url(next.as_str()).map_err(|e| {
                    format!("media_blocked:{}", e)
                })?;
                continue;
            }
            Err(e) => {
                return Err(format!("media_fetch_failed:{e}"));
            }
        };

        let ct = resp
            .header("content-type")
            .unwrap_or("")
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_lowercase();

        if let Some(len) = resp
            .header("content-length")
            .and_then(|v| v.trim().parse::<u64>().ok())
        {
            if len > MAX_IMAGE_BYTES as u64 {
                return Err("media_too_large:图片超过 2MB".into());
            }
        }

        let mut reader = resp.into_reader().take((MAX_IMAGE_BYTES + 1) as u64);
        let mut buf = Vec::new();
        reader
            .read_to_end(&mut buf)
            .map_err(|e| format!("media_fetch_failed:读取中断（{e}）"))?;
        if buf.len() > MAX_IMAGE_BYTES {
            return Err("media_too_large:图片超过 2MB".into());
        }
        if buf.is_empty() {
            return Err("media_fetch_failed:空响应".into());
        }
        if !looks_like_image(&buf, &ct) {
            return Err("media_unsupported:响应不是图片".into());
        }
        let mime = if ct.starts_with("image/") {
            ct
        } else if buf.starts_with(&[0xff, 0xd8, 0xff]) {
            "image/jpeg".into()
        } else if buf.starts_with(b"GIF8") {
            "image/gif".into()
        } else if buf.len() >= 12 && &buf[8..12] == b"WEBP" {
            "image/webp".into()
        } else if String::from_utf8_lossy(&buf[..buf.len().min(64)])
            .to_lowercase()
            .contains("<svg")
        {
            "image/svg+xml".into()
        } else {
            "image/png".into()
        };
        return Ok(encode_data_url(&mime, &buf));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct Scratch {
        dir: PathBuf,
        store: crate::memory::MemoryStore,
    }

    impl Scratch {
        fn new(tag: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "bonsai-media-{}-{}-{}",
                tag,
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            std::fs::create_dir_all(&dir).unwrap();
            let store = crate::memory::MemoryStore::open(&dir.join("t.sqlite3")).unwrap();
            let _ = crate::filetools::ensure_app_dirs(&dir).unwrap();
            Self { dir, store }
        }

        fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
            self.store.write_guard().unwrap()
        }

        fn workspace(&self) -> PathBuf {
            crate::filetools::workspace_dir(&self.dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn local_png_becomes_data_url() {
        let scratch = Scratch::new("png");
        let b64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .unwrap();
        let path = scratch.workspace().join("notes").join("dot.png");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &bytes).unwrap();
        let conn = scratch.conn();
        let url = media_data_url(&scratch.dir, &conn, "notes/dot.png").unwrap();
        assert!(url.starts_with("data:image/png;base64,"));
    }

    #[test]
    fn rejects_private_remote() {
        let err = media_fetch_url("http://127.0.0.1/x.png").unwrap_err();
        assert!(err.starts_with("media_blocked:"), "{err}");
        let err = media_fetch_url("http://192.168.1.1/a.png").unwrap_err();
        assert!(err.starts_with("media_blocked:"), "{err}");
    }

    #[test]
    fn rejects_non_image_ext() {
        let scratch = Scratch::new("txt");
        let path = scratch.workspace().join("notes").join("a.txt");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"hi").unwrap();
        let conn = scratch.conn();
        let err = media_data_url(&scratch.dir, &conn, "notes/a.txt").unwrap_err();
        assert!(err.starts_with("media_unsupported:"), "{err}");
    }
}
