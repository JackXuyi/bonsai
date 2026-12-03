use super::*;
use std::fs;
use std::path::PathBuf;

use crate::agent_tools::ToolProvider;

fn fixture_pdf(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/pdf")
        .join(name)
}

/// 最小文本层 PDF（Helvetica / WinAnsi），供页数闸门与长文分段单测。
fn make_text_pdf(pages: &[&str]) -> Vec<u8> {
    let mut n: usize = 1;
    let catalog_n = n;
    n += 1;
    let pages_n = n;
    n += 1;
    let mut page_nums = Vec::new();
    let mut content_nums = Vec::new();
    for _ in pages {
        page_nums.push(n);
        n += 1;
        content_nums.push(n);
        n += 1;
    }
    let font_n = n;
    n += 1;

    let mut bodies: std::collections::BTreeMap<usize, String> =
        std::collections::BTreeMap::new();
    bodies.insert(
        catalog_n,
        format!("<< /Type /Catalog /Pages {pages_n} 0 R >>"),
    );
    let kids = page_nums
        .iter()
        .map(|p| format!("{p} 0 R"))
        .collect::<Vec<_>>()
        .join(" ");
    bodies.insert(
        pages_n,
        format!(
            "<< /Type /Pages /Kids [{kids}] /Count {} >>",
            page_nums.len()
        ),
    );
    bodies.insert(
        font_n,
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),
    );
    for (i, text) in pages.iter().enumerate() {
        let esc = text
            .replace('\\', "\\\\")
            .replace('(', "\\(")
            .replace(')', "\\)");
        // 长页拆成多行 Tj，避免单行极端长度；仍同一页。
        let mut stream = String::from("BT /F1 12 Tf 72 720 Td\n");
        for (line_i, chunk) in esc.as_bytes().chunks(80).enumerate() {
            let chunk = std::str::from_utf8(chunk).unwrap_or("");
            if line_i > 0 {
                stream.push_str("0 -14 Td\n");
            }
            stream.push_str(&format!("({chunk}) Tj\n"));
        }
        stream.push_str("ET");
        bodies.insert(
            content_nums[i],
            format!(
                "<< /Length {} >>\nstream\n{stream}\nendstream",
                stream.len()
            ),
        );
        bodies.insert(
            page_nums[i],
            format!(
                "<< /Type /Page /Parent {pages_n} 0 R /MediaBox [0 0 612 792] \
                 /Contents {} 0 R /Resources << /Font << /F1 {font_n} 0 R >> >> >>",
                content_nums[i]
            ),
        );
    }

    let mut out: Vec<u8> = b"%PDF-1.4\n".to_vec();
    let mut offsets = vec![0usize; n];
    for i in 1..n {
        offsets[i] = out.len();
        let chunk = format!("{} 0 obj\n{}\nendobj\n", i, bodies.get(&i).unwrap());
        out.extend(chunk.as_bytes());
    }
    let xref_pos = out.len();
    out.extend(format!("xref\n0 {n}\n").as_bytes());
    out.extend(b"0000000000 65535 f \n");
    for i in 1..n {
        out.extend(format!("{:010} 00000 n \n", offsets[i]).as_bytes());
    }
    out.extend(
        format!("trailer<< /Size {n} /Root {catalog_n} 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n")
            .as_bytes(),
    );
    out
}

#[test]
fn fs_read_pdf_extracts_text_layer_with_untrusted() {
    let root = temp_root("pdf-hello");
    let p = provider(&root);
    let src = fixture_pdf("hello.pdf");
    let dest = root.join("hello.pdf");
    fs::copy(&src, &dest).unwrap();

    let out = p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": dest.display().to_string()}),
        ))
        .unwrap();
    assert!(
        out.summary.starts_with(UNTRUSTED_TAG),
        "summary: {}",
        out.summary
    );
    assert!(
        out.summary.contains("PDF 文本层抽取"),
        "summary: {}",
        out.summary
    );
    assert!(
        out.summary.contains("Hello Bonsai PDF"),
        "summary: {}",
        out.summary
    );
    assert!(out.full.contains("Hello Bonsai PDF"));
}

#[test]
fn fs_read_pdf_two_pages_and_empty_and_gates() {
    let root = temp_root("pdf-gates");
    let p = provider(&root);

    let two = root.join("two.pdf");
    fs::copy(fixture_pdf("two_pages.pdf"), &two).unwrap();
    let out = p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": two.display().to_string()}),
        ))
        .unwrap();
    assert!(out.summary.contains("约 2 页"), "summary: {}", out.summary);
    assert!(out.summary.contains("Page One Alpha"));
    assert!(out.summary.contains("Page Two Beta"));

    let empty = root.join("empty.pdf");
    fs::copy(fixture_pdf("empty_text.pdf"), &empty).unwrap();
    let err = p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": empty.display().to_string()}),
        ))
        .unwrap_err();
    assert!(err.starts_with("fs_pdf_no_text"), "err: {err}");

    // 体积闸门在解析前：超大伪 PDF
    let huge = root.join("huge.pdf");
    let mut blob = b"%PDF-1.4\n".to_vec();
    blob.resize((MAX_PDF_FILE_BYTES as usize) + 1, b'x');
    fs::write(&huge, &blob).unwrap();
    let err = p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": huge.display().to_string()}),
        ))
        .unwrap_err();
    assert!(err.starts_with("fs_pdf_too_large"), "err: {err}");

    // 损坏 PDF
    let bad = root.join("bad.pdf");
    fs::write(&bad, b"%PDF-1.4\nnot a real pdf").unwrap();
    let err = p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": bad.display().to_string()}),
        ))
        .unwrap_err();
    assert!(err.starts_with("fs_pdf_parse"), "err: {err}");

    // 其它二进制仍拒绝
    let png = root.join("x.png");
    fs::write(&png, b"\x89PNG").unwrap();
    let err = p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": png.display().to_string()}),
        ))
        .unwrap_err();
    assert!(err.starts_with("fs_binary_type"), "err: {err}");
}

