//! 在 workspace 里执行已通过校验的 argv。

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::agent_tools::ToolOutput;

use super::policy::{timeout_ms, validate, Reject};

const OUTPUT_CAP: usize = 16_000;

pub fn run(workspace: &Path, args: &serde_json::Value) -> Result<ToolOutput, Reject> {
    let argv: Vec<String> = args
        .get("argv")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .ok_or(Reject::BadArgv)?;
    let program = validate(workspace, &argv)?;
    let limit = Duration::from_millis(timeout_ms(args));
    let tmp = workspace.join(".bonsai-tmp-shell");
    let _ = std::fs::create_dir_all(&tmp);
    let mut child = Command::new(&program)
        .args(&argv[1..])
        .current_dir(workspace)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", std::env::var("HOME").unwrap_or_default())
        .env("LANG", std::env::var("LANG").unwrap_or_else(|_| "C".into()))
        .env("TMPDIR", &tmp)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null())
        .spawn()
        .map_err(|_| Reject::NotFound)?;
    let started = Instant::now();
    loop {
        if started.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Reject::Timeout);
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut buf = String::new();
                if let Some(mut out) = child.stdout.take() {
                    let _ = out.read_to_string(&mut buf);
                }
                if let Some(mut err) = child.stderr.take() {
                    let _ = err.read_to_string(&mut buf);
                }
                let clipped: String = buf.chars().take(OUTPUT_CAP).collect();
                let summary = if status.success() {
                    if clipped.is_empty() {
                        "命令完成，无输出".to_string()
                    } else {
                        clipped
                    }
                } else {
                    format!("退出码 {} {}", status.code().unwrap_or(-1), clipped)
                };
                return Ok(ToolOutput {
                    summary,
                    full: String::new(),
                });
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(_) => return Err(Reject::NotFound),
        }
    }
}
