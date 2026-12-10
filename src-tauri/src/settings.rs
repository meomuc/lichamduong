//! Lệnh IPC cho cấu hình và cửa sổ Cài đặt.

use crate::behavior::{self, Store};
use crate::commands::lock;
use crate::config::{Config, WIDGET_KEYS};
use crate::menu;
use crate::windows;
use serde::Serialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt;

const SETTINGS: &str = "settings";

#[derive(Serialize)]
pub struct View {
    config: Config,
    /// Lỗi đọc/ghi `settings.json` gần nhất.
    error: Option<String>,
    autostart: bool,
    path: String,
}

#[tauri::command]
pub fn get_config(app: AppHandle) -> View {
    let autostart = app.autolaunch().is_enabled().unwrap_or(false);
    let store = app.state::<Store>();
    let store = lock(&store);
    View {
        config: store.current().clone(),
        error: store.error().map(str::to_string),
        autostart,
        path: store.path().display().to_string(),
    }
}

#[tauri::command]
pub fn update_config(app: AppHandle, patch: Value) -> Result<Config, String> {
    behavior::change(&app, patch)
}

#[tauri::command]
pub fn reload_config(app: AppHandle) -> Result<Config, String> {
    behavior::reload(&app)
}

/// Mở `settings.json` bằng chương trình mặc định của Windows. Đường dẫn do app
/// quyết định, giao diện không truyền vào được.
#[tauri::command]
pub fn open_config_file(app: AppHandle) -> Result<(), String> {
    let path = lock(&app.state::<Store>()).path().to_path_buf();
    std::process::Command::new("explorer.exe")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Không mở được file cấu hình: {e}"))
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<bool, String> {
    let launcher = app.autolaunch();
    let result = if enabled {
        launcher.enable()
    } else {
        launcher.disable()
    };
    result.map_err(|e| format!("Không đổi được khởi động cùng Windows: {e}"))?;
    crate::tray::refresh(&app);
    launcher.is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn fit_height(window: WebviewWindow, height: f64) -> Result<(), String> {
    let Some(key) = behavior::key_of(window.label()) else {
        return Ok(());
    };
    behavior::fit(window.app_handle(), key, height)
}

#[tauri::command]
pub fn hide_widget(window: WebviewWindow) -> Result<(), String> {
    let Some(key) = behavior::key_of(window.label()) else {
        return Ok(());
    };
    let patch = json!({ "widgets": { key: { "visible": false } } });
    behavior::change(window.app_handle(), patch).map(|_| ())
}

#[tauri::command]
pub fn show_widget_menu(window: WebviewWindow) -> Result<(), String> {
    menu::popup(&window).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_settings(app: AppHandle) {
    open(&app, None);
}

fn show(app: &AppHandle, widget: Option<&str>) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(SETTINGS) {
        window.unminimize()?;
        window.show()?;
        window.set_focus()?;
        if let Some(key) = widget {
            app.emit_to(SETTINGS, "settings-focus", key)?;
        }
        return Ok(());
    }
    let url = match widget {
        Some(key) => format!("settings.html?widget={key}"),
        None => "settings.html".to_string(),
    };
    WebviewWindowBuilder::new(app, SETTINGS, WebviewUrl::App(url.into()))
        .title("Cài đặt · Lịch Âm Dương")
        .inner_size(760.0, 560.0)
        .min_inner_size(640.0, 440.0)
        .center()
        .build()
        .and_then(|window| windows::block_alt_menu(&window))
}

pub fn open(app: &AppHandle, widget: Option<&str>) {
    let app = app.clone();
    let widget = widget.and_then(|w| WIDGET_KEYS.into_iter().find(|key| *key == w));
    // Tạo cửa sổ ngay trong lệnh hoặc sự kiện menu làm treo vòng lặp sự kiện trên Windows.
    std::thread::spawn(move || {
        if let Err(e) = show(&app, widget) {
            eprintln!("không mở được Cài đặt: {e}");
        }
    });
}
