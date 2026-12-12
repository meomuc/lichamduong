//! Bấm xuyên và rõ lên khi di chuột: cửa sổ bấm xuyên không nhận sự kiện chuột
//! nên phải hỏi vị trí con trỏ định kỳ.

use crate::behavior;
use crate::config::{Layer, Widget, WIDGET_KEYS};
use crate::win32;
use lunar_core::pointer::{asleep, pointer, Pointer};
use lunar_core::snap::Rect;
use std::collections::HashMap;
use std::time::Duration;
use tauri::{AppHandle, Emitter, WebviewWindow};

const TICK: Duration = Duration::from_millis(100);
// Kiểm đồng hồ có bị che không mỗi nửa giây, nhắc lại "đang ngủ" mỗi 5 giây
// phòng khi trang web chưa kịp nghe lần đầu.
const SLEEP_CHECK: u32 = 5;
const SLEEP_REPEAT: u32 = 50;

fn rect_of(window: &WebviewWindow) -> tauri::Result<Rect> {
    let position = window.outer_position()?;
    let size = window.outer_size()?;
    Ok(Rect {
        x: position.x,
        y: position.y,
        w: size.width as i32,
        h: size.height as i32,
    })
}

/// Chỉ đồng hồ có việc chạy liên tục nên chỉ nó cần biết khi nào được ngủ.
fn watch_sleep(app: &AppHandle, tick: u32, sleeping: &mut bool) {
    let config = behavior::current(app);
    let (Some(window), Some(widget)) = (behavior::window(app, "clock"), config.widget("clock"))
    else {
        *sleeping = false;
        return;
    };
    let rect = match rect_of(&window) {
        Ok(rect) => rect,
        Err(e) => {
            eprintln!("không đọc được vị trí đồng hồ: {e}");
            return;
        }
    };
    let next = asleep(
        widget.visible,
        widget.layer == Layer::Top,
        win32::foreground_cover(),
        rect,
    );
    if next == *sleeping && !(next && tick.is_multiple_of(SLEEP_REPEAT)) {
        return;
    }
    // Gửi lỗi thì giữ trạng thái cũ để lượt sau gửi lại.
    match app.emit_to(behavior::label("clock"), "asleep", next) {
        Ok(()) => *sleeping = next,
        Err(e) => eprintln!("asleep: {e}"),
    }
}

fn read(app: &AppHandle, window: &WebviewWindow, widget: &Widget) -> tauri::Result<Pointer> {
    let cursor = app.cursor_position()?;
    let rect = rect_of(window)?;
    Ok(pointer(
        widget.click_through,
        win32::alt_down(),
        (cursor.x as i32, cursor.y as i32),
        rect,
    ))
}

fn update(app: &AppHandle, seen: &mut HashMap<&'static str, Pointer>) {
    let config = behavior::current(app);
    for key in WIDGET_KEYS {
        let (Some(window), Some(widget)) = (behavior::window(app, key), config.widget(key)) else {
            // Cửa sổ tạo lại bắt đầu từ trạng thái bình thường.
            seen.remove(key);
            continue;
        };
        let previous = seen.get(key).copied().unwrap_or_default();
        let watched = widget.visible && (widget.click_through || widget.hover_opacity.is_some());
        // Không theo dõi nữa thì trả về trạng thái bình thường.
        let next = if watched {
            match read(app, &window, widget) {
                Ok(next) => next,
                Err(e) => {
                    eprintln!("không đọc được con trỏ: {e}");
                    continue;
                }
            }
        } else {
            Pointer::default()
        };
        if next.ignore != previous.ignore {
            if let Err(e) = window.set_ignore_cursor_events(next.ignore) {
                eprintln!("bấm xuyên {key}: {e}");
                continue;
            }
        }
        if next.hovered != previous.hovered {
            if let Err(e) = app.emit_to(behavior::label(key), "hover", next.hovered) {
                eprintln!("hover: {e}");
            }
        }
        seen.insert(key, next);
    }
}

/// Luồng nền: con trỏ cho bấm xuyên/hover và lưu vị trí cửa sổ sau khi kéo.
pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let mut seen = HashMap::new();
        let mut sleeping = false;
        let mut tick = 0u32;
        loop {
            std::thread::sleep(TICK);
            update(&app, &mut seen);
            tick = tick.wrapping_add(1);
            if tick.is_multiple_of(SLEEP_CHECK) {
                watch_sleep(&app, tick, &mut sleeping);
            }
            behavior::settle(&app);
        }
    });
}
