//! fs_read / search / list / outline / PDF text layer.
use std::path::{Path, PathBuf};

use crate::agent_tools::ToolOutput;

use super::caps::*;
use super::error::FileError;
use super::path::resolve_in_roots;

// ---------------------------------------------------------------- read helpers

fn text_extension(path: &Path) -> Result<(), FileError> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    if name.starts_with(".env") {
        return Err(FileError::new(
            "fs_sensitive",
            "拒绝读取密钥/环境变量类文件",
        ));
    }
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if SENSITIVE_EXTENSIONS
        .iter()
        .any(|s| s.eq_ignore_ascii_case(&ext))
    {
        return Err(FileError::new("fs_sensitive", "拒绝读取密钥类文件"));
    }
    if ext.is_empty() || TEXT_EXTENSIONS.iter().any(|s| s.eq_ignore_ascii_case(&ext)) {
        return Ok(());
    }
    Err(FileError::binary(&ext))
}

fn path_is_pdf(path: &Path) -> bool {
    path.extension()
        .map(|e| e.eq_ignore_ascii_case("pdf"))
        .unwrap_or(false)
}

/// 按页抽取结果：`text` 为页间 `\n\n` 拼接后的总串（offset 按字符计）。
struct PdfText {
    text: String,
    pages: Vec<String>,
}

fn classify_pdf_error(err: pdf_extract::OutputError) -> FileError {
    let msg = err.to_string();
    let lower = msg.to_ascii_lowercase();
    if lower.contains("password") || lower.contains("encrypt") || lower.contains("decryption") {
        return FileError::pdf_encrypted();
    }
    FileError::pdf_parse(&msg)
}

/// PDF → 纯文本（plan-pdf-read）。调用方已做体积闸门；此处做页数 / 空文本 / 解析错误。
fn extract_pdf_text(bytes: &[u8]) -> Result<PdfText, FileError> {
    let pages = pdf_extract::extract_text_from_mem_by_pages(bytes).map_err(classify_pdf_error)?;
    if pages.len() > MAX_PDF_PAGES {
        return Err(FileError::pdf_too_many_pages(pages.len()));
    }
    let text = pages.join("\n\n");
    if text.trim().is_empty() {
        return Err(FileError::pdf_no_text());
    }
    Ok(PdfText { text, pages })
}

fn pdf_page_outline(pages: &[String]) -> Vec<String> {
    pages
        .iter()
        .enumerate()
        .take(OUTLINE_MAX_ITEMS)
        .map(|(i, page)| {
            let preview = page
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .unwrap_or("(空白页)");
            let clipped = crate::agent_tools::clip_chars(preview, PDF_OUTLINE_PREVIEW_CHARS);
            format!("- 第 {} 页：{clipped}", i + 1)
        })
        .collect()
}

/// 授权目录 + 一层子目录，最多 MAX_SCAN_FILES 个文件（fs_search 用）。
/// `dir` 为空 = 逐个 root 展开。文件总量超出即截断（fs_not_found 不会发生，
/// 因为 dir 都是 resolve 过的）。
fn one_level(dir: PathBuf) -> Result<(Vec<PathBuf>, Vec<PathBuf>), FileError> {
    let mut dirs = Vec::new();
    let mut files = Vec::new();
    if dir.as_os_str().is_empty() {
        return Ok((dirs, files)); // caller fills per-root
    }
    let entries = std::fs::read_dir(&dir).map_err(FileError::io)?;
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            dirs.push(p);
        } else {
            files.push(p);
        }
    }
    Ok((dirs, files))
}

#[derive(serde::Serialize)]
struct SearchHit {
    path: String,
    matched: &'static str,
    snippet: String,
    size: u64,
}

