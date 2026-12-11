//! Tạo các cửa sổ widget.

use crate::win32;
use tauri::{AppHandle, WebviewWindow, WebviewWindowBuilder};

/// Biến mà WebView2 đọc để thêm tham số cho trình duyệt, áp cho mọi cửa sổ.
const BROWSER_ARGUMENTS: &str = "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS";
const SOFTWARE_RENDERING: &str = "--disable-gpu";

fn browser_arguments(existing: Option<&str>) -> String {
    let mut arguments: Vec<&str> = existing.unwrap_or_default().split_whitespace().collect();
    if !arguments.contains(&SOFTWARE_RENDERING) {
        arguments.push(SOFTWARE_RENDERING);
    }
    arguments.join(" ")
}

/// Widget gần như đứng yên: vẽ bằng CPU tốn ít hơn hẳn so với giữ tiến trình GPU
/// (ADR 0004). Phải gọi trước khi tạo cửa sổ đầu tiên.
pub fn use_software_rendering() {
    let existing = std::env::var(BROWSER_ARGUMENTS).ok();
    std::env::set_var(BROWSER_ARGUMENTS, browser_arguments(existing.as_deref()));
}

/// Chặn menu Alt của một cửa sổ (xem `win32::block_alt_menu`).
pub fn block_alt_menu(window: &WebviewWindow) -> tauri::Result<()> {
    let target = window.clone();
    window.run_on_main_thread(move || {
        let result = target
            .hwnd()
            .map_err(|e| e.to_string())
            .and_then(|hwnd| win32::block_alt_menu(hwnd.0 as isize));
        if let Err(e) = result {
            eprintln!("{}: {e}", target.label());
        }
    })
}

/// Tạo cửa sổ `label` đã khai trong `tauri.conf.json`; chưa hiện.
pub fn create(app: &AppHandle, label: &str) -> tauri::Result<()> {
    let config = app.config().app.windows.iter().find(|w| w.label == label);
    let Some(config) = config else {
        return Err(tauri::Error::WindowNotFound);
    };
    let window = WebviewWindowBuilder::from_config(app, config)?.build()?;
    block_alt_menu(&window)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn software_rendering_is_added_without_dropping_other_browser_arguments() {
        assert_eq!(browser_arguments(None), "--disable-gpu");
        assert_eq!(
            browser_arguments(Some("--remote-debugging-port=9333 ")),
            "--remote-debugging-port=9333 --disable-gpu"
        );
        assert_eq!(browser_arguments(Some("--disable-gpu")), "--disable-gpu");
    }
}
