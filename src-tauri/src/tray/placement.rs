//! 主窗口初始摆放与几何设置解析（纯逻辑，可无 Tauri 上下文单测）。

/// 首次打开占主屏可用区域（不含菜单栏 / 程序坞）的比例，并居中。
const DEFAULT_SCREEN_FRACTION: f64 = 0.8;
/// 恢复位置时，至少这么多物理像素落在某块屏幕上才算「还在屏幕里」。
const MIN_VISIBLE_PX: i32 = 48;
/// 上次拖动后的外框位置 + 内框大小，物理像素：`X,Y,WIDTHxHEIGHT`。
pub(super) const GEOMETRY_SETTING: &str = "window_geometry_px";
/// 旧键：只存大小。没有位置记录时按这个大小居中。
pub(super) const SIZE_SETTING: &str = "window_size_px";

/// 窗口外框相对内框的装饰开销（标题栏/边框），物理像素。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct FrameChrome {
    pub(super) width: u32,
    pub(super) height: u32,
}

/// 主窗口外框左上角 + 内框宽高，物理像素。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct WindowGeometry {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) width: u32,
    pub(super) height: u32,
}

/// 一块屏幕的可用区域（work area），物理像素。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct WorkArea {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) width: u32,
    pub(super) height: u32,
}

/// 设置表里能读到的上次窗口。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SavedPlacement {
    Geometry(WindowGeometry),
    SizeOnly { width: u32, height: u32 },
}

/// "WIDTHxHEIGHT" — the canonical format for the size setting.
pub(super) fn format_size_setting(width: u32, height: u32) -> String {
    format!("{width}x{height}")
}

pub(super) fn parse_size_setting(raw: &str) -> Option<(u32, u32)> {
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
pub(super) fn format_geometry_setting(geo: &WindowGeometry) -> String {
    format!(
        "{},{},{}",
        geo.x,
        geo.y,
        format_size_setting(geo.width, geo.height)
    )
}

pub(super) fn parse_geometry_setting(raw: &str) -> Option<WindowGeometry> {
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
pub(super) fn resolve_placement(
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
