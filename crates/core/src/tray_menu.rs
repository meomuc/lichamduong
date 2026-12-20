//! Nội dung menu và chú thích của biểu tượng khay, viết sẵn chữ và mã mục menu.
//! Mã mục menu đọc lại bằng `menu_action::parse_action`.

use crate::config::{BUILT_SKINS, WIDGET_KEYS};
use crate::summary::{menu_text, tooltip, Summary};

/// Tên widget trong menu, cùng thứ tự với `WIDGET_KEYS`.
const NAMES: [&str; WIDGET_KEYS.len()] = [
    "Lịch tổng quan",
    "Tờ lịch",
    "Nhắc nhở",
    "Đồng hồ",
    "Công việc",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayItem {
    pub id: String,
    pub title: String,
    pub checked: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayMenu {
    pub tooltip: String,
    pub next: TrayItem,
    pub today_title: String,
    pub today_enabled: bool,
    pub today: Vec<TrayItem>,
    pub new_reminder: TrayItem,
    pub manage_tasks: TrayItem,
    /// Mỗi widget một mục có dấu chọn, thứ tự như `WIDGET_KEYS`.
    pub widgets: Vec<TrayItem>,
    /// Mỗi theme đã dựng một mục, đánh dấu theme đang chọn.
    pub skins: Vec<TrayItem>,
    pub dark: TrayItem,
    pub show_all: TrayItem,
    pub hide_all: TrayItem,
    pub click_through: TrayItem,
    pub autostart: TrayItem,
    pub settings: TrayItem,
    pub about: TrayItem,
    pub donate: TrayItem,
    pub quit: TrayItem,
}

/// Những gì menu phụ thuộc vào.
pub struct TrayState<'a> {
    pub summary: &'a Summary,
    pub visible: [bool; WIDGET_KEYS.len()],
    pub click_through: bool,
    pub autostart: bool,
    pub skin: &'a str,
    pub dark: bool,
}

fn item(id: &str, title: &str, checked: bool, enabled: bool) -> TrayItem {
    TrayItem {
        id: id.to_string(),
        title: title.to_string(),
        checked,
        enabled,
    }
}

pub fn tray_menu(state: &TrayState) -> TrayMenu {
    let summary = state.summary;
    let next = match &summary.next {
        Some(next) => format!("Nhắc kế tiếp: {}", menu_text(next)),
        None => "Chưa có nhắc nhở".to_string(),
    };
    let any = state.visible.contains(&true);
    TrayMenu {
        tooltip: tooltip(summary),
        next: item("tray:next", &next, false, summary.next.is_some()),
        today_title: format!("Nhắc hôm nay ({})", summary.today_total),
        today_enabled: summary.today_total > 0,
        today: summary
            .today
            .iter()
            .enumerate()
            .map(|(i, text)| item(&format!("tray:today:{i}"), &menu_text(text), false, true))
            .collect(),
        new_reminder: item("tray:new", "Thêm nhắc nhở…", false, true),
        manage_tasks: item("tray:tasks", "Quản lý công việc…", false, true),
        widgets: WIDGET_KEYS
            .iter()
            .zip(NAMES)
            .zip(state.visible)
            .map(|((key, name), visible)| item(&format!("tray:toggle:{key}"), name, visible, true))
            .collect(),
        skins: BUILT_SKINS
            .iter()
            .map(|(id, name)| item(&format!("skin:{id}"), name, *id == state.skin, true))
            .collect(),
        dark: item("tray:dark", "Chế độ tối", state.dark, true),
        show_all: item("tray:show-all", "Hiện tất cả", false, true),
        hide_all: item("tray:hide-all", "Ẩn tất cả", false, any),
        click_through: item(
            "tray:click-through",
            "Bấm xuyên qua widget",
            state.click_through,
            true,
        ),
        autostart: item(
            "tray:autostart",
            "Khởi động cùng Windows",
            state.autostart,
            true,
        ),
        settings: item("tray:settings", "Cài đặt…", false, true),
        about: item("tray:about", "Giới thiệu", false, true),
        donate: item("tray:donate", "Mời tác giả ly cà phê", false, true),
        quit: item("tray:quit", "Thoát", false, true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu_action::{parse_action, Action};

    fn state(summary: &Summary, visible: [bool; 5]) -> TrayState<'_> {
        TrayState {
            summary,
            visible,
            click_through: false,
            autostart: false,
            skin: "modern",
            dark: false,
        }
    }

    #[test]
    fn the_look_menu_lists_built_skins_and_offers_dark_mode() {
        let summary = Summary::default();
        let menu = tray_menu(&TrayState {
            skin: "zen",
            dark: true,
            ..state(&summary, [true; 5])
        });
        let titles: Vec<&str> = menu.skins.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(
            titles,
            [
                "Đơn giản",
                "Thiền · Liên Hoa",
                "Đình Làng · Sen Gốm",
                "Thủy Mặc · Thư Họa",
                "Công Bút · Thanh Lục"
            ]
        );
        assert!(!menu.skins[0].checked && menu.skins[1].checked);
        assert_eq!(parse_action(&menu.skins[1].id), Some(Action::Skin("zen")));
        assert!(menu.dark.checked);
        assert_eq!(parse_action(&menu.dark.id), Some(Action::ToggleDark));
    }

    #[test]
    fn without_reminders_the_next_item_is_disabled() {
        let summary = Summary::default();
        let menu = tray_menu(&state(&summary, [true; 5]));
        assert_eq!(menu.next.title, "Chưa có nhắc nhở");
        assert!(!menu.next.enabled);
        assert_eq!(menu.today_title, "Nhắc hôm nay (0)");
        assert!(!menu.today_enabled && menu.today.is_empty());
        assert_eq!(menu.tooltip, "Lịch Âm Dương");
    }

    #[test]
    fn reminders_show_in_the_menu_and_the_tooltip() {
        let summary = Summary {
            next: Some("09:00 Họp & ăn".into()),
            today: vec!["09:00 Họp & ăn".into(), "10:00 Gọi".into()],
            today_total: 12,
        };
        let menu = tray_menu(&state(&summary, [true; 5]));
        assert_eq!(menu.next.title, "Nhắc kế tiếp: 09:00 Họp && ăn");
        assert!(menu.next.enabled);
        assert_eq!(menu.today_title, "Nhắc hôm nay (12)");
        assert_eq!(menu.today[0].id, "tray:today:0");
        assert!(menu.tooltip.contains("Nhắc kế tiếp"));
    }

    #[test]
    fn each_widget_has_a_checkable_item_that_follows_its_state() {
        let summary = Summary::default();
        let menu = tray_menu(&state(&summary, [true, false, true, false, false]));
        let checked: Vec<bool> = menu.widgets.iter().map(|w| w.checked).collect();
        assert_eq!(checked, [true, false, true, false, false]);
        assert_eq!(menu.widgets[1].title, "Tờ lịch");
        assert_eq!(
            parse_action(&menu.widgets[1].id),
            Some(Action::ToggleVisible("tearoff"))
        );
        assert!(menu.hide_all.enabled);
    }

    #[test]
    fn with_everything_hidden_there_is_nothing_to_hide() {
        let summary = Summary::default();
        let menu = tray_menu(&state(&summary, [false; 5]));
        assert!(!menu.hide_all.enabled);
        assert!(menu.show_all.enabled);
    }

    #[test]
    fn every_fixed_item_id_maps_to_an_action() {
        let summary = Summary::default();
        let menu = tray_menu(&TrayState {
            click_through: true,
            autostart: true,
            ..state(&summary, [true; 5])
        });
        assert!(menu.click_through.checked && menu.autostart.checked);
        for entry in [
            &menu.next,
            &menu.new_reminder,
            &menu.manage_tasks,
            &menu.show_all,
            &menu.hide_all,
            &menu.click_through,
            &menu.autostart,
            &menu.settings,
            &menu.about,
            &menu.donate,
            &menu.quit,
        ] {
            assert!(parse_action(&entry.id).is_some(), "{}", entry.id);
        }
    }
}
