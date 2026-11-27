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

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
use std::time::{Duration, Instant};

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    App, AppHandle, Manager, PhysicalPosition, PhysicalSize, Position, Size, WebviewUrl,
    WebviewWindowBuilder, Window, WindowEvent,
};

/// Floor for drag-resize: Companion 窄窗下限（逻辑像素）。
const MIN_SIZE: (f64, f64) = (360.0, 480.0);
/// 首次打开占主屏可用区域（不含菜单栏 / 程序坞）的比例，并居中。
const DEFAULT_SCREEN_FRACTION: f64 = 0.8;
/// 恢复位置时，至少这么多物理像素落在某块屏幕上才算「还在屏幕里」。
const MIN_VISIBLE_PX: i32 = 48;
/// 拖动/缩放防抖落盘间隔，避免拖拽过程高频写 SQLite。
const PERSIST_DEBOUNCE: Duration = Duration::from_millis(350);
/// 上次拖动后的外框位置 + 内框大小，物理像素：`X,Y,WIDTHxHEIGHT`。
const GEOMETRY_SETTING: &str = "window_geometry_px";
/// 旧键：只存大小。没有位置记录时按这个大小居中。
const SIZE_SETTING: &str = "window_size_px";

/// 窗口外框相对内框的装饰开销（标题栏/边框），物理像素。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct FrameChrome {
    width: u32,
    height: u32,
}

/// 进程内缓存最近一次有效的可见非最小化窗口几何信息，用于防抖落盘与退出兜底。
#[derive(Default)]
pub struct WindowPlacementState {
    latest: Mutex<Option<WindowGeometry>>,
    last_event: Mutex<Option<Instant>>,
    pending: AtomicBool,
}

/// 主窗口外框左上角 + 内框宽高，物理像素。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WindowGeometry {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

/// 一块屏幕的可用区域（work area），物理像素。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WorkArea {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

/// 设置表里能读到的上次窗口。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SavedPlacement {
    Geometry(WindowGeometry),
    SizeOnly { width: u32, height: u32 },
}

pub fn setup(app: &mut App) -> tauri::Result<()> {
    app.manage(WindowPlacementState::default());

    let show = MenuItem::with_id(app, "show", "Show bonsai", true, None::<&str>)?;
    let hide = MenuItem::with_id(app, "hide", "Hide to tray", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &hide, &quit])?;

    TrayIconBuilder::with_id("bonsai-tray")
        .icon(tauri::image::Image::from_bytes(include_bytes!(
            "../icons/tray.png"
        ))?)
        .tooltip("bonsai — growing quietly")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main_window(app),
            "hide" => hide_main_window(app),
            "quit" => {
                // Last chance to remember the size: the window may still be
                // open when the user quits from the tray.
                persist_window_geometry(app);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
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
            record_live_geometry_and_schedule(window);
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
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }
    set_dock_visible(app, false);
}

/// 读取当前可见且未最小化的主窗口几何信息；不可用时返回 None。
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

/// "WIDTHxHEIGHT" — the canonical format for the size setting.
fn format_size_setting(width: u32, height: u32) -> String {
    format!("{width}x{height}")
}

fn parse_size_setting(raw: &str) -> Option<(u32, u32)> {
    let (w, h) = raw.split_once('x')?;
    let w = w.trim().parse::<u32>().ok()?;
    let h = h.trim().parse::<u32>().ok()?;
    // Reject nonsense (zero / absurd) so a corrupt setting falls back to
    // the default instead of a 1×1 window.
    if w == 0 || h == 0 || w > 20_000 || h > 20_000 {
        return None;
    }
    Some((w, h))
}

/// `X,Y,WIDTHxHEIGHT` — physical px. X/Y may be negative (monitor left of primary).
fn format_geometry_setting(geo: &WindowGeometry) -> String {
    format!(
        "{},{},{}",
        geo.x,
        geo.y,
        format_size_setting(geo.width, geo.height)
    )
}

fn parse_geometry_setting(raw: &str) -> Option<WindowGeometry> {
    let mut parts = raw.split(',');
    let x = parts.next()?.trim().parse::<i32>().ok()?;
    let y = parts.next()?.trim().parse::<i32>().ok()?;
    let size = parts.next()?.trim();
    if parts.next().is_some() {
        return None;
    }
    if x.abs() > 100_000 || y.abs() > 100_000 {
        return None;
    }
    let (width, height) = parse_size_setting(size)?;
    Some(WindowGeometry {
        x,
        y,
        width,
        height,
    })
}

