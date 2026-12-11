//! 产物另存（plan-html-preview M3）。
//! 路径复制走 `resolve_openable`；围栏正文另存有大小 / 扩展名白名单。
//! 系统对话框用 `rfd`，对齐 `portability_export`。

use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::Serialize;

use super::resolve_openable;
use crate::filetools::SENSITIVE_EXTENSIONS;

pub const MAX_COPY_BYTES: u64 = 32 * 1024 * 1024;
pub const MAX_TEXT_BYTES: usize = 512 * 1024;

const TEXT_SAVE_EXTS: &[&str] = &["html", "htm"];

#[derive(Debug, Serialize)]
pub struct ArtifactSaveResult {
    pub path: String,
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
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

/// 校验可另存源路径（不含对话框）。
pub(crate) fn resolve_save_as_source(
    app_data: &Path,
    conn: &Connection,
    raw: &str,
) -> Result<PathBuf, String> {
    let resolved = resolve_openable(app_data, conn, raw)?;
    let meta = match std::fs::metadata(&resolved) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err("artifact_not_found:找不到该文件".into());
        }
        Err(e) => return Err(format!("artifact_read:{e}")),
    };
    if meta.is_dir() {
        return Err("artifact_is_dir:这是一个目录".into());
    }
    if is_sensitive(&resolved) {
        return Err("artifact_sensitive:拒绝另存密钥类文件".into());
    }
    if meta.len() > MAX_COPY_BYTES {
        return Err("artifact_too_large:文件过大，无法另存".into());
    }
    Ok(resolved)
}

pub(crate) fn copy_file_to(src: &Path, dest: &Path) -> Result<(), String> {
    if src == dest {
        return Ok(());
    }
    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| format!("artifact_save_failed:{e}"))?;
        }
    }
    std::fs::copy(src, dest).map_err(|e| format!("artifact_save_failed:{e}"))?;
    Ok(())
}

/// 规范化建议文件名；强制落在 html/htm 白名单。
pub(crate) fn sanitize_save_text_name(suggested: Option<&str>) -> Result<String, String> {
    let raw = suggested.map(str::trim).filter(|s| !s.is_empty()).unwrap_or("preview.html");
    let base = Path::new(raw)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "preview.html".into());
    if base.is_empty() || base == "." || base == ".." {
        return Err("artifact_bad_name:文件名无效".into());
    }
    if base.starts_with(".env") {
        return Err("artifact_sensitive:拒绝另存密钥类文件".into());
    }
    let path = Path::new(&base);
    let mut name = base.clone();
    let ext = extension_lower(path);
    if ext.is_empty() {
        name = format!("{name}.html");
    } else if !TEXT_SAVE_EXTS.iter().any(|s| s.eq_ignore_ascii_case(&ext)) {
        return Err("artifact_bad_name:只支持保存为 html".into());
    }
    Ok(name)
}

pub(crate) fn validate_save_text(content: &str) -> Result<(), String> {
    if content.is_empty() {
        return Err("artifact_text_empty:没有可保存的内容".into());
    }
    if content.len() > MAX_TEXT_BYTES {
        return Err("artifact_text_too_large:内容超过 512KB".into());
    }
    Ok(())
}

pub(crate) fn write_text_to(dest: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| format!("artifact_save_failed:{e}"))?;
        }
    }
    std::fs::write(dest, content.as_bytes()).map_err(|e| format!("artifact_save_failed:{e}"))?;
    Ok(())
}

fn dialog_for_ext(ext: &str, file_name: &str) -> rfd::AsyncFileDialog {
    let mut dlg = rfd::AsyncFileDialog::new().set_file_name(file_name);
    match ext {
        "html" | "htm" => {
            dlg = dlg.add_filter("HTML", &["html", "htm"]);
        }
        "md" | "markdown" => {
            dlg = dlg.add_filter("Markdown", &["md", "markdown"]);
        }
        "txt" => {
            dlg = dlg.add_filter("Text", &["txt"]);
        }
        _ => {}
    }
    dlg
}