pub(crate) fn fs_search(roots: &[PathBuf], args: &serde_json::Value) -> Result<ToolOutput, FileError> {
    let query = args
        .get("query")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .ok_or_else(|| FileError::new("fs_bad_query", "缺少搜索关键词 query"))?
        .to_lowercase();
    let scope_arg = args.get("path").and_then(|v| v.as_str());
    let (dirs, mut files) = match scope_arg {
        Some(p) => {
            let (_, resolved) = resolve_in_roots(roots, p)?;
            one_level(resolved)?
        }
        None => {
            let (mut dirs, mut files) = (Vec::new(), Vec::new());
            for root in roots {
                let (d, f) = one_level(root.clone())?;
                dirs.extend(d);
                files.extend(f);
            }
            (dirs, files)
        }
    };
    // 一层子目录：把子目录里的文件也纳入（仍受总量截断）。
    for d in dirs {
        if files.len() >= MAX_SCAN_FILES {
            break;
        }
        let (_, sub) = one_level(d)?;
        files.extend(sub);
    }
    files.truncate(MAX_SCAN_FILES);

    let mut hits: Vec<SearchHit> = Vec::new();
    for f in files {
        if hits.len() >= MAX_SEARCH_HITS {
            break;
        }
        let Ok(meta) = std::fs::metadata(&f) else {
            continue;
        };
        let size = meta.len();
        let name = f
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if name.to_lowercase().contains(&query) {
            hits.push(SearchHit {
                path: f.display().to_string(),
                matched: "name",
                snippet: name,
                size,
            });
            continue;
        }
        if size > MAX_SCAN_FILE_BYTES || text_extension(&f).is_err() {
            continue;
        }
        let Ok(content) = std::fs::read(&f) else {
            continue;
        };
        let text = String::from_utf8_lossy(&content).to_lowercase();
        if let Some(line) = text.lines().find(|l| l.contains(&query)) {
            let snippet: String = line.chars().take(100).collect();
            hits.push(SearchHit {
                path: f.display().to_string(),
                matched: "content",
                snippet,
                size,
            });
        }
    }
    if hits.is_empty() {
        return Ok(ToolOutput {
            summary: format!(
                "未找到含「{query}」的文件（扫描上限 {MAX_SCAN_FILES} 个，一层子目录）"
            ),
            full: serde_json::to_string_pretty(&hits).unwrap_or_default(),
        });
    }
    let mut summary = format!("{} 处命中：", hits.len());
    for h in hits.iter().take(5) {
        let fname = Path::new(&h.path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| h.path.clone());
        summary.push_str(&format!(" {}({})", fname, h.matched));
    }
    if hits.len() > 5 {
        summary.push_str(&format!(" 等 {} 处", hits.len()));
    }
    Ok(ToolOutput {
        summary: crate::agent_tools::clip_chars(&summary, LIST_SUMMARY_CHARS),
        full: serde_json::to_string_pretty(&hits).unwrap_or_default(),
    })
}

#[derive(serde::Serialize)]
struct ListEntry {
    name: String,
    kind: &'static str,
    size: u64,
    modified: String,
}

pub(crate) fn fs_list(roots: &[PathBuf], args: &serde_json::Value) -> Result<ToolOutput, FileError> {
    let scope_arg = args.get("path").and_then(|v| v.as_str());
    let entries: Vec<ListEntry> = match scope_arg {
        Some(p) => {
            let (_, resolved) = resolve_in_roots(roots, p)?;
            dir_entries(&resolved)?
        }
        None => roots
            .iter()
            .map(|r| ListEntry {
                name: r.display().to_string(),
                kind: "dir",
                size: 0,
                modified: String::new(),
            })
            .collect(),
    };
    if entries.is_empty() {
        return Ok(ToolOutput {
            summary: "目录为空".into(),
            full: "[]".into(),
        });
    }
    let mut summary = format!("共 {} 项：", entries.len());
    for e in entries.iter().take(8) {
        summary.push_str(&format!(" {}({})", e.name, e.kind));
    }
    if entries.len() > 8 {
        summary.push_str(&format!(" 等 {} 项", entries.len()));
    }
    Ok(ToolOutput {
        summary: crate::agent_tools::clip_chars(&summary, LIST_SUMMARY_CHARS),
        full: serde_json::to_string_pretty(&entries).unwrap_or_default(),
    })
}

fn dir_entries(dir: &Path) -> Result<Vec<ListEntry>, FileError> {
    let entries = std::fs::read_dir(dir).map_err(FileError::io)?;
    let mut out = Vec::new();
    for e in entries.flatten() {
        let Ok(meta) = e.metadata() else { continue };
        let modified = meta
            .modified()
            .ok()
            .map(|t| {
                chrono::DateTime::<chrono::Local>::from(t)
                    .format("%Y-%m-%d %H:%M")
                    .to_string()
            })
            .unwrap_or_default();
        out.push(ListEntry {
            name: e.file_name().to_string_lossy().to_string(),
            kind: if meta.is_dir() { "dir" } else { "file" },
            size: if meta.is_dir() { 0 } else { meta.len() },
            modified,
        });
    }
    out.sort_by(|a, b| a.kind.cmp(b.kind).then(a.name.cmp(&b.name)));
    Ok(out)
}

/// markdown 标题行提取（`#`–`######` 后跟空白）。代码块里的 `#` 注释可能
/// 混入，属可接受噪音——大纲只帮模型定位结构，不替代分段正文。
fn extract_outline(content: &str) -> Vec<String> {
    content
        .lines()
        .filter(|l| {
            let t = l.trim_start();
            let hashes = t.chars().take_while(|c| *c == '#').count();
            (1..=6).contains(&hashes) && t.chars().nth(hashes).is_some_and(|c| c.is_whitespace())
        })
        .take(OUTLINE_MAX_ITEMS)
        .map(|l| crate::agent_tools::clip_chars(&format!("- {l}"), OUTLINE_ITEM_CHARS))
        .collect()
}

