//! Mã mục menu (khay, chuột phải, theme) đổi thành việc cần làm.

use crate::config::{SKINS, WIDGET_KEYS};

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
    OpenTasks,
    ToggleAutostart,
    Skin(&'a str),
    ToggleDark,
    Quit,
}

pub fn parse_action(id: &str) -> Option<Action<'_>> {
    let widget = |key: &'_ str| WIDGET_KEYS.contains(&key);
    let mut parts = id.split(':');
    let parts = [parts.next(), parts.next(), parts.next()];
    match parts {
        [Some("skin"), Some(id), None] if SKINS.contains(&id) => Some(Action::Skin(id)),
        [Some("tray"), Some("dark"), None] => Some(Action::ToggleDark),
        [Some("tray"), Some("quit"), None] => Some(Action::Quit),
        [Some("tray"), Some("show-all"), None] => Some(Action::ShowAll),
        [Some("tray"), Some("hide-all"), None] => Some(Action::HideAll),
        [Some("tray"), Some("next"), None] | [Some("tray"), Some("today"), Some(_)] => {
            Some(Action::OpenAgenda)
        }
        [Some("tray"), Some("new"), None] => Some(Action::NewAppointment),
        [Some("tray"), Some("tasks"), None] => Some(Action::OpenTasks),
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
            "manage" => Some(Action::OpenTasks),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_ids_map_to_actions() {
        assert_eq!(parse_action("tray:quit"), Some(Action::Quit));
        assert_eq!(parse_action("tray:dark"), Some(Action::ToggleDark));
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
    fn unknown_ids_and_widgets_are_ignored() {
        assert_eq!(parse_action("tray:toggle:other"), None);
        assert_eq!(parse_action("ctx:other:hide"), None);
        assert_eq!(parse_action("copy"), None);
    }
}
