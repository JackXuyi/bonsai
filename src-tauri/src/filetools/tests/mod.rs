use super::*;
use std::fs;
use std::path::{Path, PathBuf};

use crate::agent_tools::ToolCall;

mod core;
mod edit;
mod pdf;
mod workspace;

fn temp_root(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "bonsai-filetools-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn err_code(r: Result<(usize, PathBuf), FileError>) -> &'static str {
    r.unwrap_err().code
}

fn provider(root: &Path) -> FileToolsProvider {
    FileToolsProvider::new(vec![root.to_path_buf()], true)
}

fn call(name: &str, args: serde_json::Value) -> ToolCall {
    ToolCall {
        name: name.into(),
        args,
    }
}
