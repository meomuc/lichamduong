//! Menu khay và menu chuột phải của widget.

use crate::behavior;
use crate::config::WIDGET_KEYS;
use crate::settings;
use serde_json::{json, Map, Value};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::{AppHandle, Manager, WebviewWindow};

#[derive(Debug, PartialEq, Eq)]
pub enum Action<'a> {
    Settings(Option<&'a str>),
    ToggleVisible(&'a str),
    ToggleLock(&'a str),
    Hide(&'a str),
    DisableClickThrough,
    ShowAll,
    Quit,
}

pub fn parse_action(id: &str) -> Option<Action<'_>> {
    let widget = |key: &'_ str| WIDGET_KEYS.contains(&key);
    let mut parts = id.split(':');
    let parts = [parts.next(), parts.next(), parts.next()];
    match parts {
        [Some("tray"), Some("quit"), None] => Some(Action::Quit),
        [Some("tray"), Some("show-all"), None] => Some(Action::ShowAll),
        [Some("tray"), Some("settings"), None] => Some(Action::Settings(None)),
        [Some("tray"), Some("click-through-off"), None] => Some(Action::DisableClickThrough),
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
        Action::DisableClickThrough => {
            let off: Map<String, Value> = WIDGET_KEYS
                .iter()
                .map(|key| (key.to_string(), json!({ "clickThrough": false })))
                .collect();
            if let Err(e) = behavior::change(app, json!({ "widgets": off })) {
                eprintln!("không tắt được bấm xuyên: {e}");
            }
        }
        Action::ShowAll => behavior::show_all(app),
        Action::Quit => app.exit(0),
    }
}

/// Menu chuột phải trên một widget.
pub fn popup(window: &WebviewWindow) -> tauri::Result<()> {
    let app = window.app_handle();
    let Some(key) = behavior::key_of(window.label()) else {
        return Ok(());
    };
    let locked = behavior::current(app).widget(key).is_some_and(|w| w.locked);
    let id = |verb: &str| format!("ctx:{key}:{verb}");
    let settings = MenuItem::with_id(app, id("settings"), "Cài đặt…", true, None::<&str>)?;
    let lock = CheckMenuItem::with_id(app, id("lock"), "Khóa vị trí", true, locked, None::<&str>)?;
    let hide = MenuItem::with_id(app, id("hide"), "Ẩn widget", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&lock, &hide, &separator, &settings])?;
    window.popup_menu(&menu)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_ids_map_to_actions() {
        assert_eq!(parse_action("tray:quit"), Some(Action::Quit));
        assert_eq!(parse_action("tray:show-all"), Some(Action::ShowAll));
        assert_eq!(parse_action("tray:settings"), Some(Action::Settings(None)));
        assert_eq!(
            parse_action("tray:click-through-off"),
            Some(Action::DisableClickThrough)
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
    fn unknown_ids_and_widgets_are_ignored() {
        assert_eq!(parse_action("tray:toggle:other"), None);
        assert_eq!(parse_action("ctx:other:hide"), None);
        assert_eq!(parse_action("copy"), None);
    }
}
