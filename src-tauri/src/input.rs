//! Bấm xuyên và rõ lên khi di chuột: cửa sổ bấm xuyên không nhận sự kiện chuột
//! nên phải hỏi vị trí con trỏ định kỳ.

use crate::behavior;
use crate::config::{Widget, WIDGET_KEYS};
use crate::snap::Rect;
use crate::win32;
use std::collections::HashMap;
use std::time::Duration;
use tauri::{AppHandle, Emitter, WebviewWindow};

const TICK: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pointer {
    /// Cửa sổ bỏ qua chuột.
    pub ignore: bool,
    /// Con trỏ đang nằm trên cửa sổ.
    pub hovered: bool,
}

pub fn pointer(click_through: bool, alt: bool, cursor: (i32, i32), window: Rect) -> Pointer {
    let (x, y) = cursor;
    Pointer {
        ignore: click_through && !alt,
        hovered: x >= window.x
            && x < window.x + window.w
            && y >= window.y
            && y < window.y + window.h,
    }
}

fn read(app: &AppHandle, window: &WebviewWindow, widget: &Widget) -> tauri::Result<Pointer> {
    let cursor = app.cursor_position()?;
    let position = window.outer_position()?;
    let size = window.outer_size()?;
    let rect = Rect {
        x: position.x,
        y: position.y,
        w: size.width as i32,
        h: size.height as i32,
    };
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
        loop {
            std::thread::sleep(TICK);
            update(&app, &mut seen);
            behavior::settle(&app);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Rect = Rect {
        x: 100,
        y: 100,
        w: 200,
        h: 300,
    };

    #[test]
    fn click_through_ignores_the_mouse_until_alt_is_held() {
        assert!(pointer(true, false, (0, 0), WINDOW).ignore);
        assert!(!pointer(true, true, (0, 0), WINDOW).ignore);
        assert!(!pointer(false, false, (0, 0), WINDOW).ignore);
    }

    #[test]
    fn hover_covers_the_window_but_not_its_far_edge() {
        assert!(pointer(false, false, (100, 100), WINDOW).hovered);
        assert!(pointer(true, false, (299, 399), WINDOW).hovered);
        assert!(!pointer(false, false, (300, 200), WINDOW).hovered);
        assert!(!pointer(false, false, (99, 200), WINDOW).hovered);
    }
}
