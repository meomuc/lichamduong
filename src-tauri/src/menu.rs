//! Menu khay và menu chuột phải của widget.

use crate::behavior::Pending;
use crate::config::{SKINS, WIDGET_KEYS};
use crate::{behavior, commands, settings, tray};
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

#[derive(Debug, PartialEq, Eq)]
pub enum Action<'a> {
    Settings(Option<&'a str>),
    ToggleVisible(&'a str),
    ToggleLock(&'a str),
    Hide(&'a str),
    ToggleClickThrough,
    ShowAll,
    HideAll,
    OpenAgenda,
    NewAppointment,
    ToggleAutostart,
    Skin(&'a str),
    Quit,
}

pub fn parse_action(id: &str) -> Option<Action<'_>> {
    let widget = |key: &'_ str| WIDGET_KEYS.contains(&key);
    let mut parts = id.split(':');
    let parts = [parts.next(), parts.next(), parts.next()];
    match parts {
        [Some("skin"), Some(id), None] if SKINS.contains(&id) => Some(Action::Skin(id)),
        [Some("tray"), Some("quit"), None] => Some(Action::Quit),
        [Some("tray"), Some("show-all"), None] => Some(Action::ShowAll),
        [Some("tray"), Some("hide-all"), None] => Some(Action::HideAll),
        [Some("tray"), Some("next"), None] | [Some("tray"), Some("today"), Some(_)] => {
            Some(Action::OpenAgenda)
        }
        [Some("tray"), Some("new"), None] => Some(Action::NewAppointment),
        [Some("tray"), Some("autostart"), None] => Some(Action::ToggleAutostart),
        [Some("tray"), Some("settings"), None] => Some(Action::Settings(None)),
        [Some("tray"), Some("about"), None] => Some(Action::Settings(Some("about"))),
        [Some("tray"), Some("donate"), None] => Some(Action::Settings(Some("donate"))),
        [Some("tray"), Some("click-through"), None] => Some(Action::ToggleClickThrough),
        [Some("tray"), Some("toggle"), Some(key)] if widget(key) => {
            Some(Action::ToggleVisible(key))
        }
        [Some("ctx"), Some(key), Some(verb)] if widget(key) => match verb {
            "settings" => Some(Action::Settings(Some(key))),
            "lock" => Some(Action::ToggleLock(key)),
            "hide" => Some(Action::Hide(key)),
            _ => None,
        },
        _ => None,
    }
}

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
    fn menu_ids_map_to_actions() {
        assert_eq!(parse_action("tray:quit"), Some(Action::Quit));
        assert_eq!(parse_action("tray:show-all"), Some(Action::ShowAll));
        assert_eq!(parse_action("tray:hide-all"), Some(Action::HideAll));
        assert_eq!(parse_action("tray:settings"), Some(Action::Settings(None)));
        assert_eq!(
            parse_action("tray:about"),
            Some(Action::Settings(Some("about")))
        );
        assert_eq!(
            parse_action("tray:donate"),
            Some(Action::Settings(Some("donate")))
        );
        assert_eq!(
            parse_action("tray:click-through"),
            Some(Action::ToggleClickThrough)
        );
        assert_eq!(
            parse_action("tray:toggle:tearoff"),
            Some(Action::ToggleVisible("tearoff"))
        );
        assert_eq!(
            parse_action("ctx:calendar:settings"),
            Some(Action::Settings(Some("calendar")))
        );
        assert_eq!(
            parse_action("ctx:reminder:lock"),
            Some(Action::ToggleLock("reminder"))
        );
        assert_eq!(
            parse_action("ctx:reminder:hide"),
            Some(Action::Hide("reminder"))
        );
    }

    #[test]
    fn quick_actions_map_to_actions() {
        assert_eq!(parse_action("tray:new"), Some(Action::NewAppointment));
        assert_eq!(parse_action("tray:next"), Some(Action::OpenAgenda));
        assert_eq!(parse_action("tray:today:3"), Some(Action::OpenAgenda));
        assert_eq!(
            parse_action("tray:autostart"),
            Some(Action::ToggleAutostart)
        );
    }

    #[test]
    fn theme_items_only_accept_known_themes() {
        assert_eq!(parse_action("skin:bloc"), Some(Action::Skin("bloc")));
        assert_eq!(parse_action("skin:inkwash"), Some(Action::Skin("inkwash")));
        assert_eq!(parse_action("skin:taoist"), Some(Action::Skin("taoist")));
        assert_eq!(parse_action("skin:neon"), None);
    }

    #[test]
    fn one_switch_covers_every_widget() {
        let patch = every_widget("visible", false);
        let widgets = patch["widgets"].as_object().unwrap();
        assert_eq!(widgets.len(), WIDGET_KEYS.len());
        assert!(widgets.values().all(|w| w["visible"] == false));
    }

    #[test]
    fn unknown_ids_and_widgets_are_ignored() {
        assert_eq!(parse_action("tray:toggle:other"), None);
        assert_eq!(parse_action("ctx:other:hide"), None);
        assert_eq!(parse_action("copy"), None);
    }
}
