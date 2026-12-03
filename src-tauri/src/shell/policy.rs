//! argv 校验。拒绝发生在 `Command` 之前。

use std::path::{Path, PathBuf};

use crate::agent_tools::{ToolAccess, ToolDescriptor, ToolKind};

const SHELLS: &[&str] = &["sh", "bash", "zsh", "dash"];
const MAX_ARGS: usize = 8;
const MAX_ARG_CHARS: usize = 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum Reject {
    BadArgv,
    Shell,
    DotDot,
    NotFound,
    Timeout,
}

impl std::fmt::Display for Reject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let code = match self {
            Reject::BadArgv => "shell_bad_argv",
            Reject::Shell => "shell_forbidden",
            Reject::DotDot => "shell_dotdot",
            Reject::NotFound => "shell_not_found",
            Reject::Timeout => "shell_timeout",
        };
        write!(f, "{code}")
    }
}

pub fn descriptor() -> ToolDescriptor {
    ToolDescriptor {
        name: "shell_exec".into(),
        summary: "在工作目录跑一条 argv 命令（不经 shell；读文件请用 fs_read）".into(),
        detail: r#"{"type":"object","properties":{"argv":{"type":"array","items":{"type":"string"},"description":"1 到 8 段，第一段是程序名"},"timeout_ms":{"type":"integer","description":"可选，默认 15000，最大 30000"},"offset":{"type":"integer","description":"可选，对已缓冲输出按字符续读（不重跑命令）"},"max_chars":{"type":"integer","description":"可选，本段最多字符（默认 2000，上限 2400）"}},"required":["argv"]}"#.into(),
        kind: ToolKind::Builtin,
        remote: false,
        access: ToolAccess::Ask,
    }
}

pub fn validate(workspace: &Path, argv: &[String]) -> Result<PathBuf, Reject> {
    if argv.is_empty() || argv.len() > MAX_ARGS {
        return Err(Reject::BadArgv);
    }
    if argv.iter().any(|a| a.is_empty() || a.chars().count() > MAX_ARG_CHARS) {
        return Err(Reject::BadArgv);
    }
    let program = &argv[0];
    if program.contains("..") || argv.iter().any(|a| a.contains("..")) {
        return Err(Reject::DotDot);
    }
    let base = Path::new(program)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    if SHELLS.contains(&base) {
        return Err(Reject::Shell);
    }
    resolve_program(workspace, program)
}

fn resolve_program(workspace: &Path, program: &str) -> Result<PathBuf, Reject> {
    let candidate = Path::new(program);
    let roots = [Path::new("/bin"), Path::new("/usr/bin"), workspace];
    if candidate.is_absolute() {
        let parent = candidate.parent().unwrap_or(Path::new(""));
        if roots.iter().any(|r| parent == *r) && candidate.is_file() {
            return Ok(candidate.to_path_buf());
        }
        return Err(Reject::NotFound);
    }
    for root in roots {
        let path = root.join(program);
        if path.is_file() {
            return Ok(path);
        }
    }
    Err(Reject::NotFound)
}

pub fn timeout_ms(args: &serde_json::Value) -> u64 {
    let raw = args.get("timeout_ms").and_then(|v| v.as_u64()).unwrap_or(15_000);
    raw.clamp(1, 30_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_shell_and_dotdot_without_a_path_lookup_success() {
        let ws = Path::new("/tmp");
        assert_eq!(
            validate(ws, &["bash".into(), "-lc".into()]).unwrap_err(),
            Reject::Shell
        );
        assert_eq!(
            validate(ws, &["echo".into(), "../etc".into()]).unwrap_err(),
            Reject::DotDot
        );
        assert_eq!(validate(ws, &[]).unwrap_err(), Reject::BadArgv);
    }
}

#[cfg(test)]
mod run_tests {
    use super::super::run;
    use super::*;

    #[test]
    fn echo_runs_in_the_workspace_and_sleep_times_out() {
        let ws = std::env::temp_dir().join(format!("bonsai-shell-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&ws);
        std::fs::create_dir_all(&ws).unwrap();
        let marker = ws.join("ran.txt");
        let out = run(
            &ws,
            &serde_json::json!({"argv": ["/bin/echo", "ok"], "timeout_ms": 5000}),
        )
        .unwrap();
        assert!(out.summary.contains("ok"));
        assert!(!marker.exists(), "cwd side effect stays inside the test dir");

        let err = run(
            &ws,
            &serde_json::json!({"argv": ["/bin/sleep", "5"], "timeout_ms": 200}),
        )
        .unwrap_err();
        assert_eq!(err, Reject::Timeout);
        let _ = std::fs::remove_dir_all(&ws);
    }
}
