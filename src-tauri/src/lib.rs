pub mod lunar;
mod storage;
pub mod xemngay;

use tauri::{Manager, WebviewWindow, WindowEvent};
use tauri_plugin_window_state::StateFlags;

pub const WIDGETS: [&str; 3] = ["widget-calendar", "widget-tearoff", "widget-reminder"];

#[tauri::command]
fn hide_widget(window: WebviewWindow) -> Result<(), String> {
    window.hide().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_pinned(window: WebviewWindow) -> Result<bool, String> {
    window.is_always_on_top().map_err(|e| e.to_string())
}

#[tauri::command]
fn set_pinned(window: WebviewWindow, pinned: bool) -> Result<(), String> {
    window.set_always_on_top(pinned).map_err(|e| e.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            for label in WIDGETS {
                if let Some(window) = app.get_webview_window(label) {
                    let _ = window.show();
                }
            }
        }))
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(StateFlags::POSITION | StateFlags::SIZE)
                .build(),
        )
        .plugin(tauri_plugin_notification::init())
        .on_window_event(|window, event| {
            // Đóng widget chỉ ẩn xuống khay; thoát hẳn qua menu tray.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            hide_widget,
            get_pinned,
            set_pinned
        ])
        .run(tauri::generate_context!())
        .expect("không khởi động được ứng dụng");
}
