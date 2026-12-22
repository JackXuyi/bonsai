//! L0 — Shell: tray icon + menu, lazy main window.
//!
//! Research constraints (report §3.2/§3.3):
//! - Boot to tray only; never pop a window at startup (top uninstall trigger).
//! - Tray left-click opens the window; the window is created on demand.
//!
//! Dock visibility follows the window: while the face is on screen the app is a
//! regular Dock app; closing the window sends it back to a menu-bar-only
//! resident (Accessory), so it keeps running in the background without a Dock
//! tile or Cmd-Tab entry.

pub mod face_icon;
pub(crate) mod menu;
mod menu_model;
mod placement;
mod webview_fill;

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
use std::time::{Duration, Instant};

use placement::{
    format_geometry_setting, format_size_setting, parse_geometry_setting, parse_size_setting,
    resolve_placement, FrameChrome, SavedPlacement, WindowGeometry, WorkArea, GEOMETRY_SETTING,
    SIZE_SETTING,
};
use tauri::{
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    App, AppHandle, Manager, PhysicalPosition, PhysicalSize, Position, Size, WebviewUrl,
    WebviewWindowBuilder, Window, WindowEvent,
};

/// Floor for drag-resize: Companion 窄窗下限（逻辑像素）。
const MIN_SIZE: (f64, f64) = (360.0, 480.0);
/// 拖动/缩放防抖落盘间隔，避免拖拽过程高频写 SQLite。
const PERSIST_DEBOUNCE: Duration = Duration::from_millis(350);

/// 进程内缓存最近一次有效的可见非最小化窗口几何信息，用于防抖落盘与退出兜底。
#[derive(Default)]
pub struct WindowPlacementState {
    latest: Mutex<Option<WindowGeometry>>,
    last_event: Mutex<Option<Instant>>,
    pending: AtomicBool,
}

pub fn setup(app: &mut App) -> tauri::Result<()> {
    app.manage(WindowPlacementState::default());
    menu::install_state(app.handle());

    let menu = menu::build(app.handle())?;

    TrayIconBuilder::with_id(face_icon::TRAY_ID)
        .icon(tauri::image::Image::from_bytes(include_bytes!(
            "../../icons/tray.png"
        ))?)
        // White glyph on transparent; macOS tints via template (menu bar light/dark).
        // L7 角色彩色帧经 tray_set_face_icon 时改为非 template。
        .icon_as_template(true)
        .tooltip("bonsai — 安静地生长")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| menu::on_event(app, event.id.as_ref()))
        .on_tray_icon_event(|tray, event| {
            match event {
                // 左键开窗。右键不要在这里重建菜单：macOS 会先弹出菜单，
                // 点击事件排到嵌套循环里才处理，这时 set_menu 会让菜单闪一下。
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } => show_main_window(tray.app_handle()),
                // 指针进入图标时菜单还没打开，这时刷新最近对话是安全的。
                TrayIconEvent::Enter { .. } => {
                    let _ = menu::refresh(tray.app_handle());
                }
                _ => {}
            }
        })
        .build(app)?;

    Ok(())
}

/// Show the face and hand the app back its Dock tile.
pub fn show_main_window(app: &AppHandle) {
    // Dock policy has to switch before the window is built/raised, otherwise
    // macOS keeps the window out of the Dock and Cmd-Tab list.
    set_dock_visible(app, true);
    // Coming back from Accessory does not auto-activate, so the face would open
    // behind the frontmost app.
    #[cfg(target_os = "macos")]
    let _ = app.show();

    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        webview_fill::watch_main_webview(app);
        // The window-open breakpoint (plan-morph.md §3.5): the frontend
        // drains the pending growth announcements here, never proactively.
        use tauri::Emitter;
        let _ = app.emit("window:shown", ());
    } else if let Ok(win) = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
        .title("bonsai")
        // 先藏起来，摆好物理像素的位置和大小再显示，避免默认小窗闪一下。
        .visible(false)
        .resizable(true)
        .min_inner_size(MIN_SIZE.0, MIN_SIZE.1)
        .build()
    {
        apply_initial_placement(app, &win);
        let _ = win.show();
        let _ = win.set_focus();
        webview_fill::watch_main_webview(app);
    }
}

