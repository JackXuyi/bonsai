use super::*;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

fn tmp_root(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "bonsai-skill-compat-{tag}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

const GOOD: &str = "---\nname: GMP 助手\ndescription: 药品 GMP 规范问答\n---\n你是 GMP 领域的资深 QA。\n";

#[test]
fn parses_folded_and_quoted_frontmatter() {
    let root = tmp_root("fm");
    let dir = root.join("folded");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("SKILL.md"),
        "---\nname: folded\ndescription: >\n  做一件事\n  并说明何时使用\nlicense: MIT\n---\n正文\n",
    )
    .unwrap();
    let pack = load_skill(&dir).unwrap();
    assert_eq!(pack.description, "做一件事 并说明何时使用");
}

#[test]
fn parses_crlf_and_bom() {
    let root = tmp_root("crlf");
    let dir = root.join("crlf-pack");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("SKILL.md"),
        "\u{feff}---\r\nname: crlf\r\ndescription: d\r\n---\r\n正文\r\n",
    )
    .unwrap();
    let pack = load_skill(&dir).unwrap();
    assert_eq!(pack.name, "crlf");
    assert!(pack.body.contains("正文"));
}

#[test]
fn markdown_link_refs_load_from_nested_dirs() {
    let root = tmp_root("md-ref");
    let dir = root.join("linked");
    fs::create_dir_all(dir.join("rules")).unwrap();
    fs::write(
        dir.join("SKILL.md"),
        "---\nname: linked\ndescription: d\n---\n先读 [规则](./rules/one.md)。\n",
    )
    .unwrap();
    fs::write(dir.join("rules/one.md"), "规则一条。").unwrap();
    let pack = load_skill(&dir).unwrap();
    assert_eq!(pack.refs.len(), 1);
    assert_eq!(pack.refs[0].0, "rules/one.md");
    assert!(pack.refs[0].1.contains("规则一条"));
}

#[test]
fn missing_or_oversized_refs_do_not_fail_the_pack() {
    let root = tmp_root("skip-ref");
    let dir = root.join("skippy");
    fs::create_dir_all(dir.join("references")).unwrap();
    fs::write(
        dir.join("SKILL.md"),
        "---\nname: skippy\ndescription: d\n---\n[[ref:gone.md]] 与 [[ref:big.md]]\n",
    )
    .unwrap();
    fs::write(
        dir.join("references/big.md"),
        "汉".repeat(REFERENCE_MAX + 8),
    )
    .unwrap();
    let pack = load_skill(&dir).unwrap();
    assert!(pack.refs.is_empty());
}

#[test]
fn large_external_skill_md_installs() {
    let root = tmp_root("large");
    let src_root = tmp_root("large-src");
    let src = src_root.join("wide-skill");
    fs::create_dir_all(&src).unwrap();
    let body = format!(
        "---\nname: wide-skill\ndescription: 外部常见体积\n---\n{}",
        "段".repeat(10_000)
    );
    assert!(body.len() > 16 * 1024);
    assert!(body.len() < SKILL_MD_MAX);
    fs::write(src.join("SKILL.md"), body).unwrap();
    let id = import_skill_dir(&root, &src).unwrap();
    assert_eq!(id, "wide-skill");
    assert!(load_skill(&root.join("wide-skill")).is_ok());
}

#[test]
fn import_parent_folder_with_one_child_pack() {
    let root = tmp_root("parent");
    let parent = tmp_root("parent-src");
    let child = parent.join("only-one");
    fs::create_dir_all(&child).unwrap();
    fs::write(child.join("SKILL.md"), GOOD).unwrap();
    let id = import_skill_dir(&root, &parent).unwrap();
    assert_eq!(id, "only-one");
}

#[test]
fn import_parent_folder_with_many_packs_lists_ids() {
    let root = tmp_root("many");
    let parent = tmp_root("many-src");
    for id in ["alpha", "beta"] {
        let child = parent.join(id);
        fs::create_dir_all(&child).unwrap();
        fs::write(child.join("SKILL.md"), GOOD).unwrap();
    }
    match import_skill_dir(&root, &parent) {
        Err(SkillError::Multi(ids)) => {
            assert!(ids.contains("alpha") && ids.contains("beta"), "{ids}");
        }
        other => panic!("expected multi, got {other:?}"),
    }
}

#[test]
fn import_repo_ui_design_skill() {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.agents/skills/ui-design");
    if !src.join("SKILL.md").is_file() {
        return;
    }
    let root = tmp_root("ui-design");
    let id = import_skill_dir(&root, &src).expect("ui-design should install");
    assert_eq!(id, "ui-design");
    let pack = load_skill(&root.join("ui-design")).unwrap();
    assert_eq!(pack.name, "ui-design");
    assert!(pack.body.contains("UI Design"));
}

#[test]
fn import_zip_with_single_root_folder() {
    let root = tmp_root("zip");
    let zip_path = tmp_root("zip-src").join("gmp-qa.zip");
    {
        let file = fs::File::create(&zip_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default();
        zip.start_file("gmp-qa/SKILL.md", opts).unwrap();
        zip.write_all(GOOD.as_bytes()).unwrap();
        zip.start_file("gmp-qa/references/条款.md", opts).unwrap();
        zip.write_all("第一条。".as_bytes()).unwrap();
        zip.finish().unwrap();
    }
    let id = import_skill_source(&root, &zip_path).unwrap();
    assert_eq!(id, "gmp-qa");
    assert!(root.join("gmp-qa/SKILL.md").is_file());
    assert!(root.join("gmp-qa/references/条款.md").is_file());
}
