//! 主窗口 WebView 铺满内容区。
//!
//! macOS 上 WKWebView 检查器停靠会改原生视图高度；收起后有时不回到窗口大小，
//! 底部露出窗口底色。检查器仍占着旁边空位时不要抢它的布局。
//! 收起检查器不一定触发窗口缩放或聚焦，所以窗口可见期间定期核对一次。

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Manager};

static WATCHING: AtomicBool = AtomicBool::new(false);

/// 检查器关闭后，若 WebView 比内容区矮，把它铺回去。
pub(super) fn fill_main_webview(app: &AppHandle) {
    fill_now(app);
}

/// 窗口显示期间核对 WebView 是否仍铺满。重复调用只启动一次。
pub(super) fn watch_main_webview(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    {
        if WATCHING.swap(true, Ordering::AcqRel) {
            fill_now(app);
            return;
        }
        let handle = app.clone();
        std::thread::spawn(move || {
            while WATCHING.load(Ordering::Acquire) {
                std::thread::sleep(Duration::from_millis(350));
                let visible = handle
                    .get_webview_window("main")
                    .and_then(|win| win.is_visible().ok())
                    .unwrap_or(false);
                if visible {
                    fill_now(&handle);
                }
            }
        });
        fill_now(app);
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
    }
}

pub(super) fn stop_watch() {
    WATCHING.store(false, Ordering::Release);
}

fn fill_now(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    #[cfg(target_os = "macos")]
    {
        let _ = window.with_webview(|webview| unsafe {
            sync_webview_to_content(webview.ns_window(), webview.inner());
        });
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = window;
    }
}

#[cfg(target_os = "macos")]
unsafe fn sync_webview_to_content(
    ns_window: *mut std::ffi::c_void,
    wk_webview: *mut std::ffi::c_void,
) {
    use objc2::rc::Retained;
    use objc2_app_kit::{NSView, NSWindow};

    if ns_window.is_null() || wk_webview.is_null() {
        return;
    }
    let window = unsafe { &*ns_window.cast::<NSWindow>() };
    let Some(mut view) = (unsafe { Retained::retain(wk_webview.cast::<NSView>()) }) else {
        return;
    };
    let Some(content) = window.contentView() else {
        return;
    };
    // 关闭后 WebKit 仍可能把检查器报成可见，所以以它是否还占着空位为准。
    if inspector_visible(&view) && inspector_occupies_gap(&content, &view) {
        return;
    }

    // 检查器可能在 WebView 和内容区之间留下一层容器，沿父链铺满。
    for _ in 0..6 {
        let Some(parent) = (unsafe { view.superview() }) else {
            break;
        };
        let bounds = parent.bounds();
        let frame = view.frame();
        if rect_mismatch(
            (
                frame.origin.x,
                frame.origin.y,
                frame.size.width,
                frame.size.height,
            ),
            (
                bounds.origin.x,
                bounds.origin.y,
                bounds.size.width,
                bounds.size.height,
            ),
        ) {
            log::info!(
                "webview fill: {:.0}x{:.0} -> {:.0}x{:.0}",
                frame.size.width,
                frame.size.height,
                bounds.size.width,
                bounds.size.height
            );
            view.setFrame(bounds);
        }
        if std::ptr::eq(&*parent, &*content) {
            break;
        }
        view = parent;
    }
}

/// 检查器仍占着 WebView 旁边的空位时，不要把页面铺回去。
#[cfg(target_os = "macos")]
fn inspector_occupies_gap(root: &objc2_app_kit::NSView, webview: &objc2_app_kit::NSView) -> bool {
    for sub in &*root.subviews() {
        if std::ptr::eq(&*sub, webview) {
            continue;
        }
        if webview_is_under(&sub, webview) {
            if inspector_occupies_gap(&sub, webview) {
                return true;
            }
            continue;
        }
        let frame = sub.frame();
        if !sub.isHidden() && frame.size.width > 8.0 && frame.size.height > 8.0 {
            return true;
        }
    }
    false
}

#[cfg(target_os = "macos")]
fn webview_is_under(ancestor: &objc2_app_kit::NSView, webview: &objc2_app_kit::NSView) -> bool {
    let mut node = unsafe { webview.superview() };
    while let Some(view) = node {
        if std::ptr::eq(&*view, ancestor) {
            return true;
        }
        node = unsafe { view.superview() };
    }
    false
}

/// 宽高差超过半个点就视为没铺满。
fn rect_mismatch(frame: (f64, f64, f64, f64), bounds: (f64, f64, f64, f64)) -> bool {
    (frame.0 - bounds.0).abs() > 0.5
        || (frame.1 - bounds.1).abs() > 0.5
        || (frame.2 - bounds.2).abs() > 0.5
        || (frame.3 - bounds.3).abs() > 0.5
}

#[cfg(target_os = "macos")]
fn inspector_visible(webview: &objc2_app_kit::NSView) -> bool {
    use objc2::runtime::AnyObject;
    use objc2::{msg_send, sel};

    let object = unsafe { &*std::ptr::from_ref(webview).cast::<AnyObject>() };
    let responds: bool = unsafe { msg_send![object, respondsToSelector: sel!(_inspector)] };
    if !responds {
        return false;
    }
    let inspector: *mut AnyObject = unsafe { msg_send![object, _inspector] };
    if inspector.is_null() {
        return false;
    }
    unsafe { msg_send![&*inspector, isVisible] }
}

#[cfg(test)]
mod tests {
    use super::rect_mismatch;

    #[test]
    fn short_webview_is_a_mismatch() {
        assert!(rect_mismatch(
            (0.0, 0.0, 2011.0, 715.0),
            (0.0, 0.0, 2011.0, 1219.0)
        ));
    }

    #[test]
    fn filled_webview_is_not_a_mismatch() {
        assert!(!rect_mismatch(
            (0.0, 0.0, 2011.0, 1219.0),
            (0.0, 0.0, 2011.0, 1219.0)
        ));
    }
}