/// 源路径已校验；对话框期间不持 DB 锁。
pub(crate) async fn save_as_resolved(src: PathBuf) -> Result<ArtifactSaveResult, String> {
    let name = file_name(&src);
    let ext = extension_lower(&src);
    let picked = dialog_for_ext(&ext, &name)
        .save_file()
        .await
        .ok_or_else(|| "artifact_save_canceled".to_string())?;
    let dest = picked.path().to_path_buf();
    copy_file_to(&src, &dest)?;
    Ok(ArtifactSaveResult {
        path: dest.display().to_string(),
    })
}

pub(crate) async fn save_text_with_dialog(
    content: String,
    suggested_name: Option<String>,
) -> Result<ArtifactSaveResult, String> {
    validate_save_text(&content)?;
    let name = sanitize_save_text_name(suggested_name.as_deref())?;
    let ext = extension_lower(Path::new(&name));
    let picked = dialog_for_ext(&ext, &name)
        .save_file()
        .await
        .ok_or_else(|| "artifact_save_canceled".to_string())?;
    let dest = picked.path().to_path_buf();
    write_text_to(&dest, &content)?;
    Ok(ArtifactSaveResult {
        path: dest.display().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn scratch_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "bonsai-art-save-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn sanitize_name_defaults_and_rejects_bad_ext() {
        assert_eq!(sanitize_save_text_name(None).unwrap(), "preview.html");
        assert_eq!(
            sanitize_save_text_name(Some("notes/card")).unwrap(),
            "card.html"
        );
        assert_eq!(sanitize_save_text_name(Some("x.HTM")).unwrap(), "x.HTM");
        assert!(sanitize_save_text_name(Some("x.exe"))
            .unwrap_err()
            .starts_with("artifact_bad_name:"));
        assert!(sanitize_save_text_name(Some(".env"))
            .unwrap_err()
            .starts_with("artifact_sensitive:"));
    }

    #[test]
    fn validate_text_size() {
        assert!(validate_save_text("hi").is_ok());
        assert!(validate_save_text("")
            .unwrap_err()
            .starts_with("artifact_text_empty:"));
        let big = "a".repeat(MAX_TEXT_BYTES + 1);
        assert!(validate_save_text(&big)
            .unwrap_err()
            .starts_with("artifact_text_too_large:"));
    }

    #[test]
    fn copy_and_write_roundtrip() {
        let dir = scratch_dir("io");
        let src = dir.join("a.html");
        let dest = dir.join("out").join("b.html");
        std::fs::write(&src, b"<p>hi</p>").unwrap();
        copy_file_to(&src, &dest).unwrap();
        assert_eq!(std::fs::read_to_string(&dest).unwrap(), "<p>hi</p>");
        write_text_to(&dir.join("c.html"), "<p>x</p>").unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("c.html")).unwrap(),
            "<p>x</p>"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_as_rejects_sensitive_and_outside() {
        let dir = scratch_dir("gate");
        let (ws, _) = crate::filetools::ensure_app_dirs(&dir).unwrap();
        let store = crate::memory::MemoryStore::open(&dir.join("t.sqlite3")).unwrap();
        let conn = store.write_guard().unwrap();
        let secret = ws.join(".env");
        let mut f = std::fs::File::create(&secret).unwrap();
        writeln!(f, "KEY=1").unwrap();
        let err = resolve_save_as_source(&dir, &conn, ".env").unwrap_err();
        assert!(err.starts_with("artifact_sensitive:"), "{err}");
        assert!(resolve_save_as_source(&dir, &conn, "/etc/passwd")
            .unwrap_err()
            .starts_with("artifact_outside:"));
        let ok_path = ws.join("n.html");
        std::fs::write(&ok_path, b"<p>ok</p>").unwrap();
        let resolved = resolve_save_as_source(&dir, &conn, "n.html").unwrap();
        assert_eq!(resolved, ok_path.canonicalize().unwrap());
        drop(conn);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
