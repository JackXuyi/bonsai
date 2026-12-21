//! stdio MCP 子进程启动：PATH 增强、命令解析、`~` 展开、npx 经 node 启动。
//!
//! GUI / Dock 启动时 PATH 常缺 homebrew / nvm；`npx -y` 首次拉包也常超过
//! 默认 10s 连接超时。超时杀掉半成品 `_npx` 缓存后，下次就会出现
//! `sh: mcp-server-filesystem: command not found`。

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

/// 普通 stdio（本机已有二进制）连接超时。
pub(crate) const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// `npx` / `uvx` 可能需要首次下载，放宽到 120s。
pub(crate) const CONNECT_TIMEOUT_PACKAGE: Duration = Duration::from_secs(120);

/// GUI 启动时 PATH 常缺 homebrew / nvm；拼一份给 stdio 子进程用。
pub(crate) fn stdio_path() -> String {
    let mut dirs: Vec<String> = Vec::new();
    let push = |dirs: &mut Vec<String>, d: String| {
        if !d.is_empty() && !dirs.iter().any(|x| x == &d) {
            dirs.push(d);
        }
    };
    if let Ok(home) = std::env::var("HOME") {
        push(&mut dirs, format!("{home}/.local/bin"));
        if let Some(bin) = nvm_bin_dir() {
            push(&mut dirs, bin.display().to_string());
        }
        push(&mut dirs, format!("{home}/.fnm/current/bin"));
        push(&mut dirs, format!("{home}/.volta/bin"));
    }
    for d in [
        "/opt/homebrew/bin",
        "/opt/homebrew/sbin",
        "/usr/local/bin",
        "/usr/bin",
        "/bin",
    ] {
        push(&mut dirs, d.into());
    }
    if let Ok(existing) = std::env::var("PATH") {
        for d in existing.split(':') {
            push(&mut dirs, d.to_string());
        }
    }
    dirs.join(":")
}

/// `~/.nvm` 的 bin 只解析一次。优先 `alias/default`，否则按数字段取最大版本。
fn nvm_bin_dir() -> Option<PathBuf> {
    static CACHED: OnceLock<Option<PathBuf>> = OnceLock::new();
    CACHED
        .get_or_init(|| {
            let home = std::env::var("HOME").ok()?;
            let root = Path::new(&home).join(".nvm/versions/node");
            let alias = std::fs::read_to_string(Path::new(&home).join(".nvm/alias/default")).ok();
            pick_nvm_bin(&root, alias.as_deref())
        })
        .clone()
}

/// `alias` 为 `lts/*` 或指向不存在的目录时，退回数字版本比较。
fn pick_nvm_bin(versions_root: &Path, alias_text: Option<&str>) -> Option<PathBuf> {
    if !versions_root.is_dir() {
        return None;
    }
    if let Some(raw) = alias_text {
        let name = raw.trim();
        if !name.is_empty() && !name.contains('*') && !name.contains('/') {
            if let Some(dir) = match_version_dir(versions_root, name) {
                let bin = dir.join("bin");
                if bin.is_dir() {
                    return Some(bin);
                }
            }
        }
    }
    let mut best: Option<(Vec<u64>, PathBuf)> = None;
    let rd = std::fs::read_dir(versions_root).ok()?;
    for ent in rd.flatten() {
        let path = ent.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else {
            continue;
        };
        let ver = parse_version(&name);
        if ver.is_empty() {
            continue;
        }
        let replace = match &best {
            None => true,
            Some((prev, _)) => ver > *prev,
        };
        if replace {
            best = Some((ver, path));
        }
    }
    best.map(|(_, dir)| dir.join("bin")).filter(|bin| bin.is_dir())
}

fn match_version_dir(root: &Path, name: &str) -> Option<PathBuf> {
    let stripped = name.trim_start_matches('v');
    for cand in [root.join(name), root.join(format!("v{stripped}")), root.join(stripped)] {
        if cand.is_dir() {
            return Some(cand);
        }
    }
    None
}

