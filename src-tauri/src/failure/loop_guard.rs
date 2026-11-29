//! 后台循环守卫与注册表（plan-loop-supervisor / plan-retry §5.6）。

use std::collections::HashMap;
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::memory::MemoryStore;

// --------------------------------------------------------------- panic guard（T5 §5.6）

/// 后台循环的 panic 守卫：每 tick 包一层 `catch_unwind`，panic 记 `error`
/// 日志并计连续次数；同一线程连续 5 次 panic 后 [`PanicGuard::stopped`]
/// 为真，循环体据此自己退出——防 panic 风暴刷日志（A9）。
pub struct PanicGuard {
    name: &'static str,
    consecutive: u32,
}

impl PanicGuard {
    pub const CAP: u32 = 5;

    pub fn new(name: &'static str) -> Self {
        PanicGuard {
            name,
            consecutive: 0,
        }
    }

    pub fn stopped(&self) -> bool {
        self.consecutive >= Self::CAP
    }

    pub fn consecutive(&self) -> u32 {
        self.consecutive
    }

    /// 跑一轮。panic → `None`（日志已记）；cap 已到 → `None`（先查
    /// [`Self::stopped`]）。正常 → `Some(返回值)`，连续计数清零。
    pub fn tick<T>(&mut self, f: impl FnOnce() -> T) -> Option<T> {
        if self.stopped() {
            return None;
        }
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
            Ok(v) => {
                self.consecutive = 0;
                Some(v)
            }
            Err(payload) => {
                self.consecutive += 1;
                log::error!(
                    "后台循环 {} panic（连续 {}/{}）：{}",
                    self.name,
                    self.consecutive,
                    Self::CAP,
                    panic_summary(&payload)
                );
                None
            }
        }
    }
}

/// 后台线程的外层兜底：整个闭包 panic 时记 error 日志（带 payload 摘要），
/// 线程沉默退出而不是把整个进程炸掉。循环内的逐 tick 守卫由 [`PanicGuard`] 负责。
pub fn spawn_guarded(name: &'static str, f: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new()
        .name(format!("guarded:{name}"))
        .spawn(move || {
            if let Err(payload) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                log::error!("后台线程 {name} panic 退出：{}", panic_summary(&payload));
            }
        });
}

fn panic_summary(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "（非字符串 panic 载荷）".into()
    }
}

// --------------------------------------------------------------- loop registry（plan-loop-supervisor）

/// 齐套验收的 8 条常驻 loop 名（D3）。顺序稳定，给设置页列表用。
pub const LOOP_NAMES: &[&str] = &[
    "scheduler",
    "predict",
    "growth",
    "relationship",
    "perception",
    "face",
    "proactive",
    "calendar",
];

/// `settings` 键：用户是否允许 CAP 后有界自动重启（D1，默认 off）。
pub const SETTING_AUTORESTART: &str = "loop_autorestart";

fn loop_status_key(name: &str) -> String {
    format!("loop_status:{name}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LoopState {
    Running,
    Stopped,
}

#[derive(Debug, Clone)]
struct LoopHealth {
    state: LoopState,
    last_beat: Option<String>,
    stopped_at: Option<String>,
    detail: Option<String>,
    restarts: u32,
}

impl Default for LoopHealth {
    fn default() -> Self {
        LoopHealth {
            state: LoopState::Running,
            last_beat: None,
            stopped_at: None,
            detail: None,
            restarts: 0,
        }
    }
}

/// 进程内存活注册表（plan-loop-supervisor §4.1 / D5）。
/// 不持久化存活态；停机细节另写 `settings`。
#[derive(Default)]
pub struct LoopRegistry {
    inner: Mutex<HashMap<&'static str, LoopHealth>>,
}

/// 设置页 / 命令用的只读快照。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LoopStatusDto {
    pub name: String,
    pub state: String,
    pub last_beat: Option<String>,
    pub stopped_at: Option<String>,
    pub detail: Option<String>,
    pub restarts: u32,
}

impl LoopRegistry {
    /// 启动或复活时登记为 running；**保留** `restarts` 计数。
    pub fn register(&self, name: &'static str) {
        let now = crate::memory::clock::now_iso();
        let mut map = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let entry = map.entry(name).or_default();
        entry.state = LoopState::Running;
        entry.last_beat = Some(now);
        entry.stopped_at = None;
        entry.detail = None;
    }

    pub fn heartbeat(&self, name: &str) {
        let now = crate::memory::clock::now_iso();
        let mut map = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(h) = map.get_mut(name) {
            if h.state == LoopState::Running {
                h.last_beat = Some(now);
            }
        }
    }

