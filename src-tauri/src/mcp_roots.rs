//! MCP roots 确认挂起（plan-mcp-parity v2 M2）。
//!
//! 配置权威：settings 键 `mcp.server_roots.<server_id>` = JSON string[]（绝对路径）。
//! 与 Ask / elicitation 分离。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;

pub const ROOTS_WAIT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone)]
pub enum RootsReply {
    Allow(Vec<String>),
    Deny,
}

#[derive(Default)]
pub struct RootsBroker {
    inner: Mutex<BrokerInner>,
}

#[derive(Default)]
struct BrokerInner {
    seq: u64,
    pending: HashMap<u64, Slot>,
    /// server_id → 已授权绝对路径
    granted: HashMap<String, Vec<String>>,
}

type Slot = Arc<(Mutex<Option<RootsReply>>, Condvar)>;

impl RootsBroker {
    fn lock(&self) -> std::sync::MutexGuard<'_, BrokerInner> {
        self.inner.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub fn load_granted(&self, server_id: &str, paths: Vec<String>) {
        self.lock().granted.insert(server_id.to_string(), paths);
    }

    pub fn granted(&self, server_id: &str) -> Vec<String> {
        self.lock()
            .granted
            .get(server_id)
            .cloned()
            .unwrap_or_default()
    }

    pub fn set_granted(&self, server_id: &str, paths: Vec<String>) {
        self.lock()
            .granted
            .insert(server_id.to_string(), paths);
    }

    pub fn register(&self) -> (u64, Slot) {
        let mut inner = self.lock();
        inner.seq += 1;
        let id = inner.seq;
        let slot: Slot = Arc::new((Mutex::new(None), Condvar::new()));
        inner.pending.insert(id, slot.clone());
        (id, slot)
    }

    pub fn reply(&self, id: u64, allow: bool, paths: Option<Vec<String>>) -> Result<bool, String> {
        let mut inner = self.lock();
        let Some(slot) = inner.pending.remove(&id) else {
            return Ok(false);
        };
        let reply = if allow {
            let paths = paths.unwrap_or_default();
            let cleaned = validate_paths(&paths)?;
            RootsReply::Allow(cleaned)
        } else {
            RootsReply::Deny
        };
        let (lock, cv) = &*slot;
        *lock.lock().unwrap_or_else(|p| p.into_inner()) = Some(reply);
        cv.notify_all();
        Ok(true)
    }

    pub fn clear(&self, id: u64) {
        self.lock().pending.remove(&id);
    }

    #[cfg(test)]
    pub fn has_pending(&self) -> bool {
        !self.lock().pending.is_empty()
    }
}

pub fn wait_reply(slot: Slot, wait: Duration) -> Option<RootsReply> {
    let (lock, cv) = &*slot;
    let mut decided = lock.lock().unwrap_or_else(|p| p.into_inner());
    let deadline = Instant::now() + wait;
    while decided.is_none() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        let (guard, timed) = cv
            .wait_timeout(decided, left)
            .unwrap_or_else(|p| p.into_inner());
        decided = guard;
        if timed.timed_out() {
            break;
        }
    }
    decided.take()
}

pub fn setting_key(server_id: &str) -> String {
    format!("mcp.server_roots.{server_id}")
}

pub fn read_paths(conn: &rusqlite::Connection, server_id: &str) -> Vec<String> {
    let key = setting_key(server_id);
    let raw = crate::memory::db::get_setting(conn, &key)
        .ok()
        .flatten()
        .unwrap_or_default();
    serde_json::from_str::<Vec<String>>(&raw).unwrap_or_default()
}

pub fn write_paths(
    conn: &rusqlite::Connection,
    server_id: &str,
    paths: &[String],
) -> Result<(), String> {
    let key = setting_key(server_id);
    let json = serde_json::to_string(paths).map_err(|e| e.to_string())?;
    crate::memory::db::set_setting(conn, &key, &json).map_err(|e| e.to_string())
}

pub fn validate_paths(paths: &[String]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for p in paths {
        let path = PathBuf::from(p.trim());
        if !path.is_absolute() {
            return Err(format!("roots_not_absolute:{p}"));
        }
        if !path.is_dir() {
            return Err(format!("roots_not_dir:{p}"));
        }
        let s = path.to_string_lossy().to_string();
        if !out.iter().any(|x| x == &s) {
            out.push(s);
        }
    }
    Ok(out)
}

pub fn path_to_file_uri(path: &str) -> String {
    let p = Path::new(path);
    #[cfg(windows)]
    {
        let s = p.to_string_lossy().replace('\\', "/");
        if s.starts_with("//") {
            return format!("file:{s}");
        }
        return format!("file:///{s}");
    }
    #[cfg(not(windows))]
    {
        format!("file://{}", p.display())
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpRootsRequestEvent {
    pub id: u64,
    pub server_id: Option<String>,
    pub server_name: Option<String>,
    pub suggested: Vec<String>,
    pub wait_secs: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn handshake_allow() {
        let dir = tempfile_dir();
        let broker = RootsBroker::default();
        let (id, slot) = broker.register();
        assert!(broker.has_pending());
        assert!(broker
            .reply(id, true, Some(vec![dir.clone()]))
            .unwrap());
        match wait_reply(slot, Duration::from_millis(50)) {
            Some(RootsReply::Allow(paths)) => assert_eq!(paths, vec![dir]),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn deny_and_bad_path() {
        let broker = RootsBroker::default();
        let (id, slot) = broker.register();
        assert!(broker.reply(id, false, None).unwrap());
        assert!(matches!(
            wait_reply(slot, Duration::from_millis(20)),
            Some(RootsReply::Deny)
        ));

        let (id2, _) = broker.register();
        let err = broker
            .reply(id2, true, Some(vec!["relative/nope".into()]))
            .unwrap_err();
        assert!(err.contains("not_absolute"));
    }

    #[test]
    fn file_uri_unixish() {
        let u = path_to_file_uri("/tmp/demo");
        assert!(u.starts_with("file://"));
        assert!(u.contains("/tmp/demo"));
    }

    fn tempfile_dir() -> String {
        let dir = std::env::temp_dir().join(format!(
            "bonsai-roots-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir.to_string_lossy().to_string()
    }
}