/// fs_read 的分段读语义（plan §7 开放问题 2 落地；PDF：plan-pdf-read/v1）：
/// - 短文件（≤4000 字符）：整读直给，无分段脚手架（行为同旧版）；
/// - 长文件首读：全文大纲（markdown 标题，或 PDF 按页粗大纲）+ 头段 + 续读提示；
/// - 带 offset 读：返回指定段，末尾标注「未读完（含下一段 offset）」或「已到末尾」；
/// - offset 按**字符**计（不是字节），CJK 内容切分安全；
/// - `.pdf`：文本层抽取后走同一分段管线；其它二进制仍拒绝。
pub(crate) fn fs_read(
    roots: &[PathBuf],
    cloud_read: bool,
    args: &serde_json::Value,
) -> Result<ToolOutput, FileError> {
    let path = args
        .get("path")
        .and_then(|v| v.as_str())
        .filter(|p| !p.is_empty())
        .ok_or_else(|| FileError::new("fs_bad_path", "缺少要读取的文件路径 path"))?;
    let (_, resolved) = resolve_in_roots(roots, path)?;
    let meta = std::fs::metadata(&resolved).map_err(|_| FileError::not_found())?;
    if meta.is_dir() {
        return Err(FileError::new("fs_is_dir", "这是一个目录，用 fs_list 查看"));
    }

    let is_pdf = path_is_pdf(&resolved);
    if is_pdf {
        if meta.len() > MAX_PDF_FILE_BYTES {
            return Err(FileError::pdf_too_large());
        }
    } else if meta.len() > MAX_READ_BYTES {
        return Err(FileError::too_large(MAX_READ_BYTES as usize));
    } else {
        text_extension(&resolved)?;
    }

    let bytes = std::fs::read(&resolved).map_err(FileError::io)?;
    let display = resolved.display().to_string();

    let (content, kind_label, pdf_outline): (String, String, Option<Vec<String>>) = if is_pdf {
        let extracted = extract_pdf_text(&bytes)?;
        let label = format!(
            "PDF 文本层抽取，源文件 {} 字节，约 {} 页",
            meta.len(),
            extracted.pages.len()
        );
        let outline = pdf_page_outline(&extracted.pages);
        (extracted.text, label, Some(outline))
    } else {
        let content = String::from_utf8_lossy(&bytes).into_owned();
        (content, format!("{} 字节", meta.len()), None)
    };

    if content.trim().is_empty() {
        return Ok(ToolOutput {
            summary: "(空文件)".into(),
            full: String::new(),
        });
    }

    if !cloud_read {
        // 降级开关（plan §8 开放问题 6）：内容不出机器，模型只知道文件存在。
        let head: String = content.chars().take(LOCAL_PREVIEW_CHARS).collect();
        return Ok(ToolOutput {
            summary: format!(
                "文件存在：{display}（{kind_label}）。云端读取已关闭，内容不发送给模型，请在界面查看。"
            ),
            full: head,
        });
    }

    let total = content.chars().count();
    let offset = args.get("offset").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    let seg_len = args
        .get("max_chars")
        .and_then(|v| v.as_u64())
        .map(|v| (v as usize).max(1))
        .unwrap_or(READ_SUMMARY_CHARS)
        .min(READ_SEGMENT_MAX_CHARS);

    // 短文件且未指定 offset：保持旧版整读行为（无大纲/分段标记）。
    if offset == 0 && total <= READ_SUMMARY_CHARS {
        let summary = format!("{UNTRUSTED_TAG}\n文件：{display}（{kind_label}）\n{content}");
        return Ok(ToolOutput {
            summary,
            full: content,
        });
    }
    if offset >= total {
        return Ok(ToolOutput {
            summary: format!(
                "{UNTRUSTED_TAG}\n文件：{display}（共 {total} 字符）。offset {offset} 已超出文件末尾，无需继续读。"
            ),
            full: content,
        });
    }
    let segment: String = content.chars().skip(offset).take(seg_len).collect();
    let end = offset + segment.chars().count();
    let truncated = end < total;

    let mut summary = format!("{UNTRUSTED_TAG}\n文件：{display}（{kind_label}，共 {total} 字符）");
    if offset == 0 {
        let outline = match &pdf_outline {
            Some(items) => items.clone(),
            None => extract_outline(&content),
        };
        if !outline.is_empty() {
            summary.push_str("\n\n【全文大纲】");
            for item in &outline {
                summary.push_str(&format!("\n{item}"));
            }
        }
    }
    summary.push_str(&format!(
        "\n\n（以下为第 {}–{} 字符）\n{segment}",
        offset + 1,
        end
    ));
    if truncated {
        summary.push_str(&format!(
            "\n\n…[未读完：共 {total} 字符，已读 {end}。继续读请再调 fs_read，传 {{\"path\":\"{display}\",\"offset\":{end}}}]"
        ));
    } else {
        summary.push_str("\n\n…[已到文件末尾]");
    }
    Ok(ToolOutput {
        summary,
        full: content,
    })
}
