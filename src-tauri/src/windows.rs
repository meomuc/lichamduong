//! Hiển thị, ẩn và ghim các cửa sổ widget.

use crate::storage::write_atomic;
use crate::tray;
use std::collections::BTreeSet;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, WebviewWindow, WebviewWindowBuilder};

/// (label cửa sổ, tên trong menu khay)
pub const WIDGETS: [(&str, &str); 3] = [
    ("widget-calendar", "Lịch tổng quan"),
    ("widget-tearoff", "Tờ lịch"),
    ("widget-reminder", "Nhắc nhở"),
];

pub fn create_all(app: &AppHandle) -> tauri::Result<()> {
    for config in &app.config().app.windows {
        WebviewWindowBuilder::from_config(app, config)?.build()?;
    }
    Ok(())
}

fn set_visible(window: &WebviewWindow, visible: bool) {
    let result = if visible {
        // Widget không có nút trên taskbar nên phải tự khôi phục nếu bị thu nhỏ (Win+M).
        window
            .unminimize()
            .and_then(|()| window.show())
            .and_then(|()| window.set_focus())
    } else {
        window.hide()
    };
    if let Err(e) = result {
        eprintln!("không đổi được trạng thái {}: {e}", window.label());
    }
}

pub fn toggle(app: &AppHandle, label: &str) {
    if let Some(window) = app.get_webview_window(label) {
        set_visible(&window, !window.is_visible().unwrap_or(false));
        tray::sync(app);
    }
}

pub fn hide(window: &WebviewWindow) {
    set_visible(window, false);
    tray::sync(window.app_handle());
}

pub fn show_all(app: &AppHandle) {
    for (label, _) in WIDGETS {
        if let Some(window) = app.get_webview_window(label) {
            set_visible(&window, true);
        }
    }
    tray::sync(app);
}

fn pins_file(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map(|dir| dir.join("pinned.json"))
        .map_err(|e| e.to_string())
}

fn read_pins(app: &AppHandle) -> BTreeSet<String> {
    pins_file(app)
        .ok()
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn restore_pins(app: &AppHandle) {
    for label in read_pins(app) {
        if let Some(window) = app.get_webview_window(&label) {
            if let Err(e) = window.set_always_on_top(true) {
                eprintln!("không ghim lại được {label}: {e}");
            }
        }
    }
}

#[tauri::command]
pub fn hide_widget(window: WebviewWindow) {
    hide(&window);
}

#[tauri::command]
pub fn get_pinned(window: WebviewWindow) -> Result<bool, String> {
    window.is_always_on_top().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_pinned(window: WebviewWindow, pinned: bool) -> Result<(), String> {
    window
        .set_always_on_top(pinned)
        .map_err(|e| e.to_string())?;
    let app = window.app_handle();
    let mut pins = read_pins(app);
    if pinned {
        pins.insert(window.label().to_string());
    } else {
        pins.remove(window.label());
    }
    let bytes = serde_json::to_vec(&pins).map_err(|e| e.to_string())?;
    write_atomic(&pins_file(app)?, &bytes).map_err(|e| format!("Không lưu được ghim: {e}"))
}
