//! Việc cần tới cửa sổ Windows (mọi lời gọi hệ thống nằm ở đây).

use slint::winit_030::{winit::platform::windows::WindowExtWindows, WinitWindowAccessor};

/// Ẩn cửa sổ khỏi thanh tác vụ.
pub fn hide_from_taskbar(window: &slint::Window) {
    window.with_winit_window(|w| w.set_skip_taskbar(true));
}
