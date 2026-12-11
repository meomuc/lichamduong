//! Những lời gọi Win32 mà Tauri không bọc sẵn. Toàn bộ `unsafe` nằm ở đây.

use crate::snap::Rect;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::System::Diagnostics::Debug::MessageBeep;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_LBUTTON, VK_MENU, VK_RBUTTON,
};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetClassNameW, GetForegroundWindow, GetSystemMetrics, GetWindowLongPtrW,
    GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SetWindowLongPtrW,
    SetWindowPos, GWLP_HWNDPARENT, GWL_EXSTYLE, HWND_BOTTOM, HWND_NOTOPMOST, HWND_TOPMOST,
    MB_ICONEXCLAMATION, SC_KEYMENU, SM_SWAPBUTTON, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    WM_SYSCOMMAND, WS_EX_LAYERED, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
};

fn key_down(key: u16) -> bool {
    // SAFETY: GetAsyncKeyState chỉ đọc trạng thái bàn phím, không nhận con trỏ.
    unsafe { GetAsyncKeyState(i32::from(key)) < 0 }
}

pub fn alt_down() -> bool {
    key_down(VK_MENU)
}

pub fn primary_button_down() -> bool {
    // SAFETY: GetSystemMetrics không nhận con trỏ.
    let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    key_down(if swapped { VK_RBUTTON } else { VK_LBUTTON })
}

/// Đặt hoặc bỏ desktop (Progman) làm chủ sở hữu của cửa sổ. Cửa sổ có chủ là
/// desktop không bị Win+D che.
pub fn set_desktop_owner(window: isize, owned: bool) -> Result<(), String> {
    let owner = if owned {
        let class: Vec<u16> = "Progman\0".encode_utf16().collect();
        // SAFETY: `class` kết thúc bằng NUL và sống suốt lời gọi; tên cửa sổ null hợp lệ.
        let desktop = unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) };
        if desktop.is_null() {
            return Err("không tìm thấy cửa sổ desktop".into());
        }
        desktop as isize
    } else {
        0
    };
    // SAFETY: `window` là HWND của một cửa sổ đang sống do app tạo; GWLP_HWNDPARENT
    // nhận một HWND hoặc 0, không giải tham chiếu bộ nhớ của tiến trình này.
    unsafe { SetWindowLongPtrW(window as HWND, GWLP_HWNDPARENT, owner) };
    Ok(())
}

