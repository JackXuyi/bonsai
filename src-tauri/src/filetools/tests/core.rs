use super::*;
use std::fs;
use std::path::Path;

use rusqlite::Connection;

use crate::agent_tools::{ToolAccess, ToolKind, ToolProvider};

#[test]
fn relative_and_empty_paths_are_rejected() {
    let root = temp_root("rel");
    let roots = vec![root.clone()];
    assert_eq!(err_code(resolve_in_roots(&roots, "")), "fs_bad_filename");
    assert_eq!(
        err_code(resolve_in_roots(&roots, "notes.md")),
        "fs_relative_path"
    );
    assert_eq!(
        err_code(resolve_in_roots(&roots, "./notes.md")),
        "fs_relative_path"
    );
}

#[test]
fn dotdot_escape_is_rejected() {
    let root = temp_root("dotdot");
    let inside = root.join("inside.md");
    fs::write(&inside, "hi").unwrap();
    let roots = vec![root.clone()];
    let escape = format!("{}/../../secrets.txt", root.display());
    // `..` 组件在 denylist 就地拦截（比 canonicalize 更早，语义更直白）
    assert_eq!(
        err_code(resolve_in_roots(&roots, &escape)),
        "fs_bad_filename"
    );
    // the legit file passes
    assert!(resolve_in_roots(&roots, &inside.display().to_string()).is_ok());
}

#[cfg(unix)]
#[test]
fn symlink_escape_is_rejected() {
    let root = temp_root("symlink");
    let outside = temp_root("symlink-outside");
    let secret = outside.join("secret.txt");
    fs::write(&secret, "top secret").unwrap();
    let link = root.join("innocent.txt");
    std::os::unix::fs::symlink(&secret, &link).unwrap();
    let roots = vec![root.clone()];
    assert_eq!(
        err_code(resolve_in_roots(&roots, &link.display().to_string())),
        "fs_outside_roots"
    );
}

#[test]
fn sibling_prefix_lookalike_is_rejected() {
    // root /a/b must NOT accept /a/b-evil — string starts_with would.
    let base = temp_root("prefix");
    let root = base.join("b");
    let evil = base.join("b-evil");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(&evil).unwrap();
    let evil_file = evil.join("x.txt");
    fs::write(&evil_file, "nope").unwrap();
    let roots = vec![root.clone()];
    assert_eq!(
        err_code(resolve_in_roots(&roots, &evil_file.display().to_string())),
        "fs_outside_roots"
    );
}

#[test]
fn write_target_bad_filenames_are_rejected() {
    let root = temp_root("wname");
    let roots = vec![root.clone()];
    // 注：`.` 会被 std components() 规范化掉（等价 root 自身，界内无害），
    // 不在拒绝之列；`..`（ParentDir）保留且必须拒绝。
    for name in ["../evil.txt", "a\\b.txt", "..", "na\0me"] {
        let target = root.join(name);
        assert_eq!(
            err_code(resolve_in_roots(&roots, &target.display().to_string())),
            "fs_bad_filename",
            "name: {name}"
        );
    }
    // 嵌套目录不存在 → not_found（我们不创建嵌套目录），不是坏文件名
    let nested = root.join("a/b.txt");
    assert_eq!(
        err_code(resolve_in_roots(&roots, &nested.display().to_string())),
        "fs_not_found"
    );
    // CJK + spaces pass the denylist (deviation from plan allowlist)
    let ok = root.join("会议纪要 2026.md");
    assert!(resolve_in_roots(&roots, &ok.display().to_string()).is_ok());
}

#[test]
fn missing_root_is_reported_not_silently_skipped() {
    let root = temp_root("gone");
    let inside = root.join("a.md");
    fs::write(&inside, "x").unwrap();
    let roots = vec![root.clone()];
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(
        err_code(resolve_in_roots(&roots, &inside.display().to_string())),
        "fs_root_missing"
    );
}

#[test]
fn non_existent_write_target_resolves_through_existing_parent() {
    let root = temp_root("newfile");
    let target = root.join("会议纪要 2026.md");
    let roots = vec![root.clone()];
    let (idx, canon) = resolve_in_roots(&roots, &target.display().to_string()).unwrap();
    assert_eq!(idx, 0);
    assert!(!canon.exists());
    assert_eq!(canon.file_name().unwrap(), "会议纪要 2026.md");
}

#[test]
fn root_itself_is_inside() {
    let root = temp_root("rootself");
    let roots = vec![root.clone()];
    assert!(resolve_in_roots(&roots, &root.display().to_string()).is_ok());
}