/// 决定新建窗口的物理像素位置。
///
/// - 没有记录：主屏可用区域的 80%（按外框算），居中。
/// - 只有大小：按该大小在主屏居中（超出可用区域则缩小到可用区域）。
/// - 有位置：仍落在某块屏幕上就原样恢复；完全跑出屏幕则在主屏居中。
fn resolve_placement(
    saved: Option<SavedPlacement>,
    primary: Option<WorkArea>,
    monitors: &[WorkArea],
    chrome: FrameChrome,
) -> Option<WindowGeometry> {
    let primary = primary.or_else(|| monitors.first().copied())?;
    match saved {
        Some(SavedPlacement::Geometry(geo)) if on_any_screen(&geo, primary, monitors) => Some(geo),
        Some(SavedPlacement::Geometry(geo)) => {
            Some(center_size_on(primary, geo.width, geo.height, chrome))
        }
        Some(SavedPlacement::SizeOnly { width, height }) => {
            Some(center_size_on(primary, width, height, chrome))
        }
        None => Some(default_centered(primary, chrome)),
    }
}

fn default_centered(area: WorkArea, chrome: FrameChrome) -> WindowGeometry {
    let (outer_w, outer_h) = scaled_size(area.width, area.height, DEFAULT_SCREEN_FRACTION);
    let inner_w = outer_w.saturating_sub(chrome.width).max(1);
    let inner_h = outer_h.saturating_sub(chrome.height).max(1);
    let actual_outer_w = inner_w.saturating_add(chrome.width);
    let actual_outer_h = inner_h.saturating_add(chrome.height);
    let (x, y) = center_origin(area, actual_outer_w, actual_outer_h);
    WindowGeometry {
        x,
        y,
        width: inner_w,
        height: inner_h,
    }
}

fn center_size_on(area: WorkArea, width: u32, height: u32, chrome: FrameChrome) -> WindowGeometry {
    let max_inner_w = area.width.saturating_sub(chrome.width).max(1);
    let max_inner_h = area.height.saturating_sub(chrome.height).max(1);
    let inner_w = width.clamp(1, max_inner_w);
    let inner_h = height.clamp(1, max_inner_h);
    let outer_w = inner_w.saturating_add(chrome.width);
    let outer_h = inner_h.saturating_add(chrome.height);
    let (x, y) = center_origin(area, outer_w, outer_h);
    WindowGeometry {
        x,
        y,
        width: inner_w,
        height: inner_h,
    }
}

fn scaled_size(work_w: u32, work_h: u32, fraction: f64) -> (u32, u32) {
    let width = ((work_w as f64) * fraction).round() as u32;
    let height = ((work_h as f64) * fraction).round() as u32;
    (
        width.clamp(1, work_w.max(1)),
        height.clamp(1, work_h.max(1)),
    )
}

fn center_origin(area: WorkArea, width: u32, height: u32) -> (i32, i32) {
    let width = width.min(area.width.max(1));
    let height = height.min(area.height.max(1));
    let x = area.x + ((area.width.saturating_sub(width)) / 2) as i32;
    let y = area.y + ((area.height.saturating_sub(height)) / 2) as i32;
    (x, y)
}

fn on_any_screen(geo: &WindowGeometry, primary: WorkArea, monitors: &[WorkArea]) -> bool {
    if monitors.is_empty() {
        overlaps_enough(geo, &primary)
    } else {
        monitors.iter().any(|area| overlaps_enough(geo, area))
    }
}

fn overlaps_enough(geo: &WindowGeometry, area: &WorkArea) -> bool {
    let left = geo.x.max(area.x);
    let top = geo.y.max(area.y);
    let right = span_end(geo.x, geo.width).min(span_end(area.x, area.width));
    let bottom = span_end(geo.y, geo.height).min(span_end(area.y, area.height));
    right.saturating_sub(left) >= MIN_VISIBLE_PX && bottom.saturating_sub(top) >= MIN_VISIBLE_PX
}