fn parse_version(name: &str) -> Vec<u64> {
    name.trim_start_matches('v')
        .split(|c: char| !c.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .map(|part| part.parse::<u64>().unwrap_or(0))
        .collect()
}

/// stdio command 入参门：单可执行文件、禁 shell 与路径穿越。自定义绝对路径仍允许。
pub(crate) fn validate_stdio_command(command: &str) -> Result<(), String> {
    let cmd = command.trim();
    if cmd.is_empty()
        || cmd.chars().any(|c| {
            c.is_whitespace()
                || c == '\0'
                || matches!(c, ';' | '|' | '&' | '$' | '`' | '<' | '>' | '\n' | '\r')
        })
    {
        return Err("bad_command".into());
    }
    if Path::new(cmd)
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("bad_command".into());
    }
    let base = Path::new(cmd)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(cmd)
        .to_ascii_lowercase();
    const SHELLS: &[&str] = &["sh", "bash", "zsh", "dash", "fish", "csh", "tcsh", "ksh"];
    if SHELLS.contains(&base.as_str()) {
        return Err("bad_command".into());
    }
    Ok(())
}

/// 相对命令名（如 `npx`）按增强 PATH 解析成绝对路径；解析失败仍返回原名。
pub(crate) fn resolve_stdio_command(command: &str) -> PathBuf {
    let raw = command.trim();
    let p = Path::new(raw);
    if p.is_absolute() {
        return p.to_path_buf();
    }
    if raw.contains('/') {
        return p.to_path_buf();
    }
    for dir in stdio_path().split(':') {
        let cand = Path::new(dir).join(raw);
        if cand.is_file() {
            return cand;
        }
    }
    PathBuf::from(raw)
}

/// 展开 `~` / `$HOME` 前缀（无 shell，Command args 不会自动展开）。
pub(crate) fn expand_stdio_arg(arg: &str) -> String {
    if arg == "~" {
        return std::env::var("HOME").unwrap_or_else(|_| arg.to_string());
    }
    if let Some(rest) = arg.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return format!("{home}/{rest}");
        }
    }
    if let Some(rest) = arg.strip_prefix("$HOME/") {
        if let Ok(home) = std::env::var("HOME") {
            return format!("{home}/{rest}");
        }
    }
    arg.to_string()
}

pub(crate) fn is_package_runner(command: &str) -> bool {
    matches!(command.trim(), "npx" | "npm" | "uvx")
}

pub(crate) fn connect_timeout_for(command: &str) -> Duration {
    if is_package_runner(command) {
        CONNECT_TIMEOUT_PACKAGE
    } else {
        CONNECT_TIMEOUT
    }
}

pub(crate) struct StdioSpawn {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub path: String,
    pub connect_timeout: Duration,
}

