use super::*;
use std::fs;

use crate::agent_tools::ToolOutput;

fn edit_code(r: Result<ToolOutput, crate::filetools::FileError>) -> String {
    r.unwrap_err().to_string().split(':').next().unwrap().to_string()
}

#[test]
fn fs_edit_replaces_one_occurrence_and_rejects_the_rest() {
    let root = temp_root("edit");
    let file = root.join("note.txt");
    fs::write(&file, "alpha beta alpha").unwrap();
    let roots = vec![root.clone()];
    let path = file.display().to_string();

    let outside = temp_root("edit-out").join("x.txt");
    fs::write(&outside, "z").unwrap();
    assert_eq!(
        edit_code(crate::filetools::edit::fs_edit(
            &roots,
            &serde_json::json!({"path": outside.display().to_string(), "old_string": "z", "new_string": "q"})
        )),
        "fs_outside_roots"
    );
    assert_eq!(fs::read_to_string(&outside).unwrap(), "z");

    assert_eq!(
        edit_code(crate::filetools::edit::fs_edit(
            &roots,
            &serde_json::json!({"path": path, "old_string": "missing", "new_string": "x"})
        )),
        "fs_edit_missing"
    );
    assert_eq!(
        edit_code(crate::filetools::edit::fs_edit(
            &roots,
            &serde_json::json!({"path": path, "old_string": "alpha", "new_string": "A"})
        )),
        "fs_edit_not_unique"
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), "alpha beta alpha");

    let out = crate::filetools::edit::fs_edit(
        &roots,
        &serde_json::json!({"path": path, "old_string": "beta", "new_string": "BETA"}),
    )
    .unwrap();
    assert!(out.summary.contains("已修改"));
    assert_eq!(fs::read_to_string(&file).unwrap(), "alpha BETA alpha");
}
