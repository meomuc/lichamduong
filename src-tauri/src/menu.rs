//! Menu khay và menu chuột phải của widget.

use crate::behavior::Pending;
use crate::config::{SKINS, WIDGET_KEYS};
use crate::{behavior, commands, settings, tray};
use lunar_core::menu_action::{parse_action, Action};
use serde_json::{json, Map, Value};
use std::sync::atomic::Ordering;
use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow, Wry};
use tauri_plugin_autostart::ManagerExt;

/// Tên theme trong menu, cùng thứ tự với `SKINS`.
const SKIN_NAMES: [&str; SKINS.len()] = [
    "Đơn giản",
    "Lịch Bloc Hoài Niệm",
    "Thủy Mặc Trung Hoa",
    "Đạo Giáo Trung Hoa",
    "Mật Tông Tây Tạng",
    "Âm Dương Bát Quái",
    "Thiền",
];

pub fn handle(app: &AppHandle, id: &str) {
    let Some(action) = parse_action(id) else {
        return;
    };
    tray::invalidate(app);
    let config = behavior::current(app);
    match action {
        Action::Settings(widget) => settings::open(app, widget),
        Action::ToggleVisible(key) => {
            if let Some(widget) = config.widget(key) {
                behavior::change_widget(app, key, json!({ "visible": !widget.visible }));
            }
        }
        Action::ToggleLock(key) => {
            if let Some(widget) = config.widget(key) {
                behavior::change_widget(app, key, json!({ "locked": !widget.locked }));
            }
        }
        Action::Hide(key) => behavior::change_widget(app, key, json!({ "visible": false })),
        // Đang bật ở bất kỳ widget nào thì tắt hết, để luôn lấy lại được chuột.
        Action::ToggleClickThrough => {
            let on = !config.any_click_through();
            if let Err(e) = behavior::change(app, every_widget("clickThrough", on)) {
                eprintln!("không đổi được bấm xuyên: {e}");
            }
        }
        Action::ShowAll => behavior::show_all(app),
        Action::HideAll => {
            if let Err(e) = behavior::change(app, every_widget("visible", false)) {
                eprintln!("không ẩn được widget: {e}");
            }
        }
        Action::OpenAgenda => open_agenda(app),
        Action::NewAppointment => {
            // Widget đang tắt thì trang chưa nghe được sự kiện: để lại lời nhắn.
            let is_open = behavior::window(app, "reminder").is_some();
            app.state::<Pending>()
                .new_reminder
                .store(!is_open, Ordering::SeqCst);
            open_agenda(app);
            if let Err(e) = commands::apply_selection(app, chrono::Local::now().date_naive()) {
                eprintln!("không chọn được hôm nay: {e}");
            }
            if is_open {
                if let Err(e) = app.emit_to(behavior::label("reminder"), "new-appointment", ()) {
                    eprintln!("new-appointment: {e}");
                }
            }
        }
        Action::ToggleAutostart => {
            let enabled = app.autolaunch().is_enabled().unwrap_or(false);
            if let Err(e) = settings::set_autostart(app.clone(), !enabled) {
                eprintln!("{e}");
            }
        }
        // Chỉ đổi giao diện: vị trí và kích thước widget giữ nguyên.
        Action::Skin(id) => {
            if let Err(e) = behavior::change(app, json!({ "appearance": { "skin": id } })) {
                eprintln!("không đổi được theme: {e}");
            }
        }
        Action::Quit => return app.exit(0),
    }
    tray::refresh(app);
}

/// Bản vá đặt cùng một giá trị cho mọi widget.
fn every_widget(field: &str, value: bool) -> Value {
    let widgets: Map<String, Value> = WIDGET_KEYS
        .iter()
        .map(|key| (key.to_string(), json!({ field: value })))
        .collect();
    json!({ "widgets": widgets })
}

/// Menu con chọn theme, dùng chung cho menu khay và menu chuột phải.
pub fn theme_menu(app: &AppHandle, current: &str) -> tauri::Result<Submenu<Wry>> {
    let theme = Submenu::new(app, "Theme", true)?;
    for (skin, name) in SKINS.iter().zip(SKIN_NAMES) {
        let item = CheckMenuItem::with_id(
            app,
            format!("skin:{skin}"),
            name,
            true,
            current == *skin,
            None::<&str>,
        )?;
        theme.append(&item)?;
    }
    Ok(theme)
}

/// Hiện widget Nhắc nhở và đưa lên trước.
fn open_agenda(app: &AppHandle) {
    let existing = behavior::window(app, "reminder");
    app.state::<Pending>()
        .focus_reminder
        .store(existing.is_none(), Ordering::SeqCst);
    behavior::change_widget(app, "reminder", json!({ "visible": true }));
    if let Some(window) = existing {
        let shown = window.unminimize().and_then(|()| window.set_focus());
        if let Err(e) = shown {
            eprintln!("không mở được widget Nhắc nhở: {e}");
        }
    }
}

/// Menu chuột phải trên một widget.
pub fn popup(window: &WebviewWindow) -> tauri::Result<()> {
    let app = window.app_handle();
    let Some(key) = behavior::key_of(window.label()) else {
        return Ok(());
    };
    let config = behavior::current(app);
    let locked = config.widget(key).is_some_and(|w| w.locked);
    let theme = theme_menu(app, &config.appearance.skin)?;
    let id = |verb: &str| format!("ctx:{key}:{verb}");
    let settings = MenuItem::with_id(app, id("settings"), "Cài đặt…", true, None::<&str>)?;
    let lock = CheckMenuItem::with_id(app, id("lock"), "Khóa vị trí", true, locked, None::<&str>)?;
    let hide = MenuItem::with_id(app, id("hide"), "Ẩn widget", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let items: [&dyn IsMenuItem<_>; 5] = [&theme, &lock, &hide, &separator, &settings];
    window.popup_menu(&Menu::with_items(app, &items)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_switch_covers_every_widget() {
        let patch = every_widget("visible", false);
        let widgets = patch["widgets"].as_object().unwrap();
        assert_eq!(widgets.len(), WIDGET_KEYS.len());
        assert!(widgets.values().all(|w| w["visible"] == false));
    }
}