    /// CAP 停机：记 stopped；返回当前 `restarts`（尚未因本次复活递增）。
    pub fn mark_stopped(&self, name: &str, summary: &str) -> u32 {
        let now = crate::memory::clock::now_iso();
        let mut map = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        // 停机时 name 可能来自 &'static，但 HashMap 键是 &'static——用已知表查找。
        let key = LOOP_NAMES.iter().copied().find(|n| *n == name);
        let Some(key) = key else {
            return 0;
        };
        let entry = map.entry(key).or_default();
        entry.state = LoopState::Stopped;
        entry.stopped_at = Some(now);
        entry.detail = Some(summary.to_string());
        entry.restarts
    }

    /// 尝试占用一次复活额度。已重启过 → false；否则 restarts+=1 并 true。
    pub fn try_consume_restart(&self, name: &str) -> bool {
        let mut map = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let Some(key) = LOOP_NAMES.iter().copied().find(|n| *n == name) else {
            return false;
        };
        let entry = map.entry(key).or_default();
        if entry.restarts >= 1 {
            return false;
        }
        entry.restarts += 1;
        true
    }

    pub fn snapshot(&self) -> Vec<LoopStatusDto> {
        let map = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        LOOP_NAMES
            .iter()
            .map(|name| {
                let h = map.get(name).cloned().unwrap_or_default();
                LoopStatusDto {
                    name: (*name).to_string(),
                    state: match h.state {
                        LoopState::Running => "running".into(),
                        LoopState::Stopped => "stopped".into(),
                    },
                    last_beat: h.last_beat,
                    stopped_at: h.stopped_at,
                    detail: h.detail,
                    restarts: h.restarts,
                }
            })
            .collect()
    }
}

/// 安全登记（Registry 尚未 manage 时静默跳过——单测 / 早期启动）。
pub fn try_register(app: &AppHandle, name: &'static str) {
    if let Some(reg) = app.try_state::<LoopRegistry>() {
        reg.register(name);
    }
}

pub fn try_heartbeat(app: &AppHandle, name: &str) {
    if let Some(reg) = app.try_state::<LoopRegistry>() {
        reg.heartbeat(name);
    }
}

/// CAP / 外层退出单点留痕（§4.2）：settings + system 事件 + registry + emit。
pub fn record_loop_stop(app: &AppHandle, name: &str, detail: &str) {
    log::error!("后台循环 {name} 停机：{detail}");
    let restarts = app
        .try_state::<LoopRegistry>()
        .map(|r| r.mark_stopped(name, detail))
        .unwrap_or(0);
    let at = crate::memory::clock::now_iso();
    let payload = serde_json::json!({
        "state": "stopped",
        "at": at,
        "detail": detail,
        "restarts": restarts,
    });
    if let Some(store) = app.try_state::<MemoryStore>() {
        if let Ok(conn) = store.write_guard() {
            let _ =
                crate::memory::db::set_setting(&conn, &loop_status_key(name), &payload.to_string());
            let content = serde_json::json!({
                "loop": name,
                "event": "stopped",
                "detail": detail,
                "restarts": restarts,
            })
            .to_string();
            let _ = crate::memory::db::add_event(&conn, "system", &content);
        }
    }
    let _ = app.emit(
        "loop:stopped",
        serde_json::json!({ "name": name, "detail": detail, "restarts": restarts }),
    );
}

fn autorestart_enabled(app: &AppHandle) -> bool {
    let Some(store) = app.try_state::<MemoryStore>() else {
        return false;
    };
    let Ok(conn) = store.write_guard() else {
        return false;
    };
    matches!(
        crate::memory::db::get_setting(&conn, SETTING_AUTORESTART)
            .ok()
            .flatten()
            .as_deref(),
        Some("on")
    )
}

/// D1+D2：开关开着且本进程该 name 尚未复活过 → 立即允许再起。
/// 调用方在返回 true 后**立刻**再调一次本模块的 `spawn`（不追溯、无冷却）。
pub fn maybe_autorestart(app: &AppHandle, name: &'static str) -> bool {
    if !autorestart_enabled(app) {
        return false;
    }
    let Some(reg) = app.try_state::<LoopRegistry>() else {
        return false;
    };
    if !reg.try_consume_restart(name) {
        return false;
    }
    let _ = app.emit("loop:restarted", serde_json::json!({ "name": name }));
    true
}

/// CAP 停机：留痕；若应复活返回 true（调用方立即再 spawn）。
pub fn on_loop_cap(app: &AppHandle, name: &'static str, detail: &str) -> bool {
    record_loop_stop(app, name, detail);
    maybe_autorestart(app, name)
}
