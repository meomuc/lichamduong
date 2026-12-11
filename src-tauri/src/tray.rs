//! Khay hệ thống: nhắc nhở, bật/tắt widget, theme, bấm xuyên, mở Cài đặt, thoát.

use crate::commands::{lock, Reminders};
use crate::config::WIDGET_KEYS;
use crate::reminders::{agenda, Agenda, Occurrence};
use crate::{behavior, menu};
use chrono::NaiveTime;
use std::sync::Mutex;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Manager, Wry};
use tauri_plugin_autostart::ManagerExt;

const ID: &str = "main";
const APP_NAME: &str = "Lịch Âm Dương";
/// Tên widget trong menu, cùng thứ tự với `WIDGET_KEYS`.
const NAMES: [&str; WIDGET_KEYS.len()] = ["Lịch tổng quan", "Tờ lịch", "Nhắc nhở", "Đồng hồ"];
const TITLE_CHARS: usize = 40;
const TODAY_SHOWN: usize = 10;

/// Phần nhắc nhở hiển thị ở khay.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Summary {
    next: Option<String>,
    today: Vec<String>,
    /// Số lịch hôm nay, kể cả phần không liệt kê trong menu.
    today_total: usize,
}

/// Mọi thứ menu phụ thuộc vào; không đổi thì không dựng lại menu.
#[derive(Clone, PartialEq)]
struct Model {
    summary: Summary,
    visible: [bool; WIDGET_KEYS.len()],
    click_through: bool,
    autostart: bool,
    skin: String,
}

#[derive(Default)]
struct Shown(Mutex<Option<Model>>);

fn short(title: &str) -> String {
    if title.chars().count() <= TITLE_CHARS {
        return title.to_string();
    }
    let cut: String = title.chars().take(TITLE_CHARS - 1).collect();
    format!("{cut}…")
}

/// Menu Windows hiểu `&` là phím tắt nên phải nhân đôi.
fn menu_text(text: &str) -> String {
    text.replace('&', "&&")
}

fn line(o: &Occurrence) -> String {
    format!("{} {}", o.reminder.time, short(&o.reminder.title))
}

pub fn summarize(agenda: &Agenda, now: NaiveTime) -> Summary {
    let now = now.format("%H:%M").to_string();
    let later_today = agenda
        .today
        .iter()
        .find(|o| !o.done && o.reminder.time >= now)
        .map(line);
    let next = later_today.or_else(|| {
        let ahead = agenda.upcoming.iter().find(|o| !o.done)?;
        Some(format!("{} {}", ahead.occurs.format("%d/%m"), line(ahead)))
    });
    let today = agenda
        .today
        .iter()
        .take(TODAY_SHOWN)
        .map(|o| {
            let mark = if o.done { " ✓" } else { "" };
            format!("{}{mark}", line(o))
        })
        .collect();
    Summary {
        next,
        today,
        today_total: agenda.today.len(),
    }
}

fn tooltip(summary: &Summary) -> String {
    match &summary.next {
        Some(next) => format!("{APP_NAME}\nNhắc kế tiếp: {next}"),
        None => APP_NAME.to_string(),
    }
}