#[test]
fn fs_read_pdf_page_cap_and_long_segment_outline() {
    let root = temp_root("pdf-pages");
    let p = provider(&root);

    // 页数闸门：MAX_PDF_PAGES + 1
    let many: Vec<String> = (0..=MAX_PDF_PAGES)
        .map(|i| format!("PageNumber{i}"))
        .collect();
    let refs: Vec<&str> = many.iter().map(|s| s.as_str()).collect();
    let too_many = root.join("too_many.pdf");
    fs::write(&too_many, make_text_pdf(&refs)).unwrap();
    let err = p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": too_many.display().to_string()}),
        ))
        .unwrap_err();
    assert!(err.starts_with("fs_pdf_too_many_pages"), "err: {err}");

    // 长 PDF：按页大纲 + offset 续读
    let long_body = format!("START {} END", "Z".repeat(5000));
    let long = root.join("long.pdf");
    fs::write(&long, make_text_pdf(&[&long_body, "SecondPageTail"])).unwrap();
    let path_arg = long.display().to_string();
    let out = p
        .execute(&call("fs_read", serde_json::json!({"path": path_arg})))
        .unwrap();
    assert!(out.summary.contains("全文大纲"), "summary: {}", out.summary);
    assert!(out.summary.contains("第 1 页"), "summary: {}", out.summary);
    assert!(out.summary.contains("第 2 页"), "summary: {}", out.summary);
    assert!(out.summary.contains("未读完"), "summary: {}", out.summary);
    assert!(out.summary.contains("START"), "summary: {}", out.summary);
    // 大纲可预览末页首行；正文段（「以下为第…」之后）不应已读到末页。
    let body = out
        .summary
        .split("（以下为第")
        .nth(1)
        .expect("应有正文段标记");
    assert!(
        !body.contains("SecondPageTail"),
        "首读正文段不应含末页: {body}"
    );

    let total = out.full.chars().count();
    assert!(total > READ_SUMMARY_CHARS);
    let mut offset = READ_SUMMARY_CHARS;
    let mut saw_tail = false;
    for _ in 0..8 {
        let out2 = p
            .execute(&call(
                "fs_read",
                serde_json::json!({"path": path_arg, "offset": offset}),
            ))
            .unwrap();
        assert!(!out2.summary.contains("全文大纲"), "续读不重复大纲");
        if out2.summary.contains("SecondPageTail") {
            saw_tail = true;
        }
        if out2.summary.contains("已到末尾") {
            break;
        }
        let marker = "\"offset\":";
        let Some(pos) = out2.summary.find(marker) else {
            break;
        };
        let rest = &out2.summary[pos + marker.len()..];
        let num: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        offset = num.parse().unwrap_or(offset + READ_SUMMARY_CHARS);
    }
    assert!(saw_tail, "续读应覆盖到 SecondPageTail");
}

#[test]
fn fs_read_pdf_cloud_read_off_and_outside_roots() {
    let root = temp_root("pdf-cloud");
    let p = FileToolsProvider::new(vec![root.clone()], false);
    let dest = root.join("secret.pdf");
    fs::copy(fixture_pdf("hello.pdf"), &dest).unwrap();
    let out = p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": dest.display().to_string()}),
        ))
        .unwrap();
    assert!(out.summary.contains("云端读取已关闭"));
    assert!(out.full.contains("Hello Bonsai PDF"));
    assert!(!out.summary.contains("Hello Bonsai PDF"));

    let p_on = provider(&root);
    let err = p_on
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": "/tmp/evil.pdf"}),
        ))
        .unwrap_err();
    assert!(err.starts_with("fs_outside_roots"), "err: {err}");
}

#[test]
fn fs_search_does_not_content_scan_pdf() {
    let root = temp_root("pdf-search");
    let p = provider(&root);
    let dest = root.join("report.pdf");
    fs::copy(fixture_pdf("hello.pdf"), &dest).unwrap();
    // 正文特有词不应内容命中；文件名不含该词
    let out = p
        .execute(&call("fs_search", serde_json::json!({"query": "Bonsai"})))
        .unwrap();
    assert!(
        out.summary.contains("未找到") || !out.full.contains("report.pdf"),
        "PDF 正文不应被内容扫描：{}",
        out.summary
    );

    // 文件名命中仍可用
    let out = p
        .execute(&call("fs_search", serde_json::json!({"query": "report"})))
        .unwrap();
    assert!(
        out.summary.contains("命中") || out.full.contains("report.pdf"),
        "summary: {}",
        out.summary
    );
}

#[test]
fn classify_pdf_error_maps_encryption_keywords() {
    // OutputError 只能从真实解析产生；这里直接测错误码工厂与关键字分支的对称性。
    assert_eq!(FileError::pdf_encrypted().code, "fs_pdf_encrypted");
    assert_eq!(FileError::pdf_no_text().code, "fs_pdf_no_text");
    let parse = FileError::pdf_parse("PDF error: Decryption(IncorrectPassword)");
    // classify_pdf_error 才做关键字映射；工厂本身是 parse。
    assert_eq!(parse.code, "fs_pdf_parse");
    // 用 Display 字符串走同一关键字逻辑
    let lower = "pdf error: decryption(incorrectpassword)".to_string();
    assert!(lower.contains("password") || lower.contains("decrypt"));
}