#[test]
fn fs_read_covers_gates_and_summary_cap() {
    let root = temp_root("read");
    let p = provider(&root);

    let good = root.join("doc.md");
    std::fs::write(&good, "第一行\n第二行\n").unwrap();
    let out = p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": good.display().to_string()}),
        ))
        .unwrap();
    assert!(
        out.summary.starts_with(UNTRUSTED_TAG),
        "untrusted tag must lead"
    );
    assert!(out.summary.contains("第一行"));

    // 空文件显式标注，不是空串
    let empty = root.join("empty.txt");
    std::fs::write(&empty, "   \n").unwrap();
    let out = p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": empty.display().to_string()}),
        ))
        .unwrap();
    assert_eq!(out.summary, "(空文件)");

    // 二进制扩展名拒绝
    let bin = root.join("pic.png");
    std::fs::write(&bin, b"\x89PNG").unwrap();
    assert_eq!(
        p.execute(&call(
            "fs_read",
            serde_json::json!({"path": bin.display().to_string()})
        ))
        .unwrap_err(),
        "fs_binary_type: 不支持读取 .png 这类二进制文件"
    );

    // 密钥类拒绝
    let key = root.join("server.pem");
    std::fs::write(&key, "-----BEGIN").unwrap();
    assert!(p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": key.display().to_string()})
        ))
        .unwrap_err()
        .starts_with("fs_sensitive"));
    let env = root.join(".env");
    std::fs::write(&env, "SECRET=1").unwrap();
    assert!(p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": env.display().to_string()})
        ))
        .unwrap_err()
        .starts_with("fs_sensitive"));

    // 超限拒绝
    let big = root.join("big.log");
    std::fs::write(&big, vec![b'a'; 512 * 1024 + 1]).unwrap();
    assert!(p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": big.display().to_string()})
        ))
        .unwrap_err()
        .starts_with("fs_too_large"));

    // 不存在 → not_found，不是空内容
    assert!(p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": root.join("nope.md").display().to_string()})
        ))
        .unwrap_err()
        .starts_with("fs_not_found"));
}

#[test]
fn cloud_read_off_keeps_content_local() {
    let root = temp_root("cloudread");
    let p = FileToolsProvider::new(vec![root.clone()], false);
    let f = root.join("doc.txt");
    std::fs::write(&f, "机密正文".repeat(100)).unwrap();
    let out = p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": f.display().to_string()}),
        ))
        .unwrap();
    assert!(out.summary.contains("云端读取已关闭"));
    assert!(out.full.contains("机密正文"), "UI 侧 full 仍可见开头");
    assert!(
        !out.summary.contains("机密正文"),
        "summary 不把正文喂给模型"
    );
}

#[test]
fn fs_read_long_file_segments_with_outline_and_offset() {
    let root = temp_root("readlong");
    let p = provider(&root);
    // CJK 正文：验证 offset 按字符计而不是字节。
    let mut body = String::from("# 总览\n\n开头内容\n\n## 第一章\n\n");
    body.push_str(&"正".repeat(5000));
    body.push_str("\n## 第二章\n\n结尾内容\n");
    let f = root.join("long.md");
    std::fs::write(&f, &body).unwrap();
    let path_arg = f.display().to_string();
    let total = body.chars().count();

    // 首读：大纲 + 头段 + 续读提示（offset 是字符数）
    let out = p
        .execute(&call("fs_read", serde_json::json!({"path": path_arg})))
        .unwrap();
    assert!(out.summary.contains("全文大纲"), "summary: {}", out.summary);
    assert!(out.summary.contains("- # 总览"));
    assert!(
        out.summary.contains("- ## 第二章"),
        "大纲覆盖全文而非只有头部"
    );
    assert!(out.summary.contains(&format!("共 {total} 字符")));
    assert!(out.summary.contains("开头内容"), "头段正文可见");
    assert!(out.summary.contains("未读完"));
    assert!(
        out.summary
            .contains(&format!("\"offset\":{READ_SUMMARY_CHARS}")),
        "续读提示给出准确 offset"
    );
    assert!(!out.summary.contains("结尾内容"), "首读不该看到文件尾");

    // 续读：无重复大纲；按提示 offset 翻页直至末尾可见「结尾内容」
    let mut offset = READ_SUMMARY_CHARS;
    let mut saw_tail = false;
    let mut last = String::new();
    for _ in 0..8 {
        let out = p
            .execute(&call(
                "fs_read",
                serde_json::json!({"path": path_arg, "offset": offset}),
            ))
            .unwrap();
        assert!(!out.summary.contains("全文大纲"), "续读不重复大纲");
        if out.summary.contains("结尾内容") {
            saw_tail = true;
        }
        last = out.summary.clone();
        if last.contains("已到末尾") {
            break;
        }
        let marker = "\"offset\":";
        let pos = last.find(marker).expect("续读提示带 offset");
        let rest = &last[pos + marker.len()..];
        let num: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        offset = num.parse().expect("offset int");
    }
    assert!(saw_tail, "应读到结尾内容: {last}");
    assert!(last.contains("已到末尾"), "末段应标记读完: {last}");
    assert!(last.contains(&format!("–{total} 字符）")) || last.contains("已到末尾"));

    // offset 超出末尾：显式说明，不 panic、不空串
    let out = p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": path_arg, "offset": total + 100}),
        ))
        .unwrap();
    assert!(out.summary.contains("已超出末尾"));
}

