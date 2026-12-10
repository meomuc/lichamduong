//! Tạo các cửa sổ widget.

use crate::win32;
use tauri::{AppHandle, WebviewWindow, WebviewWindowBuilder};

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

pub fn create_all(app: &AppHandle) -> tauri::Result<()> {
    for config in &app.config().app.windows {
        let window = WebviewWindowBuilder::from_config(app, config)?.build()?;
        block_alt_menu(&window)?;
    }
    Ok(())
}
