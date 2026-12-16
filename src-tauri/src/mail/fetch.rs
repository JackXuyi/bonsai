use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::access::{MailError, MailItem, MailSource, MAX_UNREAD, SCRIPT_TIMEOUT_SECS};

// ---------------------------------------------------------------- AppleScript (macOS)

#[cfg(target_os = "macos")]
fn run_osascript(source: &str) -> Result<String, MailError> {
    let mut child = Command::new("osascript")
        .arg("-e")
        .arg(source)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| MailError::Unavailable(format!("无法启动 osascript: {e}")))?;

    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let out = child
                    .wait_with_output()
                    .map_err(|e| MailError::Unavailable(format!("读 osascript 输出失败: {e}")))?;
                let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let stderr = String::from_utf8_lossy(&out.stderr).to_lowercase();
                if !status.success() {
                    return Err(classify_script_err(&stderr, &stdout));
                }
                return Ok(stdout);
            }
            Ok(None) => {
                if start.elapsed() > Duration::from_secs(SCRIPT_TIMEOUT_SECS) {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(MailError::Timeout);
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => return Err(MailError::Unavailable(format!("wait: {e}"))),
        }
    }
}

fn classify_script_err(stderr: &str, stdout: &str) -> MailError {
    let blob = format!("{stderr}\n{stdout}").to_lowercase();
    if blob.contains("not authorized")
        || blob.contains("not allowed")
        || blob.contains("(-1743)")
        || blob.contains("permission")
        || blob.contains("拒绝")
    {
        return MailError::Denied;
    }
    if blob.contains("application isn't running")
        || blob.contains("not running")
        || blob.contains("connection is invalid")
        || blob.contains("can't get application")
    {
        return MailError::Unavailable("请先打开 Mail.app".into());
    }
    MailError::Unavailable(if stderr.is_empty() {
        stdout.chars().take(120).collect()
    } else {
        stderr.chars().take(120).collect()
    })
}

/// 解析 `sender|||subject` 行。
pub fn parse_unread_lines(raw: &str) -> Vec<MailItem> {
    raw.lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() {
                return None;
            }
            let (sender, subject) = line.split_once("|||")?;
            let sender = sender.trim();
            let subject = subject.trim();
            if sender.is_empty() && subject.is_empty() {
                return None;
            }
            Some(MailItem {
                sender: sender.chars().take(120).collect(),
                subject: subject.chars().take(200).collect(),
            })
        })
        .take(MAX_UNREAD)
        .collect()
}

#[cfg(target_os = "macos")]
pub struct AppleMailSource;

#[cfg(target_os = "macos")]
impl MailSource for AppleMailSource {
    fn unread(&self, limit: usize) -> Result<Vec<MailItem>, MailError> {
        let lim = limit.clamp(1, MAX_UNREAD);
        // 只取 sender + subject；不碰 content / rich text。
        let script = format!(
            r#"tell application "Mail"
  set output to ""
  set msgs to (messages of inbox whose read status is false)
  set i to 0
  repeat with m in msgs
    set i to i + 1
    if i > {lim} then exit repeat
    set s to sender of m
    set subj to subject of m
    set output to output & s & "|||" & subj & linefeed
  end repeat
  return output
end tell"#
        );
        let raw = run_osascript(&script)?;
        Ok(parse_unread_lines(&raw))
    }

    fn create_draft(&self, to: &str, subject: &str, body: &str) -> Result<(), MailError> {
        // 转义 AppleScript 字符串：反斜杠与引号。
        let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        let to = esc(to);
        let subject = esc(subject);
        let body = esc(body);
        let script = format!(
            r#"tell application "Mail"
  set newMessage to make new outgoing message with properties {{subject:"{subject}", content:"{body}", visible:true}}
  tell newMessage
    make new to recipient at end of to recipients with properties {{address:"{to}"}}
  end tell
  activate
end tell"#
        );
        // 刻意不出现 send —— 单测与审计依赖此契约。
        debug_assert!(!script.to_lowercase().contains("send "));
        let _ = run_osascript(&script)?;
        Ok(())
    }

    fn send_message(&self, to: &str, subject: &str, body: &str) -> Result<(), MailError> {
        let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        let to = esc(to);
        let subject = esc(subject);
        let body = esc(body);
        // visible:false — 发出去不必弹编辑窗；失败仍走 Denied≠empty。
        let script = format!(
            r#"tell application "Mail"
  set newMessage to make new outgoing message with properties {{subject:"{subject}", content:"{body}", visible:false}}
  tell newMessage
    make new to recipient at end of to recipients with properties {{address:"{to}"}}
    send
  end tell
end tell"#
        );
        let _ = run_osascript(&script)?;
        Ok(())
    }

    fn mark_read(&self, indexes: &[usize]) -> Result<usize, MailError> {
        if indexes.is_empty() {
            return Ok(0);
        }
        // 按降序标，避免 AppleScript 列表在标已读后从「未读集合」里抽掉导致序号漂移。
        let mut ordered: Vec<usize> = indexes
            .iter()
            .copied()
            .filter(|&i| i >= 1 && i <= MAX_UNREAD)
            .collect();
        ordered.sort_unstable();
        ordered.dedup();
        ordered.reverse();
        if ordered.is_empty() {
            return Ok(0);
        }
        // 先快照未读条数，越界 index 跳过。
        let current = self.unread(MAX_UNREAD)?;
        let n = current.len();
        let valid: Vec<usize> = ordered.into_iter().filter(|&i| i <= n).collect();
        if valid.is_empty() {
            return Ok(0);
        }
        let mut steps = String::new();
        for i in &valid {
            steps.push_str(&format!(
                "  if (count of unreadMsgs) >= {i} then set read status of item {i} of unreadMsgs to true\n"
            ));
        }
        let script = format!(
            r#"tell application "Mail"
  set unreadMsgs to (messages of inbox whose read status is false)
{steps}end tell"#
        );
        let _ = run_osascript(&script)?;
        Ok(valid.len())
    }
}

#[cfg(not(target_os = "macos"))]
pub struct AppleMailSource;

#[cfg(not(target_os = "macos"))]
impl MailSource for AppleMailSource {
    fn unread(&self, _limit: usize) -> Result<Vec<MailItem>, MailError> {
        Err(MailError::Unavailable(
            "邮件工具仅支持 macOS Mail.app".into(),
        ))
    }
    fn create_draft(&self, _: &str, _: &str, _: &str) -> Result<(), MailError> {
        Err(MailError::Unavailable(
            "邮件工具仅支持 macOS Mail.app".into(),
        ))
    }
    fn send_message(&self, _: &str, _: &str, _: &str) -> Result<(), MailError> {
        Err(MailError::Unavailable(
            "邮件工具仅支持 macOS Mail.app".into(),
        ))
    }
    fn mark_read(&self, _: &[usize]) -> Result<usize, MailError> {
        Err(MailError::Unavailable(
            "邮件工具仅支持 macOS Mail.app".into(),
        ))
    }
}
