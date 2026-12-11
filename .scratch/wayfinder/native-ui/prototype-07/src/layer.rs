//! Ticket 13: Độ đậm layered cùng lúc với gắn desktop và bấm xuyên.
use slint::winit_030::WinitWindowAccessor;
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn find(title: &str) -> HWND {
    // SAFETY: chuỗi kết thúc bằng 0.
    unsafe { FindWindowW(std::ptr::null(), wide(title).as_ptr()) }
}

/// Bấm xuyên qua winit, đúng đường app thật sẽ dùng.
pub fn click_through(window: &slint::Window, on: bool) {
    window.with_winit_window(|w| {
        if let Err(e) = w.set_cursor_hittest(!on) {
            eprintln!("set_cursor_hittest: {e}");
        }
    });
}

/// Gắn desktop theo ADR 0002: Progman làm chủ sở hữu rồi đẩy xuống đáy.
pub fn attach_desktop(title: &str, on: bool) {
    let hwnd = find(title);
    // SAFETY: HWND vừa tìm, thuộc tiến trình này; owner là Progman hoặc không có.
    unsafe {
        let owner = if on { FindWindowW(wide("Progman").as_ptr(), std::ptr::null()) } else { std::ptr::null_mut() };
        SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, owner as isize);
        // PROBE_TOP: chỉ để chụp hình khi đã có chủ là Progman.
        let after = if on && std::env::var_os("PROBE_TOP").is_none() { HWND_BOTTOM } else { HWND_TOPMOST };
        if on {
            SetWindowPos(hwnd, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
        SetWindowPos(hwnd, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

/// Trạng thái thật của cửa sổ, để ghi vào ticket.
pub fn describe(title: &str) -> String {
    let hwnd = find(title);
    // SAFETY: HWND vừa tìm; các con trỏ ra trỏ vào biến cục bộ.
    unsafe {
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let (mut key, mut alpha, mut flags) = (0u32, 0u8, 0u32);
        let has_alpha = GetLayeredWindowAttributes(hwnd, &mut key, &mut alpha, &mut flags) != 0;
        let mut class = [0u16; 64];
        let owner = GetWindow(hwnd, GW_OWNER);
        let n = if owner.is_null() { 0 } else { GetClassNameW(owner, class.as_mut_ptr(), 64) };
        let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        GetWindowRect(hwnd, &mut rect);
        let centre = POINT { x: (rect.left + rect.right) / 2, y: (rect.top + rect.bottom) / 2 };
        let hit = WindowFromPoint(centre);
        format!(
            "{title}: layered={} transparent={} alpha={} owner={} hit={}",
            ex & WS_EX_LAYERED != 0,
            ex & WS_EX_TRANSPARENT != 0,
            if has_alpha { alpha.to_string() } else { "chua-dat".into() },
            String::from_utf16_lossy(&class[..n as usize]),
            if hit == hwnd { "chinh-no" } else { "xuyen-qua-hoac-bi-che" },
        )
    }
}