#[test]
fn fs_read_max_chars_is_clamped_and_short_files_have_no_scaffold() {
    let root = temp_root("readclamp");
    let p = provider(&root);

    // max_chars 超上限 → 钳到 PAGE_BODY_MAX(2400)
    let f = root.join("mid.md");
    let body = "# 标题\n".to_string() + &"中".repeat(9000);
    std::fs::write(&f, &body).unwrap();
    let out = p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": f.display().to_string(), "max_chars": 99999}),
        ))
        .unwrap();
    assert!(
        out.summary.contains("（以下为第 1–2400 字符）"),
        "summary: {}",
        out.summary
    );
    // max_chars=1 只给 1 个字符（钳下界）
    let out = p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": f.display().to_string(), "max_chars": 0}),
        ))
        .unwrap();
    assert!(
        out.summary.contains("（以下为第 1–1 字符）"),
        "max_chars 钳到 1"
    );

    // 短文件：整读直给，无大纲/分段脚手架（旧行为保持）
    let small = root.join("small.md");
    std::fs::write(&small, "# 短文\n内容\n").unwrap();
    let out = p
        .execute(&call(
            "fs_read",
            serde_json::json!({"path": small.display().to_string()}),
        ))
        .unwrap();
    assert!(out.summary.starts_with(UNTRUSTED_TAG));
    assert!(out.summary.contains("# 短文"));
    assert!(!out.summary.contains("全文大纲"));
    assert!(!out.summary.contains("未读完"));
    assert!(!out.summary.contains("已到末尾"));
}

#[test]
fn fs_search_matches_name_and_content_with_caps() {
    let root = temp_root("search");
    let p = provider(&root);
    std::fs::write(root.join("周报.md"), "本周上线了文件工具\n").unwrap();
    std::fs::write(root.join("notes.txt"), "随便写的\n提到 周报 两个字\n").unwrap();
    let sub = root.join("archive");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(sub.join("old-周报-2025.txt"), "旧的一版周报\n").unwrap();

    let out = p
        .execute(&call("fs_search", serde_json::json!({"query": "周报"})))
        .unwrap();
    // 文件名两处 + 内容一处 = 3
    assert!(out.summary.contains("3 处命中"), "summary: {}", out.summary);
    assert!(out.full.contains("old-周报-2025.txt"), "子目录一层纳入扫描");

    let out = p
        .execute(&call("fs_search", serde_json::json!({"query": ""})))
        .unwrap_err();
    assert!(out.starts_with("fs_bad_query"));

    let out = p
        .execute(&call(
            "fs_search",
            serde_json::json!({"query": "不存在词xyz"}),
        ))
        .unwrap();
    assert!(out.summary.contains("未找到"));
}

#[test]
fn fs_list_and_out_of_scope_path() {
    let root = temp_root("list");
    let p = provider(&root);
    std::fs::write(root.join("a.md"), "x").unwrap();
    std::fs::create_dir_all(root.join("sub")).unwrap();

    let out = p.execute(&call("fs_list", serde_json::json!({}))).unwrap();
    assert!(out.summary.contains("1 项"));

    let out = p
        .execute(&call(
            "fs_list",
            serde_json::json!({"path": root.display().to_string()}),
        ))
        .unwrap();
    assert!(out.summary.contains("a.md"));
    assert!(out.summary.contains("sub"));

    // 越界路径拒绝
    assert!(p
        .execute(&call("fs_list", serde_json::json!({"path": "/etc"})))
        .unwrap_err()
        .starts_with("fs_outside_roots"));
}

