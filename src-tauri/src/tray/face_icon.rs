//! persona-3d L7：托盘随 FaceState 换烘焙 PNG。
//! 仅接受原始 PNG 字节；禁止路径 / URL；失败回落默认 tray.png。

use tauri::{image::Image, AppHandle};
// tray_by_id 经 tray-icon feature 挂在 AppHandle 上。

/// 与 `tray::setup` 中 TrayIconBuilder id 一致。
pub const TRAY_ID: &str = "bonsai-tray";

const MAX_SIDE: u32 = 256;
const MAX_PNG_BYTES: usize = 256 * 1024;
const PNG_MAGIC: &[u8] = &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

const DEFAULT_TRAY_PNG: &[u8] = include_bytes!("../../icons/tray.png");

/// 校验并解码 PNG；供 command 与单测共用。
pub fn decode_tray_png(bytes: &[u8]) -> Result<Image<'static>, String> {
    if bytes.is_empty() {
        return Err("empty png".into());
    }
    if bytes.len() > MAX_PNG_BYTES {
        return Err(format!("png too large: {} > {}", bytes.len(), MAX_PNG_BYTES));
    }
    if bytes.len() < PNG_MAGIC.len() || !bytes.starts_with(PNG_MAGIC) {
        return Err("not a png".into());
    }
    let img = Image::from_bytes(bytes).map_err(|e| format!("png decode: {e}"))?;
    if img.width() == 0 || img.height() == 0 {
        return Err("png zero size".into());
    }
    if img.width() > MAX_SIDE || img.height() > MAX_SIDE {
        return Err(format!(
            "png side too large: {}x{} > {MAX_SIDE}",
            img.width(),
            img.height()
        ));
    }
    Ok(img)
}

fn default_tray_image() -> Result<Image<'static>, String> {
    Image::from_bytes(DEFAULT_TRAY_PNG).map_err(|e| format!("default tray: {e}"))
}

fn apply_icon(app: &AppHandle, img: Image<'static>, as_template: bool) -> Result<(), String> {
    let tray = app
        .tray_by_id(TRAY_ID)
        .ok_or_else(|| "tray icon missing".to_string())?;
    tray.set_icon_with_as_template(Some(img), as_template)
        .map_err(|e| format!("set_icon: {e}"))
}

/// `png = None` 或空 → 回落默认托盘（macOS template）；否则彩色角色图（非 template）。
#[tauri::command]
pub fn tray_set_face_icon(app: AppHandle, png: Option<Vec<u8>>) -> Result<(), String> {
    match png {
        None => {
            let img = default_tray_image()?;
            apply_icon(&app, img, true)
        }
        Some(bytes) if bytes.is_empty() => {
            let img = default_tray_image()?;
            apply_icon(&app, img, true)
        }
        Some(bytes) => match decode_tray_png(&bytes) {
            Ok(img) => apply_icon(&app, img, false),
            Err(e) => {
                // 校验失败：回落默认，并把原因返回给前端日志
                let _ = default_tray_image().and_then(|img| apply_icon(&app, img, true));
                Err(e)
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_and_non_png() {
        assert!(decode_tray_png(&[]).is_err());
        assert!(decode_tray_png(b"not-png").is_err());
        assert!(decode_tray_png(&[0x89, b'P', b'N', b'G']).is_err());
    }

    #[test]
    fn rejects_oversize_buffer() {
        let mut big = PNG_MAGIC.to_vec();
        big.extend(std::iter::repeat(0u8).take(MAX_PNG_BYTES));
        assert!(decode_tray_png(&big).is_err());
    }

    #[test]
    fn accepts_bundled_default_tray() {
        let img = decode_tray_png(DEFAULT_TRAY_PNG).expect("default tray png");
        assert!(img.width() > 0 && img.height() > 0);
        assert!(img.width() <= MAX_SIDE && img.height() <= MAX_SIDE);
    }
}
