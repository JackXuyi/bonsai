//! MCP 工具图片落盘与读取（plan-mcp-parity M2）。
//! 路径权威在 `mcp_images/`（app_data 下）；命令只接受相对文件名，防路径穿越。

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::agent_tools::ToolImageRef;

/// 单张上限 2MB（解码后字节）。
pub const MAX_IMAGE_BYTES: usize = 2 * 1024 * 1024;

static IMAGE_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn set_image_dir(dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let _ = IMAGE_DIR.set(dir);
}

pub fn image_dir() -> PathBuf {
    IMAGE_DIR
        .get()
        .cloned()
        .unwrap_or_else(|| std::env::temp_dir().join("bonsai-mcp-images"))
}

fn ext_for_mime(mime: &str) -> &'static str {
    match mime {
        "image/jpeg" | "image/jpg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/svg+xml" => "svg",
        _ => "png",
    }
}

fn mime_for_ext(ext: &str) -> &'static str {
    match ext {
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        _ => "image/png",
    }
}

/// 把 base64 图片写入 `mcp_images/`，返回相对引用；超限或坏数据返回 None。
pub fn persist_image(b64: &str, mime: &str, remote: bool) -> Option<ToolImageRef> {
    use base64::Engine;
    let raw = base64::engine::general_purpose::STANDARD
        .decode(b64.trim())
        .or_else(|_| base64::engine::general_purpose::STANDARD_NO_PAD.decode(b64.trim()))
        .ok()?;
    if raw.is_empty() || raw.len() > MAX_IMAGE_BYTES {
        return None;
    }
    let dir = image_dir();
    let _ = std::fs::create_dir_all(&dir);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let ext = ext_for_mime(mime);
    let name = format!("{nanos:x}.{ext}");
    let path = dir.join(&name);
    std::fs::write(&path, &raw).ok()?;
    Some(ToolImageRef {
        mime: if mime.trim().is_empty() {
            mime_for_ext(ext).into()
        } else {
            mime.to_string()
        },
        rel_path: name,
        remote,
    })
}

fn resolve_rel(rel: &str) -> Result<PathBuf, String> {
    let rel = rel.trim();
    if rel.is_empty() || rel.contains("..") || rel.contains('/') || rel.contains('\\') {
        return Err("bad_image_path".into());
    }
    let path = image_dir().join(rel);
    if !path.starts_with(image_dir()) {
        return Err("bad_image_path".into());
    }
    if !path.is_file() {
        return Err("image_not_found".into());
    }
    Ok(path)
}

/// 返回 `data:{mime};base64,...` 供气泡预览（不下发绝对路径）。
#[tauri::command]
pub fn mcp_tool_image_data_url(rel_path: String) -> Result<String, String> {
    use base64::Engine;
    let path = resolve_rel(&rel_path)?;
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err("image_too_large".into());
    }
    let ext = Path::new(&rel_path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png");
    let mime = mime_for_ext(ext);
    let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Ok(format!("data:{mime};base64,{b64}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persist_and_read_roundtrip() {
        let dir = std::env::temp_dir().join(format!(
            "bonsai-mcp-img-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        set_image_dir(dir.clone());
        // 1x1 png
        let b64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
        let refer = persist_image(b64, "image/png", false).expect("persist");
        assert!(refer.rel_path.ends_with(".png"));
        let url = mcp_tool_image_data_url(refer.rel_path.clone()).unwrap();
        assert!(url.starts_with("data:image/png;base64,"));
        assert!(mcp_tool_image_data_url("../etc/passwd".into()).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
