//! File tool error type.
use super::caps::{MAX_PDF_FILE_BYTES, MAX_PDF_PAGES};

// ---------------------------------------------------------------- errors

#[derive(Debug, thiserror::Error)]
#[error("{code}: {message}")]
pub struct FileError {
    pub code: &'static str,
    pub message: String,
}

impl FileError {
    pub(crate) fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
    pub fn relative() -> Self {
        Self::new(
            "fs_relative_path",
            "路径必须是绝对路径（先用 fs_search/fs_list 拿到真实路径）",
        )
    }
    pub fn outside() -> Self {
        Self::new("fs_outside_roots", "路径不在授权目录内")
    }
    pub fn root_missing() -> Self {
        Self::new(
            "fs_root_missing",
            "授权目录已不存在，请到工具页移除后重新添加",
        )
    }
    pub fn too_large(limit: usize) -> Self {
        Self::new("fs_too_large", format!("文件超过 {limit} 字节上限"))
    }
    pub fn binary(ext: &str) -> Self {
        Self::new(
            "fs_binary_type",
            format!("不支持读取 .{ext} 这类二进制文件"),
        )
    }
    pub(crate) fn pdf_too_large() -> Self {
        Self::new(
            "fs_pdf_too_large",
            format!("PDF 超过 {MAX_PDF_FILE_BYTES} 字节上限，请拆分或导出文本后再读"),
        )
    }
    pub(crate) fn pdf_too_many_pages(actual: usize) -> Self {
        Self::new(
            "fs_pdf_too_many_pages",
            format!(
                "PDF 超过 {MAX_PDF_PAGES} 页上限（实际 {actual} 页），请缩小范围或导出章节后再读"
            ),
        )
    }
    pub(crate) fn pdf_no_text() -> Self {
        Self::new(
            "fs_pdf_no_text",
            "未检测到文本层（可能是扫描件）；本期不支持 OCR，请导出为文本后再读",
        )
    }
    pub(crate) fn pdf_encrypted() -> Self {
        Self::new("fs_pdf_encrypted", "加密 PDF 暂不支持")
    }
    pub(crate) fn pdf_parse(detail: &str) -> Self {
        Self::new(
            "fs_pdf_parse",
            format!(
                "无法解析该 PDF：{}",
                crate::agent_tools::clip_chars(detail, 120)
            ),
        )
    }
    pub fn not_found() -> Self {
        Self::new(
            "fs_not_found",
            "文件不存在（先用 fs_search/fs_list 确认路径）",
        )
    }
    pub fn exists() -> Self {
        Self::new("fs_exists", "目标已存在，只新建不覆盖")
    }
    pub(crate) fn is_dir(kind: &str) -> Self {
        Self::new(
            "fs_is_dir",
            format!("{kind}是目录；本期只处理文件，不递归目录"),
        )
    }
    pub(crate) fn same_path() -> Self {
        Self::new("fs_same_path", "源路径与目标路径相同")
    }
    pub fn bad_filename(name: &str) -> Self {
        Self::new("fs_bad_filename", format!("非法文件名：{name}"))
    }
    pub fn io(e: std::io::Error) -> Self {
        Self::new("fs_io", e.to_string())
    }
}
