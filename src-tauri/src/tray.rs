//! Khay hệ thống: bật/tắt widget, mở Cài đặt, thoát.

use crate::behavior;
use crate::config::{Config, WIDGET_KEYS};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Manager, Wry};

/// Tên widget trong menu, cùng thứ tự với `WIDGET_KEYS`.
const NAMES: [&str; 3] = ["Lịch tổng quan", "Tờ lịch", "Nhắc nhở"];

struct TrayItems {
    checks: Vec<(&'static str, CheckMenuItem<Wry>)>,
    click_through_off: MenuItem<Wry>,
}

/// Đồng bộ menu khay với cấu hình.
pub fn sync(app: &AppHandle, config: &Config) {
    let Some(items) = app.try_state::<TrayItems>() else {
        return;
    };
    for (key, item) in &items.checks {
        let visible = config.widget(key).is_some_and(|w| w.visible);
        if let Err(e) = item.set_checked(visible) {
            eprintln!("không cập nhật được menu khay: {e}");
        }
    }
    let any = WIDGET_KEYS
        .iter()
        .any(|key| config.widget(key).is_some_and(|w| w.click_through));
    if let Err(e) = items.click_through_off.set_enabled(any) {
        eprintln!("không cập nhật được menu khay: {e}");
    }
}

pub fn create(app: &mut App) -> tauri::Result<()> {
    let handle = app.handle();
    let checks = WIDGET_KEYS
        .into_iter()
        .zip(NAMES)
        .map(|(key, name)| {
            let id = format!("tray:toggle:{key}");
            CheckMenuItem::with_id(handle, id, name, true, true, None::<&str>)
                .map(|item| (key, item))
        })
        .collect::<tauri::Result<Vec<_>>>()?;
    let item = |id: &str, text: &str| MenuItem::with_id(handle, id, text, true, None::<&str>);
    let settings = item("tray:settings", "Cài đặt…")?;
    let click_through_off = item("tray:click-through-off", "Tắt bấm xuyên")?;
    let show_all = item("tray:show-all", "Hiện tất cả")?;
    let quit = item("tray:quit", "Thoát")?;
    let top = PredefinedMenuItem::separator(handle)?;
    let bottom = PredefinedMenuItem::separator(handle)?;

    let menu = Menu::new(handle)?;
    for (_, item) in &checks {
        menu.append(item)?;
    }
    menu.append_items(&[
        &top,
        &settings,
        &click_through_off,
        &show_all,
        &bottom,
        &quit,
    ])?;

    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("Lịch Âm Dương")
        .menu(&menu)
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
    app.manage(TrayItems {
        checks,
        click_through_off,
    });
    Ok(())
}