/// 统一处理主窗口事件：拦截关闭转后台、并在拖动/缩放停止后防抖落盘几何位置。
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    if window.label() != "main" {
        return;
    }
    match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide_main_window(window.app_handle());
        }
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
            if matches!(event, WindowEvent::Resized(_)) {
                webview_fill::fill_main_webview(window.app_handle());
            }
            record_live_geometry_and_schedule(window);
        }
        WindowEvent::Focused(true) => {
            webview_fill::watch_main_webview(window.app_handle());
        }
        WindowEvent::Destroyed => {
            persist_window_geometry(window.app_handle());
        }
        _ => {}
    }
}

/// Closing the window means "run in the background": hide it and drop the Dock
/// icon so only the menu-bar tray remains. The process keeps running.
pub fn hide_main_window(app: &AppHandle) {
    persist_window_geometry(app);
    webview_fill::stop_watch();
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }
    set_dock_visible(app, false);
    // 关窗后用户下一步常是右键托盘；此时菜单未打开，可以安全重建。
    let _ = menu::refresh(app);
}

/// Save the current window position and size (physical px) so the next
/// process start restores what the user dragged it to. Silent best-effort:
/// a locked DB or a missing window must never break hide/quit.
pub fn persist_window_geometry(app: &AppHandle) {
    let geometry = match snapshot_live_geometry(app) {
        Some(live) => {
            cache_geometry(app, live);
            live
        }
        None => match cached_geometry(app) {
            Some(cached) => cached,
            None => return,
        },
    };
    write_window_geometry(app, &geometry);
}

/// Toggle the Dock tile / Cmd-Tab entry. No-op off macOS, where the Dock does
/// not exist and the tray alone is the background affordance.
#[cfg(target_os = "macos")]
pub fn set_dock_visible(app: &AppHandle, visible: bool) {
    let policy = if visible {
        tauri::ActivationPolicy::Regular
    } else {
        tauri::ActivationPolicy::Accessory
    };
    let _ = app.set_activation_policy(policy);
}

#[cfg(not(target_os = "macos"))]
pub fn set_dock_visible(_app: &AppHandle, _visible: bool) {}

fn snapshot_live_geometry(app: &AppHandle) -> Option<WindowGeometry> {
    let win = app.get_webview_window("main")?;
    if !win.is_visible().unwrap_or(false) || win.is_minimized().unwrap_or(false) {
        return None;
    }
    let size = win.inner_size().ok()?;
    let pos = win.outer_position().ok()?;
    if size.width == 0 || size.height == 0 {
        return None;
    }
    Some(WindowGeometry {
        x: pos.x,
        y: pos.y,
        width: size.width,
        height: size.height,
    })
}

fn cache_geometry(app: &AppHandle, geo: WindowGeometry) {
    if let Some(state) = app.try_state::<WindowPlacementState>() {
        if let Ok(mut guard) = state.latest.lock() {
            *guard = Some(geo);
        }
    }
}

fn cached_geometry(app: &AppHandle) -> Option<WindowGeometry> {
    let state = app.try_state::<WindowPlacementState>()?;
    state.latest.lock().ok().and_then(|g| *g)
}

fn record_live_geometry_and_schedule(window: &Window) {
    let app = window.app_handle();
    let Some(geo) = snapshot_live_geometry(app) else {
        return;
    };
    let Some(state) = app.try_state::<WindowPlacementState>() else {
        return;
    };
    if let Ok(mut guard) = state.latest.lock() {
        *guard = Some(geo);
    }
    if let Ok(mut last) = state.last_event.lock() {
        *last = Some(Instant::now());
    }
    if state.pending.swap(true, Ordering::AcqRel) {
        return;
    }
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            let sleep_for = {
                let Some(state) = handle.try_state::<WindowPlacementState>() else {
                    return;
                };
                let last = state.last_event.lock().ok().and_then(|g| *g);
                let Some(last) = last else {
                    state.pending.store(false, Ordering::Release);
                    return;
                };
                let elapsed = last.elapsed();
                if elapsed >= PERSIST_DEBOUNCE {
                    state.pending.store(false, Ordering::Release);
                    break;
                }
                PERSIST_DEBOUNCE.saturating_sub(elapsed)
            };
            tokio::time::sleep(sleep_for).await;
        }
        let persist_handle = handle.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || {
            persist_window_geometry(&persist_handle);
        })
        .await;
    });
}

