mod alarm;
mod behavior;
mod commands;

pub use lunar_core::{alarm_queue, layout, menu_action, pointer, schedule, snap, summary};
pub use lunar_core::{config, fengshui, lunar, observances, reminders, state, storage, xemngay};
mod input;
mod menu;
mod settings;
mod tray;
mod win32;
mod windows;
mod worker;

use behavior::{Applied, Creating, Fitted, Lifted, Pending, Tracker};
use commands::DetailService;
use config::ConfigStore;
use reminders::ReminderStore;
use state::AppState;
use std::path::Path;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, RunEvent, WindowEvent};

/// Đọc `settings.json`; lần đầu thì chuyển vị trí và ghim từ bản cũ sang.
fn load_config(app: &AppHandle, data_dir: &Path) -> ConfigStore {
    let scale_at = |x: i32, y: i32| {
        // Lệch vào trong một chút để cửa sổ sát mép vẫn thuộc đúng màn hình.
        app.monitor_from_point(f64::from(x) + 20.0, f64::from(y) + 20.0)
            .ok()
            .flatten()
            .or_else(|| app.primary_monitor().ok().flatten())
            .map_or(1.0, |m| m.scale_factor())
    };
    ConfigStore::load(data_dir.join("settings.json"), || {
        let read = |name: &str| std::fs::read_to_string(data_dir.join(name)).ok();
        config::migrate(
            read(".window-state.json").as_deref(),
            read("pinned.json").as_deref(),
            scale_at,
        )
    })
}

pub fn run() {
    windows::use_software_rendering();
    tauri::Builder::default()
        // Phải đăng ký đầu tiên: lần mở thứ hai chỉ hiện lại các widget.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            behavior::show_all(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            app.manage(Mutex::new(AppState::new(chrono::Local::now().date_naive())));
            app.manage(Mutex::new(ReminderStore::load(
                data_dir.join("reminders.json"),
            )));
            app.manage(DetailService {
                cache_dir: data_dir.join("cache"),
                client: xemngay::http_client(),
            });
            app.manage(Mutex::new(load_config(app.handle(), &data_dir)));
            app.manage(Applied::default());
            app.manage(Tracker::default());
            app.manage(Fitted::default());
            app.manage(Lifted::default());
            app.manage(Creating::default());
            app.manage(Pending::default());
            app.manage(alarm::Alarm::default());
            // Cửa sổ chỉ được tạo sau khi state đã đăng ký, nếu không giao diện
            // có thể gọi lệnh quá sớm (`create: false` trong tauri.conf.json).
            let config = behavior::current(app.handle());
            for key in config::WIDGET_KEYS {
                if config.widget(key).is_some_and(|w| w.visible) {
                    windows::create(app.handle(), &behavior::label(key))?;
                }
            }
            tray::create(app)?;
            behavior::apply(app.handle(), &config);
            input::start(app.handle().clone());
            worker::start(app.handle().clone());
            Ok(())
        })
        .on_menu_event(|app, event| menu::handle(app, event.id().as_ref()))
        .on_window_event(|window, event| {
            let app = window.app_handle();
            // Cửa sổ báo chỉ đóng bằng nút (chặn Alt+F4).
            if window.label().starts_with(alarm::PREFIX) {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                }
                return;
            }
            // Cửa sổ Cài đặt đóng bình thường.
            let Some(key) = behavior::key_of(window.label()) else {
                return;
            };
            match event {
                // Đóng widget chỉ ẩn xuống khay; thoát hẳn qua menu tray.
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    behavior::change_widget(app, key, serde_json::json!({ "visible": false }));
                }
                WindowEvent::Moved(_) => behavior::moved(app, window.label(), true),
                WindowEvent::Resized(_) => behavior::moved(app, window.label(), false),
                WindowEvent::Focused(false) => behavior::lost_focus(app, key),
                WindowEvent::Destroyed => behavior::destroyed(app, key),
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            settings::get_config,
            settings::update_config,
            settings::reload_config,
            settings::open_config_file,
            settings::set_autostart,
            settings::open_settings,
            alarm::get_alarm,
            alarm::alarm_ready,
            alarm::dismiss_alarm,
            alarm::snooze_alarm,
            settings::fit_height,
            settings::hide_widget,
            settings::show_widget_menu,
            commands::get_selection,
            commands::select_date,
            commands::get_day_detail,
            commands::get_good_days,
            commands::get_age_days,
            commands::get_calendar,
            commands::get_clock_info,
            commands::get_agenda,
            commands::get_observances,
            commands::take_new_reminder,
            commands::add_reminder,
            commands::update_reminder,
            commands::delete_reminder,
            commands::set_reminder_done,
        ])
        .build(tauri::generate_context!())
        .expect("không khởi động được ứng dụng")
        .run(|_app, event| {
            if let RunEvent::ExitRequested { code, api, .. } = event {
                // Tắt hết widget vẫn còn khay và chuông báo; chỉ "Thoát" mới dừng app.
                match code {
                    Some(_) => behavior::exiting(),
                    None => api.prevent_exit(),
                }
            }
        });
}