/// Đẩy cửa sổ xuống dưới các ứng dụng khác, một lần. Không dùng
/// `always_on_bottom` của Tauri: nó ép liên tục nên Win+D không nâng được lên.
pub fn send_to_bottom(window: isize) {
    // SAFETY: `window` là HWND đang sống của app; cờ NOMOVE/NOSIZE nên bỏ qua toạ độ.
    unsafe {
        SetWindowPos(
            window as HWND,
            HWND_BOTTOM,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    };
}

/// Âm báo của Windows.
pub fn alert_sound() {
    // SAFETY: MessageBeep chỉ nhận một hằng số.
    unsafe { MessageBeep(MB_ICONEXCLAMATION) };
}

pub fn foreground_window() -> isize {
    // SAFETY: không nhận tham số, trả về handle hoặc null.
    unsafe { GetForegroundWindow() as isize }
}

fn class_of(window: HWND) -> String {
    let mut name = [0u16; 64];
    // SAFETY: bộ đệm đủ dài theo tham số truyền kèm; handle không hợp lệ trả 0.
    let length = unsafe { GetClassNameW(window, name.as_mut_ptr(), name.len() as i32) };
    String::from_utf16_lossy(&name[..length.max(0) as usize])
}

/// Cửa sổ báo không được che Task Manager: đó là lối thoát khi có sự cố.
pub fn foreground_is_task_manager() -> bool {
    class_of(foreground_window() as HWND) == "TaskManagerWindow"
}

/// Vùng của cửa sổ đang làm việc, nếu nó che được thứ nằm dưới. Bỏ qua desktop,
/// cửa sổ của chính app và các lớp phủ trong suốt.
pub fn foreground_cover() -> Option<Rect> {
    let window = foreground_window() as HWND;
    let mut owner = 0;
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: các lời gọi chỉ đọc; `owner` và `rect` sống suốt lời gọi, handle
    // null hoặc đã đóng làm lời gọi trả 0.
    let found = unsafe {
        GetWindowThreadProcessId(window, &mut owner);
        IsWindowVisible(window) != 0
            && IsIconic(window) == 0
            && GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & (WS_EX_LAYERED | WS_EX_TRANSPARENT)
                == 0
            && GetWindowRect(window, &mut rect) != 0
    };
    if !found || owner == std::process::id() {
        return None;
    }
    let class = class_of(window);
    if class == "Progman" || class == "WorkerW" {
        return None;
    }
    Some(Rect {
        x: rect.left,
        y: rect.top,
        w: rect.right - rect.left,
        h: rect.bottom - rect.top,
    })
}

fn order(window: isize, after: HWND) {
    // SAFETY: handle không còn sống thì lời gọi chỉ thất bại, không đụng bộ nhớ.
    unsafe {
        SetWindowPos(
            window as HWND,
            after,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    };
}

fn is_topmost(window: isize) -> bool {
    // SAFETY: chỉ đọc kiểu của cửa sổ; handle không hợp lệ trả 0.
    let style = unsafe { GetWindowLongPtrW(window as HWND, GWL_EXSTYLE) };
    style as u32 & WS_EX_TOPMOST != 0
}

/// Đưa cửa sổ luôn-trên-cùng lên đầu nhóm mà không lấy focus.
pub fn raise_topmost(window: isize) {
    order(window, HWND_TOPMOST);
    // Có lúc Windows báo thành công nhưng lờ đi, gọi lại cũng vậy; gỡ cờ rồi đặt lại thì được.
    if !is_topmost(window) {
        order(window, HWND_NOTOPMOST);
        order(window, HWND_TOPMOST);
    }
}

/// Đặt cửa sổ ngay dưới `other`; cửa sổ đang luôn-trên-cùng sẽ mất trạng thái đó.
pub fn place_below(window: isize, other: isize) {
    // SAFETY: handle không còn sống thì lời gọi chỉ thất bại, không đụng bộ nhớ.
    unsafe {
        SetWindowPos(
            window as HWND,
            other as HWND,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    };
}

/// Thông điệp mở menu hệ thống bằng phím Alt.
fn is_menu_key(message: u32, wparam: usize) -> bool {
    message == WM_SYSCOMMAND && wparam & 0xFFF0 == SC_KEYMENU as usize
}

unsafe extern "system" fn swallow_menu_key(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    if is_menu_key(message, wparam) {
        return 0;
    }
    // SAFETY: chuyển nguyên tham số Windows vừa đưa vào cho thủ tục kế tiếp.
    unsafe { DefSubclassProc(window, message, wparam, lparam) }
}

/// Gõ Alt khi cửa sổ không khung có focus làm Windows vào vòng lặp menu hệ thống
/// vô hình, treo cả app cho tới khi nhấn Esc. Phải gọi trên luồng của cửa sổ.
pub fn block_alt_menu(window: isize) -> Result<(), String> {
    // SAFETY: `window` là HWND đang sống thuộc luồng hiện tại; thủ tục thay thế là
    // hàm tĩnh, không giữ dữ liệu cần giải phóng.
    let installed = unsafe { SetWindowSubclass(window as HWND, Some(swallow_menu_key), 1, 0) };
    if installed == 0 {
        return Err("không chặn được menu Alt".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::SC_CLOSE;

    #[test]
    fn only_the_alt_menu_command_is_swallowed() {
        assert!(is_menu_key(WM_SYSCOMMAND, SC_KEYMENU as usize));
        // 4 bit thấp do Windows dùng riêng.
        assert!(is_menu_key(WM_SYSCOMMAND, SC_KEYMENU as usize | 0x3));
        assert!(!is_menu_key(WM_SYSCOMMAND, SC_CLOSE as usize));
        assert!(!is_menu_key(WM_SYSCOMMAND + 1, SC_KEYMENU as usize));
    }

    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, GetWindow, GW_HWNDNEXT, WS_POPUP,
    };

    fn hidden_window() -> isize {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        // SAFETY: lớp STATIC có sẵn, chuỗi kết thúc bằng 0, các con trỏ còn lại được phép null.
        unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            ) as isize
        }
    }

    fn destroy(window: isize) {
        // SAFETY: cửa sổ do chính luồng test tạo.
        unsafe { DestroyWindow(window as HWND) };
    }

    fn is_above(upper: isize, lower: isize) -> bool {
        let mut next = upper as HWND;
        while !next.is_null() {
            // SAFETY: handle không còn sống thì trả về null và vòng lặp dừng.
            next = unsafe { GetWindow(next, GW_HWNDNEXT) };
            if next as isize == lower {
                return true;
            }
        }
        false
    }

    #[test]
    fn an_alarm_window_can_step_below_another_window() {
        // Hai cửa sổ ẩn là đủ để kiểm thứ tự chồng.
        let alarm = hidden_window();
        let task_manager = hidden_window();
        raise_topmost(alarm);
        assert!(is_topmost(alarm));
        place_below(alarm, task_manager);
        assert!(!is_topmost(alarm));
        assert!(is_above(task_manager, alarm));
        destroy(alarm);
        destroy(task_manager);
    }
}