fn write_window_geometry(app: &AppHandle, geometry: &WindowGeometry) {
    if let Some(store) = app.try_state::<crate::memory::MemoryStore>() {
        if let Ok(conn) = store.inner().write_guard() {
            let _ = crate::memory::db::set_setting(
                &conn,
                GEOMETRY_SETTING,
                &format_geometry_setting(geometry),
            );
            // 尺寸键继续写，旧版本仍能读到上次大小。
            let _ = crate::memory::db::set_setting(
                &conn,
                SIZE_SETTING,
                &format_size_setting(geometry.width, geometry.height),
            );
        }
    }
}

/// 首次创建窗口时摆放：有上次位置就恢复；只有旧的大小记录就按那个大小居中；
/// 都没有则占主屏可用区域 80% 并居中。
fn apply_initial_placement(app: &AppHandle, win: &tauri::WebviewWindow) {
    let (primary, monitors) = monitor_work_areas(app);
    let chrome = frame_chrome(win);
    let Some(geo) = resolve_placement(saved_placement(app), primary, &monitors, chrome) else {
        let _ = win.center();
        return;
    };
    // 先移动再改尺寸，确保多屏不同 DPI 下 set_size 使用目标屏幕的 scale_factor；
    // 尺寸生效后再对齐一次外框位置，避免 DPI 切换导致偏移。
    let _ = win.set_position(Position::Physical(PhysicalPosition::new(geo.x, geo.y)));
    let _ = win.set_size(Size::Physical(PhysicalSize::new(geo.width, geo.height)));
    let _ = win.set_position(Position::Physical(PhysicalPosition::new(geo.x, geo.y)));
    cache_geometry(app, geo);
}

fn frame_chrome(win: &tauri::WebviewWindow) -> FrameChrome {
    let (Ok(outer), Ok(inner)) = (win.outer_size(), win.inner_size()) else {
        return FrameChrome::default();
    };
    FrameChrome {
        width: outer.width.saturating_sub(inner.width),
        height: outer.height.saturating_sub(inner.height),
    }
}

fn monitor_work_areas(app: &AppHandle) -> (Option<WorkArea>, Vec<WorkArea>) {
    let primary = app
        .primary_monitor()
        .ok()
        .flatten()
        .as_ref()
        .map(work_area_of);
    let monitors = app
        .available_monitors()
        .ok()
        .map(|list| list.iter().map(work_area_of).collect())
        .unwrap_or_default();
    (primary, monitors)
}

fn work_area_of(monitor: &tauri::Monitor) -> WorkArea {
    let area = monitor.work_area();
    WorkArea {
        x: area.position.x,
        y: area.position.y,
        width: area.size.width,
        height: area.size.height,
    }
}

fn saved_placement(app: &AppHandle) -> Option<SavedPlacement> {
    let store = app.try_state::<crate::memory::MemoryStore>()?;
    let conn = store.inner().write_guard().ok()?;
    if let Some(raw) = crate::memory::db::get_setting(&conn, GEOMETRY_SETTING)
        .ok()
        .flatten()
    {
        if let Some(geo) = parse_geometry_setting(&raw) {
            return Some(SavedPlacement::Geometry(geo));
        }
    }
    let raw = crate::memory::db::get_setting(&conn, SIZE_SETTING).ok()??;
    let (width, height) = parse_size_setting(&raw)?;
    Some(SavedPlacement::SizeOnly { width, height })
}