/// 解析 stdio 启动方式：增强 PATH、展开 `~`，npx/npm 尽量经 `node` 显式启动。
pub(crate) fn prepare_stdio_spawn(command: &str, args: &[String]) -> StdioSpawn {
    let path = stdio_path();
    let expanded: Vec<String> = args.iter().map(|a| expand_stdio_arg(a)).collect();
    let timeout = connect_timeout_for(command);
    let resolved = resolve_stdio_command(command);
    let cmd_name = command.trim();

    // npx/npm 是 `#!/usr/bin/env node` 脚本；GUI 下经 node 显式跑更稳，
    // 也避免半残缓存里只靠 bin 名走 `sh -c` 时出现 command not found。
    if matches!(cmd_name, "npx" | "npm") {
        let node = resolve_stdio_command("node");
        if node.is_file() {
            let script = std::fs::canonicalize(&resolved).unwrap_or(resolved);
            let mut new_args = Vec::with_capacity(expanded.len() + 1);
            new_args.push(script.display().to_string());
            new_args.extend(expanded);
            return StdioSpawn {
                program: node,
                args: new_args,
                path,
                connect_timeout: timeout,
            };
        }
    }

    StdioSpawn {
        program: resolved,
        args: expanded,
        path,
        connect_timeout: timeout,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_stdio_command_rejects_shell_and_metachar() {
        assert!(validate_stdio_command("npx").is_ok());
        assert!(validate_stdio_command("/usr/local/bin/mcp-server-fs").is_ok());
        assert_eq!(validate_stdio_command("/bin/bash").unwrap_err(), "bad_command");
        assert_eq!(validate_stdio_command("npx && id").unwrap_err(), "bad_command");
        assert_eq!(validate_stdio_command("../bin/npx").unwrap_err(), "bad_command");
    }

    #[test]
    fn resolve_stdio_command_finds_echo() {
        let p = resolve_stdio_command("echo");
        assert!(
            p.ends_with("echo"),
            "expected path ending with echo, got {}",
            p.display()
        );
        assert!(p.is_absolute() || p == Path::new("echo"));
        let path = stdio_path();
        assert!(path.contains("/usr/bin") || path.contains("/bin"));
    }

    #[test]
    fn expand_stdio_arg_home_prefix() {
        let home = std::env::var("HOME").expect("HOME");
        assert_eq!(expand_stdio_arg("~"), home);
        assert_eq!(
            expand_stdio_arg("~/Desktop/Agent 应用"),
            format!("{home}/Desktop/Agent 应用")
        );
        assert_eq!(
            expand_stdio_arg("$HOME/Documents"),
            format!("{home}/Documents")
        );
        assert_eq!(expand_stdio_arg("-y"), "-y");
        assert_eq!(
            expand_stdio_arg("@modelcontextprotocol/server-filesystem"),
            "@modelcontextprotocol/server-filesystem"
        );
    }

    fn touch_version(root: &Path, name: &str) {
        std::fs::create_dir_all(root.join(name).join("bin")).unwrap();
    }

    #[test]
    fn pick_nvm_bin_prefers_numeric_max_over_lexicographic() {
        let root = std::env::temp_dir().join(format!(
            "bonsai-nvm-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        touch_version(&root, "v9.0.0");
        touch_version(&root, "v10.0.0");
        let bin = pick_nvm_bin(&root, None).unwrap();
        assert!(
            bin.ends_with("v10.0.0/bin"),
            "got {}",
            bin.display()
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn pick_nvm_bin_honors_default_alias() {
        let root = std::env::temp_dir().join(format!(
            "bonsai-nvm-alias-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        touch_version(&root, "v18.3.0");
        touch_version(&root, "v18.20.0");
        touch_version(&root, "v9.9.9");
        let bin = pick_nvm_bin(&root, Some("v18.20.0\n")).unwrap();
        assert!(
            bin.ends_with("v18.20.0/bin"),
            "got {}",
            bin.display()
        );
        let lts = pick_nvm_bin(&root, Some("lts/*\n")).unwrap();
        assert!(
            lts.ends_with("v18.20.0/bin"),
            "lts alias falls back to numeric max, got {}",
            lts.display()
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn package_runner_gets_longer_timeout() {
        assert_eq!(connect_timeout_for("npx"), CONNECT_TIMEOUT_PACKAGE);
        assert_eq!(connect_timeout_for("uvx"), CONNECT_TIMEOUT_PACKAGE);
        assert_eq!(connect_timeout_for("/bin/echo"), CONNECT_TIMEOUT);
    }

    #[test]
    fn prepare_stdio_spawn_expands_roots_and_prefers_node_for_npx() {
        let spawn = prepare_stdio_spawn(
            "npx",
            &[
                "-y".into(),
                "@modelcontextprotocol/server-filesystem@2025.7.29".into(),
                "~/Desktop".into(),
            ],
        );
        let home = std::env::var("HOME").expect("HOME");
        assert!(
            spawn.args.iter().any(|a| a == &format!("{home}/Desktop")),
            "roots must expand: {:?}",
            spawn.args
        );
        assert_eq!(spawn.connect_timeout, CONNECT_TIMEOUT_PACKAGE);
        let node = resolve_stdio_command("node");
        if node.is_file() {
            assert_eq!(spawn.program, node);
            assert!(
                spawn
                    .args
                    .first()
                    .map(|s| s.contains("npx"))
                    .unwrap_or(false),
                "first arg should be npx script, got {:?}",
                spawn.args.first()
            );
        }
    }
}
