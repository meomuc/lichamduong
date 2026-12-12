//! Khay hệ thống: nhắc nhở, bật/tắt widget, theme, bấm xuyên, mở Cài đặt, thoát.

use crate::commands::{lock, Reminders};
use crate::config::WIDGET_KEYS;
use crate::reminders::agenda;
use crate::{behavior, menu};
use lunar_core::summary::{menu_text, summarize, tooltip, Summary};
use std::sync::Mutex;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Manager, Wry};
use tauri_plugin_autostart::ManagerExt;

const ID: &str = "main";
const APP_NAME: &str = "Lịch Âm Dương";
/// Tên widget trong menu, cùng thứ tự với `WIDGET_KEYS`.
const NAMES: [&str; WIDGET_KEYS.len()] = ["Lịch tổng quan", "Tờ lịch", "Nhắc nhở", "Đồng hồ"];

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
