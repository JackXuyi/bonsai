//! 应用升级辅助（plan-app-updater/v1）。
//! 检查/下载/安装由 `tauri-plugin-updater` 承担；此处仅放白名单降级打开 Releases。

/// 公开 Release 页（与 `tauri.conf.json` updater endpoints 同源仓库）。
pub const RELEASES_URL: &str = "https://github.com/JackXuyi/bonsai/releases";

/// 在系统浏览器打开 GitHub Releases（手动下载降级路径）。
#[tauri::command]
pub fn open_releases_page() -> Result<(), String> {
    crate::mcp_oauth::browser::open_url(RELEASES_URL)
}

#[cfg(test)]
mod tests {
    #[test]
    fn releases_url_is_https_github() {
        assert!(super::RELEASES_URL.starts_with("https://github.com/JackXuyi/bonsai/"));
    }
}