#[test]
fn fs_write_creates_atomically_and_never_overwrites() {
    let root = temp_root("write");
    let p = provider(&root);
    let target = root.join("导出-摘要.md");

    let out = p.execute(&call("fs_write", serde_json::json!({"path": target.display().to_string(), "content": "# 摘要\n内容"}))).unwrap();
    assert!(out.summary.contains("已新建"));
    assert!(
        out.summary.chars().count() <= 400,
        "AckOnly：写回执不得灌正文"
    );
    assert!(!out.summary.contains("# 摘要\n内容"));
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "# 摘要\n内容");
    // temp 不残留
    assert!(!std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with(TEMP_PREFIX)));

    // 已存在 → 拒绝覆盖
    let err = p
        .execute(&call(
            "fs_write",
            serde_json::json!({"path": target.display().to_string(), "content": "覆盖"}),
        ))
        .unwrap_err();
    assert!(err.starts_with("fs_exists"), "err: {err}");

    // 嵌套目录不存在 → not_found，不代建
    let err = p.execute(&call("fs_write", serde_json::json!({"path": root.join("d/x.md").display().to_string(), "content": "x"}))).unwrap_err();
    assert!(err.starts_with("fs_not_found"), "err: {err}");

    // 越界 → outside
    let err = p
        .execute(&call(
            "fs_write",
            serde_json::json!({"path": "/tmp/evil.md", "content": "x"}),
        ))
        .unwrap_err();
    assert!(err.starts_with("fs_outside_roots"), "err: {err}");
}

#[test]
fn write_content_over_cap_is_rejected() {
    let root = temp_root("writecap");
    let p = provider(&root);
    let err = p.execute(&call("fs_write", serde_json::json!({"path": root.join("big.txt").display().to_string(), "content": "a".repeat(512 * 1024 + 1)}))).unwrap_err();
    assert!(err.starts_with("fs_too_large"), "err: {err}");
}

#[test]
fn descriptors_expose_eight_tools_with_access_labels() {
    let descs = builtin_descriptors();
    assert_eq!(descs.len(), 8);
    let ask: Vec<&str> = descs
        .iter()
        .filter(|d| d.access == ToolAccess::Ask)
        .map(|d| d.name.as_str())
        .collect();
    assert_eq!(
        ask,
        vec!["fs_write", "fs_copy", "fs_move", "fs_delete", "fs_edit"]
    );
    for d in descs.iter().filter(|d| d.access != ToolAccess::Ask) {
        assert_eq!(d.access, ToolAccess::Read);
        assert_eq!(d.kind, ToolKind::Builtin);
        assert!(!d.remote);
    }
    // detail 是合法 JSON-Schema（validate_args 要能读）
    for d in &descs {
        serde_json::from_str::<serde_json::Value>(&d.detail).unwrap();
    }
}

#[test]
fn fs_delete_file_only_never_dirs_or_outside() {
    let root = temp_root("delete");
    let p = provider(&root);
    let file = root.join("草稿.txt");
    let nested = root.join("子");
    std::fs::write(&file, "bye").unwrap();
    std::fs::create_dir(&nested).unwrap();

    let out = p
        .execute(&call(
            "fs_delete",
            serde_json::json!({ "path": file.display().to_string() }),
        ))
        .unwrap();
    assert!(out.summary.contains("已删除"));
    assert!(!file.exists());

    // 缺文件
    let err = p
        .execute(&call(
            "fs_delete",
            serde_json::json!({ "path": file.display().to_string() }),
        ))
        .unwrap_err();
    assert!(err.starts_with("fs_not_found"), "err: {err}");

    // 目录拒绝（无递归）
    let err = p
        .execute(&call(
            "fs_delete",
            serde_json::json!({ "path": nested.display().to_string() }),
        ))
        .unwrap_err();
    assert!(err.starts_with("fs_is_dir"), "err: {err}");
    assert!(nested.exists());

    // 越界
    let err = p
        .execute(&call(
            "fs_delete",
            serde_json::json!({ "path": "/tmp/bonsai-evil-delete.txt" }),
        ))
        .unwrap_err();
    assert!(err.starts_with("fs_outside_roots"), "err: {err}");
}