fn model(app: &AppHandle) -> Model {
    let config = behavior::current(app);
    let now = chrono::Local::now().naive_local();
    let summary = summarize(
        &agenda(lock(&app.state::<Reminders>()).items(), now.date()),
        now.time(),
    );
    Model {
        summary,
        visible: WIDGET_KEYS.map(|key| config.widget(key).is_some_and(|w| w.visible)),
        click_through: config.any_click_through(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        skin: config.appearance.skin,
    }
}

fn build(app: &AppHandle, model: &Model) -> tauri::Result<Menu<Wry>> {
    let item = |id: &str, text: &str, enabled: bool| {
        MenuItem::with_id(app, id, text, enabled, None::<&str>)
    };
    let check = |id: &str, text: &str, checked: bool| {
        CheckMenuItem::with_id(app, id, text, true, checked, None::<&str>)
    };
    let separator = || PredefinedMenuItem::separator(app);
    let menu = Menu::new(app)?;

    let next = match &model.summary.next {
        Some(next) => format!("Nhắc kế tiếp: {}", menu_text(next)),
        None => "Chưa có nhắc nhở".to_string(),
    };
    menu.append(&item("tray:next", &next, model.summary.next.is_some())?)?;
    let count = model.summary.today_total;
    let today = Submenu::with_id(app, "today", format!("Nhắc hôm nay ({count})"), count > 0)?;
    for (index, text) in model.summary.today.iter().enumerate() {
        today.append(&item(
            &format!("tray:today:{index}"),
            &menu_text(text),
            true,
        )?)?;
    }
    menu.append(&today)?;
    menu.append(&item("tray:new", "Thêm nhắc nhở…", true)?)?;

    menu.append(&separator()?)?;
    for ((key, name), visible) in WIDGET_KEYS.iter().zip(NAMES).zip(model.visible) {
        menu.append(&check(&format!("tray:toggle:{key}"), name, visible)?)?;
    }
    menu.append(&item("tray:show-all", "Hiện tất cả", true)?)?;
    let any = model.visible.contains(&true);
    menu.append(&item("tray:hide-all", "Ẩn tất cả", any)?)?;

    menu.append(&separator()?)?;
    menu.append(&menu::theme_menu(app, &model.skin)?)?;
    menu.append(&check(
        "tray:click-through",
        "Bấm xuyên qua widget",
        model.click_through,
    )?)?;
    menu.append(&check(
        "tray:autostart",
        "Khởi động cùng Windows",
        model.autostart,
    )?)?;
    menu.append(&item("tray:settings", "Cài đặt…", true)?)?;

    menu.append(&separator()?)?;
    menu.append(&item("tray:about", "Giới thiệu", true)?)?;
    menu.append(&item("tray:donate", "Mời tác giả ly cà phê", true)?)?;
    menu.append(&item("tray:quit", "Thoát", true)?)?;
    Ok(menu)
}

/// Dựng lại menu và chú thích khi có gì đó đổi. Không giữ khóa lúc gọi menu.
pub fn refresh(app: &AppHandle) {
    let (Some(tray), Some(shown)) = (app.tray_by_id(ID), app.try_state::<Shown>()) else {
        return;
    };
    let next = model(app);
    if lock(&shown.0).as_ref() == Some(&next) {
        return;
    }
    let result = build(app, &next)
        .and_then(|menu| tray.set_menu(Some(menu)))
        .and_then(|()| tray.set_tooltip(Some(tooltip(&next.summary))));
    match result {
        Ok(()) => *lock(&shown.0) = Some(next),
        Err(e) => eprintln!("không cập nhật được menu khay: {e}"),
    }
}

/// Mục đánh dấu tự đổi khi bấm, nên lần sau phải dựng lại dù mô hình không đổi.
pub fn invalidate(app: &AppHandle) {
    if let Some(shown) = app.try_state::<Shown>() {
        *lock(&shown.0) = None;
    }
}

pub fn create(app: &mut App) -> tauri::Result<()> {
    app.manage(Shown::default());
    let mut tray = TrayIconBuilder::with_id(ID)
        .tooltip(APP_NAME)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                behavior::show_all(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    refresh(app.handle());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reminders::{Reminder, Repeat};
    use chrono::{NaiveDate, NaiveTime};

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    fn item(title: &str, d: u32, time: &str, done: bool) -> Reminder {
        Reminder {
            id: title.into(),
            title: title.into(),
            date: day(d),
            time: time.into(),
            repeat: Repeat::None,
            note: String::new(),
            done_dates: if done { vec![day(d)] } else { vec![] },
            warnings: vec![0],
            notified: vec![],
            updated_at: day(1).and_hms_opt(0, 0, 0).unwrap(),
        }
    }

    fn at(items: &[Reminder], hour: u32) -> Summary {
        let now = NaiveTime::from_hms_opt(hour, 0, 0).unwrap();
        summarize(&agenda(items, day(10)), now)
    }

    #[test]
    fn next_appointment_is_the_first_one_still_ahead() {
        let items = [
            item("Họp", 10, "09:00", false),
            item("Khám", 10, "14:00", false),
            item("Đã xong", 10, "15:00", true),
            item("Giỗ", 12, "08:00", false),
        ];
        assert_eq!(at(&items, 8).next.as_deref(), Some("09:00 Họp"));
        assert_eq!(at(&items, 10).next.as_deref(), Some("14:00 Khám"));
        assert_eq!(at(&items, 16).next.as_deref(), Some("12/12 08:00 Giỗ"));
        assert_eq!(
            at(&items, 8).today,
            ["09:00 Họp", "14:00 Khám", "15:00 Đã xong ✓"]
        );
        assert_eq!(at(&[], 8).next, None);
    }

    #[test]
    fn counts_every_appointment_today_even_beyond_the_menu_limit() {
        let items: Vec<_> = (0..12)
            .map(|i| item(&format!("Họp {i}"), 10, "09:00", false))
            .collect();
        let summary = at(&items, 8);
        assert_eq!((summary.today.len(), summary.today_total), (10, 12));
    }

    #[test]
    fn long_or_special_titles_are_safe_for_a_menu() {
        let long = "R&D ".repeat(30);
        let summary = at(&[item(&long, 10, "09:00", false)], 8);
        let shown = &summary.today[0];
        assert!(shown.ends_with('…') && shown.chars().count() <= 48);
        assert_eq!(menu_text("R&D"), "R&&D");
        // Windows cắt chú thích khay ở 127 ký tự.
        assert!(tooltip(&summary).chars().count() <= 127);
    }
}
