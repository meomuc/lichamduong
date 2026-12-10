mod commands;
pub mod lunar;
mod reminders;
mod state;
mod storage;
mod tray;
mod windows;
mod worker;
pub mod xemngay;

use commands::DetailService;
use reminders::ReminderStore;
use state::AppState;
use std::sync::Mutex;
use tauri::{Manager, WindowEvent};
use tauri_plugin_window_state::StateFlags;

pub fn run() {
    tauri::Builder::default()
        // Phải đăng ký đầu tiên: lần mở thứ hai chỉ hiện lại các widget.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            windows::show_all(app);
        }))
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(StateFlags::POSITION | StateFlags::SIZE)
                .build(),
        )
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            app.manage(Mutex::new(AppState::new(chrono::Local::now().date_naive())));
            app.manage(Mutex::new(ReminderStore::load(
                data_dir.join("reminders.json"),
            )));
            app.manage(DetailService {
                cache_dir: data_dir.join("cache"),
                client: xemngay::http_client()?,
            });
            // Cửa sổ chỉ được tạo sau khi state đã đăng ký, nếu không giao diện
            // có thể gọi lệnh quá sớm (`create: false` trong tauri.conf.json).
            windows::create_all(app.handle())?;
            tray::create(app)?;
            windows::restore_pins(app.handle());
            worker::start(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            // Đóng widget chỉ ẩn xuống khay; thoát hẳn qua menu tray.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if let Some(webview) = window.app_handle().get_webview_window(window.label()) {
                    windows::hide(&webview);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            windows::hide_widget,
            windows::get_pinned,
            windows::set_pinned,
            commands::get_selection,
            commands::select_date,
            commands::get_day_detail,
            commands::get_calendar,
            commands::list_reminders,
            commands::add_reminder,
            commands::update_reminder,
            commands::delete_reminder,
            commands::set_reminder_done,
        ])
        .run(tauri::generate_context!())
        .expect("không khởi động được ứng dụng");
}