fn span_end(origin: i32, length: u32) -> i32 {
    origin.saturating_add(i32::try_from(length).unwrap_or(i32::MAX))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_setting_round_trips() {
        let raw = format_size_setting(1560, 960);
        assert_eq!(raw, "1560x960");
        assert_eq!(parse_size_setting(&raw), Some((1560, 960)));
    }

    #[test]
    fn size_setting_rejects_garbage() {
        assert_eq!(parse_size_setting(""), None);
        assert_eq!(parse_size_setting("1560"), None);
        assert_eq!(parse_size_setting("axb"), None);
        assert_eq!(parse_size_setting("1560 x"), None);
        assert_eq!(parse_size_setting("0x960"), None);
        assert_eq!(parse_size_setting("999999x960"), None);
        // Whitespace around numbers is tolerated.
        assert_eq!(parse_size_setting(" 1560 x 960 "), Some((1560, 960)));
    }

    fn screen(x: i32, y: i32, width: u32, height: u32) -> WorkArea {
        WorkArea {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn geometry_setting_round_trips_negative_origin() {
        let geo = WindowGeometry {
            x: -1920,
            y: 40,
            width: 1200,
            height: 800,
        };
        let raw = format_geometry_setting(&geo);
        assert_eq!(raw, "-1920,40,1200x800");
        assert_eq!(parse_geometry_setting(&raw), Some(geo));
        assert_eq!(parse_geometry_setting(" -1920 , 40 , 1200x800 "), Some(geo));
    }

    #[test]
    fn geometry_setting_rejects_garbage() {
        assert_eq!(parse_geometry_setting(""), None);
        assert_eq!(parse_geometry_setting("10,20"), None);
        assert_eq!(parse_geometry_setting("10,20,0x800"), None);
        assert_eq!(parse_geometry_setting("10,20,800x600,1"), None);
        assert_eq!(parse_geometry_setting("9999999,0,800x600"), None);
    }

    #[test]
    fn first_open_is_eighty_percent_and_centered() {
        let primary = screen(0, 25, 2000, 1000);
        let geo = resolve_placement(None, Some(primary), &[primary], FrameChrome::default()).unwrap();
        assert_eq!(
            geo,
            WindowGeometry {
                x: 200,
                y: 125,
                width: 1600,
                height: 800,
            }
        );
    }

    #[test]
    fn first_open_accounts_for_titlebar_chrome() {
        let primary = screen(0, 50, 2000, 1000);
        let chrome = FrameChrome {
            width: 0,
            height: 56,
        };
        let geo = resolve_placement(None, Some(primary), &[primary], chrome).unwrap();
        assert_eq!(
            geo,
            WindowGeometry {
                x: 200,
                y: 150,
                width: 1600,
                height: 744,
            }
        );
        // 外框高 744 + 56 = 800（刚好屏幕 80%），上下各留 100px。
        assert_eq!(geo.height + chrome.height, 800);
    }

    #[test]
    fn saved_geometry_restores_when_still_on_a_screen() {
        let primary = screen(0, 0, 1920, 1080);
        let secondary = screen(-1920, 0, 1920, 1080);
        let saved = WindowGeometry {
            x: -1600,
            y: 80,
            width: 900,
            height: 700,
        };
        let geo = resolve_placement(
            Some(SavedPlacement::Geometry(saved)),
            Some(primary),
            &[primary, secondary],
            FrameChrome {
                width: 0,
                height: 56,
            },
        )
        .unwrap();
        assert_eq!(geo, saved);
    }

    #[test]
    fn offscreen_geometry_recenters_on_primary() {
        let primary = screen(0, 0, 1440, 900);
        let saved = WindowGeometry {
            x: 8_000,
            y: 8_000,
            width: 720,
            height: 480,
        };
        let geo = resolve_placement(
            Some(SavedPlacement::Geometry(saved)),
            Some(primary),
            &[primary],
            FrameChrome::default(),
        )
        .unwrap();
        assert_eq!(
            geo,
            WindowGeometry {
                x: 360,
                y: 210,
                width: 720,
                height: 480,
            }
        );
    }

    #[test]
    fn legacy_size_only_is_centered() {
        let primary = screen(100, 50, 1000, 800);
        let geo = resolve_placement(
            Some(SavedPlacement::SizeOnly {
                width: 400,
                height: 500,
            }),
            Some(primary),
            &[primary],
            FrameChrome::default(),
        )
        .unwrap();
        assert_eq!(
            geo,
            WindowGeometry {
                x: 400,
                y: 200,
                width: 400,
                height: 500,
            }
        );
    }

    #[test]
    fn center_size_on_accounts_for_chrome_when_clamping_and_centering() {
        let primary = screen(0, 0, 1000, 800);
        let chrome = FrameChrome {
            width: 0,
            height: 60,
        };
        let geo = resolve_placement(
            Some(SavedPlacement::SizeOnly {
                width: 400,
                height: 900,
            }),
            Some(primary),
            &[primary],
            chrome,
        )
        .unwrap();
        assert_eq!(
            geo,
            WindowGeometry {
                x: 300,
                y: 0,
                width: 400,
                height: 740,
            }
        );
    }
}