#[test]
fn fs_copy_and_move_within_roots_never_overwrite() {
    let root = temp_root("xfer");
    let p = provider(&root);
    let src = root.join("源.txt");
    let copy_to = root.join("副本.txt");
    let move_to = root.join("子").join("迁.txt");
    std::fs::write(&src, "hello-xfer").unwrap();
    std::fs::create_dir(root.join("子")).unwrap();

    let out = p
        .execute(&call(
            "fs_copy",
            serde_json::json!({
                "from": src.display().to_string(),
                "to": copy_to.display().to_string()
            }),
        ))
        .unwrap();
    assert!(out.summary.contains("已复制"));
    assert_eq!(std::fs::read_to_string(&src).unwrap(), "hello-xfer");
    assert_eq!(std::fs::read_to_string(&copy_to).unwrap(), "hello-xfer");

    // 覆盖拒绝
    let err = p
        .execute(&call(
            "fs_copy",
            serde_json::json!({
                "from": src.display().to_string(),
                "to": copy_to.display().to_string()
            }),
        ))
        .unwrap_err();
    assert!(err.starts_with("fs_exists"), "err: {err}");

    let out = p
        .execute(&call(
            "fs_move",
            serde_json::json!({
                "from": src.display().to_string(),
                "to": move_to.display().to_string()
            }),
        ))
        .unwrap();
    assert!(out.summary.contains("已移动"));
    assert!(!src.exists());
    assert_eq!(std::fs::read_to_string(&move_to).unwrap(), "hello-xfer");

    // 目录源拒绝
    let err = p
        .execute(&call(
            "fs_move",
            serde_json::json!({
                "from": root.join("子").display().to_string(),
                "to": root.join("别的").display().to_string()
            }),
        ))
        .unwrap_err();
    assert!(err.starts_with("fs_is_dir"), "err: {err}");

    // 越界目标
    let err = p
        .execute(&call(
            "fs_copy",
            serde_json::json!({
                "from": copy_to.display().to_string(),
                "to": "/tmp/bonsai-evil-copy.txt"
            }),
        ))
        .unwrap_err();
    assert!(err.starts_with("fs_outside_roots"), "err: {err}");
}

#[test]
fn roots_roundtrip_caps_and_nesting() {
    use crate::memory::db;
    let dir = std::env::temp_dir().join(format!("bonsai-filetools-db-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let conn = db::open(&dir.join(format!(
            "t{}.sqlite3",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        )))
    .unwrap();

    assert!(load_roots(&conn).is_empty(), "默认无用户授权目录");
    assert!(fs_enabled(&conn), "默认开（应用工作区）");
    assert!(cloud_read_enabled(&conn), "cloud_read 默认开");

    let a = temp_root("rt-a");
    let b = temp_root("rt-b");
    let nested = a.join("nested");
    std::fs::create_dir_all(&nested).unwrap();

    set_flag(&conn, SETTING_ENABLED, true).unwrap();
    assert!(fs_enabled(&conn));

    let add = |conn: &Connection, p: &Path| {
        crate::filetools::fs_root_add_inner(conn, &p.display().to_string())
    };
    add(&conn, &a).unwrap();
    // 嵌套目录拒绝
    assert!(add(&conn, &nested)
        .unwrap_err()
        .starts_with("fs_roots_nested"));
    // 幂等
    add(&conn, &a).unwrap();
    assert_eq!(load_roots(&conn).len(), 1);
    add(&conn, &b).unwrap();
    assert_eq!(load_roots(&conn).len(), 2);

    let remove = |conn: &Connection, p: &Path| {
        crate::filetools::fs_root_remove_inner(conn, &p.display().to_string())
    };
    remove(&conn, &b).unwrap();
    assert!(remove(&conn, &b)
        .unwrap_err()
        .starts_with("fs_root_unknown"));
    assert_eq!(load_roots(&conn).len(), 1);
}

#[test]
fn fs_root_add_rejects_disk_and_home() {
    let conn = Connection::open_in_memory().unwrap();
    crate::memory::db::init_schema_for_test(&conn).unwrap();
    let err = crate::filetools::fs_root_add_inner(&conn, "/").unwrap_err();
    assert!(err.starts_with("fs_root_forbidden"), "{err}");
    if let Ok(home) = std::env::var("HOME") {
        let err = crate::filetools::fs_root_add_inner(&conn, &home).unwrap_err();
        assert!(err.starts_with("fs_root_forbidden"), "{err}");
    }
    let ok = temp_root("safe-root");
    crate::filetools::fs_root_add_inner(&conn, &ok.display().to_string()).unwrap();
}
