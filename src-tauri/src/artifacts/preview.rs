//! 产物只读预览（plan-artifact-preview + plan-md-rich-render M4/M5）。
//! 不走 `fs_read`：那是模型分页管线。路径门与打开相同；密钥类拒绝回正文。

use std::io::Read;
use std::path::Path;

use rusqlite::Connection;
use serde::Serialize;

use super::media::{self, is_image_ext, MAX_IMAGE_BYTES};
use super::resolve_openable;
use crate::filetools::{SENSITIVE_EXTENSIONS, TEXT_EXTENSIONS};

const PREVIEW_CAP: u64 = 64 * 1024;
const HTML_CAP: u64 = 512 * 1024;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ArtifactPreview {
    pub path: String,
    pub name: String,
    pub kind: String,
    pub text: Option<String>,
    pub truncated: bool,
    pub bytes: u64,
    /// 仅 `kind=image` 且 ≤2MiB 时有值。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_url: Option<String>,
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn extension_lower(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

fn is_sensitive(path: &Path) -> bool {
    if file_name(path).starts_with(".env") {
        return true;
    }
    let ext = extension_lower(path);
    SENSITIVE_EXTENSIONS
        .iter()
        .any(|s| s.eq_ignore_ascii_case(&ext))
}

/// 与 `fs_read` 的文本门一致：无扩展名或落在 `TEXT_EXTENSIONS`。
fn is_text(path: &Path) -> bool {
    let ext = extension_lower(path);
    ext.is_empty() || TEXT_EXTENSIONS.iter().any(|s| s.eq_ignore_ascii_case(&ext))
}

fn preview_kind(path: &Path) -> &'static str {
    match extension_lower(path).as_str() {
        "md" | "markdown" => "markdown",
        "html" | "htm" => "html",
        _ => "text",
    }
}

fn is_html(path: &Path) -> bool {
    matches!(extension_lower(path).as_str(), "html" | "htm")
}

pub(crate) fn load_preview(
    app_data: &Path,
    conn: &Connection,
    raw: &str,
) -> Result<ArtifactPreview, String> {
    let resolved = resolve_openable(app_data, conn, raw)?;
    read_resolved(&resolved)
}

fn read_resolved(resolved: &Path) -> Result<ArtifactPreview, String> {
    let meta = match std::fs::metadata(resolved) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err("artifact_not_found:找不到该文件".into());
        }
        Err(e) => return Err(format!("artifact_read:{e}")),
    };
    if meta.is_dir() {
        return Err("artifact_is_dir:这是一个目录".into());
    }
    let name = file_name(resolved);
    let path = resolved.display().to_string();
    let bytes = meta.len();
    if is_sensitive(resolved) {
        return Err("artifact_sensitive:拒绝预览密钥类文件".into());
    }
    if is_image_ext(resolved) {
        if bytes > MAX_IMAGE_BYTES as u64 {
            return Ok(ArtifactPreview {
                path,
                name,
                kind: "unsupported".into(),
                text: None,
                truncated: false,
                bytes,
                data_url: None,
            });
        }
        let raw = std::fs::read(resolved).map_err(|e| format!("artifact_read:{e}"))?;
        let mime = match extension_lower(resolved).as_str() {
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "svg" => "image/svg+xml",
            _ => "image/png",
        };
        let data_url = media::encode_data_url_for_preview(mime, &raw);
        return Ok(ArtifactPreview {
            path,
            name,
            kind: "image".into(),
            text: None,
            truncated: false,
            bytes,
            data_url: Some(data_url),
        });
    }
    if !is_text(resolved) {
        return Ok(ArtifactPreview {
            path,
            name,
            kind: "unsupported".into(),
            text: None,
            truncated: false,
            bytes,
            data_url: None,
        });
    }
    let cap = if is_html(resolved) {
        HTML_CAP
    } else {
        PREVIEW_CAP
    };
    let file = std::fs::File::open(resolved).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            "artifact_not_found:找不到该文件".into()
        } else {
            format!("artifact_read:{e}")
        }
    })?;
    let mut buf = Vec::new();
    file.take(cap)
        .read_to_end(&mut buf)
        .map_err(|e| format!("artifact_read:{e}"))?;
    let text = String::from_utf8_lossy(&buf).into_owned();
    Ok(ArtifactPreview {
        path,
        name,
        kind: preview_kind(resolved).into(),
        text: Some(text),
        truncated: bytes > cap,
        bytes,
        data_url: None,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    struct Scratch {
        dir: PathBuf,
        store: crate::memory::MemoryStore,
    }

    impl Scratch {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(format!(
                "bonsai-art-prev-{}-{}",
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

        fn conn(&self) -> std::sync::MutexGuard<'_, rusqlite::Connection> {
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
    fn workspace_markdown_is_readable() {
        let scratch = Scratch::new();
        let file = scratch.workspace().join("notes").join("hi.md");
        std::fs::write(&file, "# 标题\n\n正文\n").unwrap();
        let conn = scratch.conn();
        let got = load_preview(&scratch.dir, &conn, "notes/hi.md").unwrap();
        assert_eq!(got.kind, "markdown");
        assert_eq!(got.name, "hi.md");
        assert_eq!(got.text.as_deref(), Some("# 标题\n\n正文\n"));
        assert!(!got.truncated);
        assert!(got.path.ends_with("hi.md"));
    }

    #[test]
    fn outside_paths_are_rejected() {
        let scratch = Scratch::new();
        let conn = scratch.conn();
        for raw in ["../secret.md", "/etc/passwd"] {
            let err = load_preview(&scratch.dir, &conn, raw).unwrap_err();
            assert!(err.starts_with("artifact_outside:"), "{raw} → {err}");
        }
    }

    #[test]
    fn sensitive_files_return_no_body() {
        let scratch = Scratch::new();
        let ws = scratch.workspace();
        let secret = "preview-secret-marker";
        std::fs::write(ws.join(".env"), secret).unwrap();
        std::fs::write(ws.join("notes").join("key.pem"), secret).unwrap();
        let conn = scratch.conn();
        for raw in [".env", "notes/key.pem"] {
            let err = load_preview(&scratch.dir, &conn, raw).unwrap_err();
            assert!(err.starts_with("artifact_sensitive:"), "{raw} → {err}");
            assert!(!err.contains(secret), "{err}");
        }
    }

    #[test]
    fn missing_file_is_not_found() {
        let scratch = Scratch::new();
        let conn = scratch.conn();
        let err = load_preview(&scratch.dir, &conn, "notes/missing.md").unwrap_err();
        assert!(err.starts_with("artifact_not_found:"), "{err}");
    }

    #[test]
    fn directory_is_rejected() {
        let scratch = Scratch::new();
        let conn = scratch.conn();
        let err = load_preview(&scratch.dir, &conn, "notes").unwrap_err();
        assert!(err.starts_with("artifact_is_dir:"), "{err}");
    }

    #[test]
    fn large_text_is_truncated() {
        let scratch = Scratch::new();
        let mut body = vec![b'a'; PREVIEW_CAP as usize];
        body.extend_from_slice(b"TAIL");
        std::fs::write(scratch.workspace().join("notes").join("big.txt"), &body).unwrap();
        let conn = scratch.conn();
        let got = load_preview(&scratch.dir, &conn, "notes/big.txt").unwrap();
        assert_eq!(got.kind, "text");
        assert!(got.truncated);
        let text = got.text.unwrap();
        assert_eq!(text.len(), PREVIEW_CAP as usize);
        assert!(!text.contains("TAIL"));
    }

    #[test]
    fn pdf_is_unsupported_png_is_image() {
        let scratch = Scratch::new();
        let ws = scratch.workspace();
        std::fs::write(ws.join("notes").join("a.pdf"), b"%PDF-1.4").unwrap();
        // 1x1 png
        use base64::Engine;
        let b64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
        let png = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .unwrap();
        std::fs::write(ws.join("notes").join("a.png"), &png).unwrap();
        let conn = scratch.conn();
        let pdf = load_preview(&scratch.dir, &conn, "notes/a.pdf").unwrap();
        assert_eq!(pdf.kind, "unsupported");
        assert!(pdf.text.is_none());
        let img = load_preview(&scratch.dir, &conn, "notes/a.png").unwrap();
        assert_eq!(img.kind, "image");
        assert!(img
            .data_url
            .as_deref()
            .unwrap_or("")
            .starts_with("data:image/png;base64,"));
    }

    #[test]
    fn html_preview_kind() {
        let scratch = Scratch::new();
        std::fs::write(
            scratch.workspace().join("notes").join("a.html"),
            "<p>hi</p>",
        )
        .unwrap();
        let conn = scratch.conn();
        let got = load_preview(&scratch.dir, &conn, "notes/a.html").unwrap();
        assert_eq!(got.kind, "html");
        assert_eq!(got.text.as_deref(), Some("<p>hi</p>"));
    }
}
