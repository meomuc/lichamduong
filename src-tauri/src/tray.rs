//! Khay hệ thống: bật/tắt từng widget và thoát ứng dụng.

use crate::windows::{self, WIDGETS};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Manager, Wry};

const QUIT: &str = "quit";
const SHOW_ALL: &str = "show-all";

struct TrayChecks(Vec<(&'static str, CheckMenuItem<Wry>)>);

/// Đồng bộ dấu tick trong menu với trạng thái hiển thị thật.
pub fn sync(app: &AppHandle) {
    let Some(checks) = app.try_state::<TrayChecks>() else {
        return;
    };
    for (label, item) in &checks.0 {
        let visible = app
            .get_webview_window(label)
            .is_some_and(|w| w.is_visible().unwrap_or(false));
        if let Err(e) = item.set_checked(visible) {
            eprintln!("không cập nhật được menu khay: {e}");
        }
    }
}

pub fn create(app: &mut App) -> tauri::Result<()> {
    let handle = app.handle();
    let checks = WIDGETS
        .iter()
        .map(|(label, name)| {
            CheckMenuItem::with_id(handle, *label, *name, true, true, None::<&str>)
                .map(|item| (*label, item))
        })
        .collect::<tauri::Result<Vec<_>>>()?;
    let show_all = MenuItem::with_id(handle, SHOW_ALL, "Hiện tất cả", true, None::<&str>)?;
    let quit = MenuItem::with_id(handle, QUIT, "Thoát", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(handle)?;

    let menu = Menu::new(handle)?;
    for (_, item) in &checks {
        menu.append(item)?;
    }
    menu.append_items(&[&separator, &show_all, &quit])?;

    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("Lịch Âm Dương")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            QUIT => app.exit(0),
            SHOW_ALL => windows::show_all(app),
            label => windows::toggle(app, label),
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                windows::show_all(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    app.manage(TrayChecks(checks));
    Ok(())
}
