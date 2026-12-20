//! Mọi lời gọi Win32 `unsafe` của app nằm ở đây: ẩn thanh tác vụ, một bản chạy, tự khởi động.

use lunar_core::layout::WindowFlags;
use lunar_core::snap::Rect;
use slint::winit_030::{winit::platform::windows::WindowAttributesExtWindows, WinitWindowAccessor};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, ERROR_SUCCESS, HANDLE, HWND, LPARAM, LRESULT,
    RECT, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, MonitorFromPoint, HDC, HMONITOR, MONITORINFO,
    MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::Diagnostics::Debug::MessageBeep;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW,
    RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_ENUMERATE_SUB_KEYS, KEY_QUERY_VALUE,
    KEY_SET_VALUE, REG_BINARY, REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Controls::Dialogs::{
    ChooseColorW, CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_LBUTTON, VK_MENU, VK_RBUTTON,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, FindWindowW, GetClassNameW, GetCursorPos, GetForegroundWindow,
    GetWindowLongPtrW, GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, IsIconic,
    IsWindowVisible, RegisterClassW, SendMessageTimeoutW, SetLayeredWindowAttributes,
    SetWindowLongPtrW, SetWindowLongW, SetWindowPos, SystemParametersInfoW, GWLP_HWNDPARENT,
    GWL_EXSTYLE, HWND_BOTTOM, HWND_MESSAGE, HWND_NOTOPMOST, HWND_TOPMOST, LWA_ALPHA,
    MB_ICONEXCLAMATION, SMTO_ABORTIFHUNG, SPI_GETCLIENTAREAANIMATION, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, WM_COPYDATA, WNDCLASSW, WS_EX_LAYERED, WS_EX_TRANSPARENT,
};

/// Cửa sổ Cài đặt có chỗ trên thanh tác vụ; mọi cửa sổ widget và cửa sổ báo thì không.
const TASKBAR_TITLES: [&str; 1] = ["Cài đặt"];

/// Chọn winit và bộ vẽ phần mềm, đặt cờ "không hiện trên thanh tác vụ" ngay lúc tạo cửa sổ
/// (đặt sau khi hiện thì Windows 11 vẫn giữ nút trên thanh tác vụ).
pub fn select_backend() -> Result<(), slint::PlatformError> {
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("software".into())
        .with_winit_window_attributes_hook(|attributes| {
            let in_taskbar = TASKBAR_TITLES.contains(&attributes.title.as_str());
            attributes.with_skip_taskbar(!in_taskbar)
        })
        .select()
}

/// Bắt đầu kéo cả cửa sổ bằng chuột (gọi lúc nhấn chuột trên thanh tiêu đề).
pub fn drag(window: &slint::Window) {
    window.with_winit_window(|w| {
        if let Err(e) = w.drag_window() {
            eprintln!("không kéo được cửa sổ: {e}");
        }
    });
}

/// Tỉ lệ màn hình (DPI) của màn hình cửa sổ đang đứng; 1.0 nếu chưa có cửa sổ hệ điều hành.
pub fn dpi(window: &slint::Window) -> f64 {
    window
        .with_winit_window(|w| w.scale_factor())
        .unwrap_or(1.0)
}

/// Khung ngoài của cửa sổ (kể cả viền trong suốt) theo pixel vật lý.
pub fn outer_rect(window: &slint::Window) -> Option<Rect> {
    window.with_winit_window(|w| {
        let position = w.outer_position().ok()?;
        let size = w.outer_size();
        Some(Rect {
            x: position.x,
            y: position.y,
            w: size.width as i32,
            h: size.height as i32,
        })
    })?
}

/// Đặt vị trí cửa sổ theo pixel vật lý.
pub fn move_to(window: &slint::Window, x: i32, y: i32) {
    window.set_position(slint::PhysicalPosition::new(x, y));
}

unsafe extern "system" fn collect_monitor(
    monitor: HMONITOR,
    _dc: HDC,
    _rect: *mut RECT,
    data: LPARAM,
) -> i32 {
    // SAFETY: `data` là con trỏ tới (bool, Vec<Rect>) do `enumerate` truyền vào và còn sống suốt lúc liệt kê.
    let (full, areas) = unsafe { &mut *(data as *mut (bool, Vec<Rect>)) };
    // SAFETY: MONITORINFO khởi tạo đúng cbSize; monitor do hệ thống đưa vào.
    unsafe {
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info) != 0 {
            let r = if *full { info.rcMonitor } else { info.rcWork };
            areas.push(Rect {
                x: r.left,
                y: r.top,
                w: r.right - r.left,
                h: r.bottom - r.top,
            });
        }
    }
    1
}

/// Vùng làm việc của màn hình chứa tâm của `rect` (hoặc màn hình chính nếu không rơi vào đâu).
pub fn work_area_at(rect: &Rect) -> Rect {
    let areas = work_areas();
    let (cx, cy) = (rect.x + rect.w / 2, rect.y + rect.h / 2);
    areas
        .iter()
        .find(|a| cx >= a.x && cx < a.x + a.w && cy >= a.y && cy < a.y + a.h)
        .or(areas.first())
        .copied()
        .unwrap_or(Rect {
            x: 0,
            y: 0,
            w: 1920,
            h: 1080,
        })
}

/// Vùng làm việc (không gồm thanh tác vụ) của mọi màn hình, theo pixel vật lý; màn hình chính đứng đầu.
pub fn work_areas() -> Vec<Rect> {
    enumerate(false)
}

/// Tỉ lệ DPI của màn hình gần điểm `(x, y)` nhất (1.0 = 100%). Chỉ đúng sau khi winit đã khai
/// tiến trình nhận biết DPI theo từng màn hình.
pub fn scale_at(x: i32, y: i32) -> f64 {
    // Lệch vào trong một chút để cửa sổ sát mép vẫn thuộc đúng màn hình.
    let point = windows_sys::Win32::Foundation::POINT {
        x: x.saturating_add(20),
        y: y.saturating_add(20),
    };
    let (mut dpi_x, mut dpi_y) = (0u32, 0u32);
    // SAFETY: hàm chỉ đọc; hai biến nhận kết quả sống suốt lời gọi.
    let status = unsafe {
        let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y)
    };
    if status == 0 && dpi_x > 0 {
        f64::from(dpi_x) / 96.0
    } else {
        1.0
    }
}

/// Toàn bộ từng màn hình (kể cả vùng thanh tác vụ), màn hình chính đứng đầu: chỗ Cửa sổ báo phủ lên.
pub fn monitors() -> Vec<Rect> {
    enumerate(true)
}

fn enumerate(full: bool) -> Vec<Rect> {
    let mut found: (bool, Vec<Rect>) = (full, Vec::new());
    // SAFETY: gọi đồng bộ; con trỏ tới `areas` chỉ dùng trong lúc liệt kê.
    unsafe {
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(collect_monitor),
            &mut found as *mut (bool, Vec<Rect>) as LPARAM,
        );
    }
    let mut areas = found.1;
    // Màn hình chính có gốc tại (0, 0): đưa lên đầu để chỗ dự phòng rơi vào đó.
    if let Some(at) = areas.iter().position(|a| a.x == 0 && a.y == 0) {
        areas.swap(0, at);
    }
    areas
}

/// Vị trí con trỏ chuột (pixel vật lý).
pub fn cursor() -> (i32, i32) {
    let mut point = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
    // SAFETY: `point` là biến cục bộ nhận kết quả.
    unsafe { GetCursorPos(&mut point) };
    (point.x, point.y)
}

/// Nút chuột chính đang giữ (xét cả hai nút vì người thuận tay trái đổi chỗ chúng).
pub fn mouse_down() -> bool {
    // SAFETY: hàm chỉ đọc trạng thái nút chuột.
    unsafe {
        GetAsyncKeyState(i32::from(VK_LBUTTON)) < 0 || GetAsyncKeyState(i32::from(VK_RBUTTON)) < 0
    }
}

/// Phím Alt đang giữ.
pub fn alt_down() -> bool {
    // SAFETY: hàm chỉ đọc trạng thái bàn phím.
    unsafe { GetAsyncKeyState(i32::from(VK_MENU)) < 0 }
}

fn progman() -> HWND {
    let class = wide("Progman");
    // SAFETY: tên lớp kết thúc bằng 0.
    unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) }
}

/// Cờ đã đặt lên một cửa sổ, kèm cửa sổ desktop lúc đặt (đổi khi Explorer khởi động lại).
#[derive(Default)]
pub struct Applied {
    flags: Option<WindowFlags>,
    desktop: usize,
}

fn hwnd_of(window: &slint::Window) -> Option<HWND> {
    window
        .with_winit_window(|w| {
            use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
            match w.window_handle().ok()?.as_raw() {
                RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as HWND),
                _ => None,
            }
        })
        .flatten()
}

/// MỘT chỗ duy nhất đổi cờ cửa sổ. winit ghi đè cả kiểu cửa sổ mỗi lần đổi một cờ, nên Độ đậm
/// (cửa sổ layered) luôn được đặt lại SAU CÙNG.
pub fn apply_flags(window: &slint::Window, flags: &WindowFlags, applied: &mut Applied) {
    let Some(hwnd) = hwnd_of(window) else { return };
    let desktop = progman() as usize;
    let previous = applied.flags;
    let explorer_restarted = flags.layer.desktop_owner && desktop != applied.desktop;
    if previous == Some(*flags) && !explorer_restarted {
        return;
    }
    if previous.is_none_or(|p| p.ignore_mouse != flags.ignore_mouse) {
        window.with_winit_window(|w| {
            if let Err(e) = w.set_cursor_hittest(!flags.ignore_mouse) {
                eprintln!("không đổi được Bấm xuyên: {e}");
            }
        });
    }
    if previous.is_none_or(|p| p.layer != flags.layer) || explorer_restarted {
        // SAFETY: HWND thuộc tiến trình này; chủ sở hữu là Progman hoặc không có (ADR 0002).
        unsafe {
            let owner = if flags.layer.desktop_owner {
                progman()
            } else {
                std::ptr::null_mut()
            };
            SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, owner as isize);
            let level = if flags.layer.top {
                HWND_TOPMOST
            } else {
                HWND_NOTOPMOST
            };
            let keep = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
            SetWindowPos(hwnd, level, 0, 0, 0, 0, keep);
            if flags.layer.bottom {
                SetWindowPos(hwnd, HWND_BOTTOM, 0, 0, 0, 0, keep);
            }
        }
    }
    // SAFETY: HWND hợp lệ; đặt kiểu layered rồi độ đậm, luôn là bước cuối.
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_EXSTYLE);
        SetWindowLongW(hwnd, GWL_EXSTYLE, style | WS_EX_LAYERED as i32);
        SetLayeredWindowAttributes(hwnd, 0, alpha_byte(flags.opacity), LWA_ALPHA);
    }
    applied.flags = Some(*flags);
    applied.desktop = desktop;
}

/// Độ đậm phần trăm thành byte alpha; quá 100 thì coi là 100 để không bao giờ tràn `u8`.
fn alpha_byte(percent: u32) -> u8 {
    (percent.min(100) * 255 / 100) as u8
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

// ---- Một bản chạy ----

const MUTEX_PREFIX: &str = "Local\\vn.lunarwidget.native.";
const CLASS_PREFIX: &str = "VnLunarWidgetNative";

/// Mỗi thư mục dữ liệu là một "bản chạy": hai thư mục khác nhau chạy song song được
/// (app đã cài và bản thử, hoặc các lượt kiểm thử), cùng thư mục thì chỉ một.
fn instance_name(prefix: &str, data_dir: &std::path::Path) -> String {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in data_dir.to_string_lossy().to_lowercase().bytes() {
        hash = (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    }
    format!("{prefix}{hash:08x}")
}
/// Mã gửi kèm `WM_COPYDATA`: "hiện lại các widget".
const COPY_SHOW: usize = 0x4c41;
/// Mã gửi kèm `WM_COPYDATA`: làm một việc theo mã mục menu (dùng cho `--do` và kiểm thử).
const COPY_ACTION: usize = 0x4c42;
/// Mã mục menu dài nhất được nhận (ví dụ `tray:toggle:calendar`); dài hơn là bỏ.
const MAX_ACTION_BYTES: usize = 64;

/// Mã mục menu từ dữ liệu nhận được: chỉ nhận chữ ASCII hiển thị được và không quá `MAX_ACTION_BYTES`,
/// vì bất kỳ tiến trình nào cùng phiên đăng nhập cũng gửi được `WM_COPYDATA` tới cửa sổ này.
fn action_id(bytes: &[u8]) -> Option<String> {
    let valid = !bytes.is_empty()
        && bytes.len() <= MAX_ACTION_BYTES
        && bytes.iter().all(|b| b.is_ascii_graphic());
    valid.then(|| String::from_utf8_lossy(bytes).into_owned())
}

/// Chờ bản đang chạy trả lời tối đa chừng này; quá thì bỏ, không kẹt bản thứ hai.
const SEND_TIMEOUT_MS: u32 = 2000;

/// Gửi `WM_COPYDATA` có thời hạn (và bỏ ngay nếu bên nhận đã treo). `true` khi bên nhận đã xử lý.
///
/// # Safety
/// `target` phải là cửa sổ (có thể đã đóng), `data` trỏ tới `COPYDATASTRUCT` hợp lệ suốt lời gọi.
unsafe fn send_copydata(target: HWND, data: &COPYDATASTRUCT, timeout_ms: u32) -> bool {
    let mut result = 0usize;
    // SAFETY: theo hợp đồng của hàm; `result` là biến cục bộ nhận kết quả.
    let sent = unsafe {
        SendMessageTimeoutW(
            target,
            WM_COPYDATA,
            0,
            data as *const COPYDATASTRUCT as LPARAM,
            SMTO_ABORTIFHUNG,
            timeout_ms,
            &mut result,
        )
    };
    sent != 0
}

/// Giữ mutex cho tới khi thoát.
pub struct Instance(HANDLE);

impl Drop for Instance {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: tay cầm do `CreateMutexW` trả về, chỉ đóng một lần ở đây.
            unsafe { CloseHandle(self.0) };
        }
    }
}

pub enum Claim {
    /// Bản chạy đầu tiên.
    First(Instance),
    /// Đã có bản khác: đã nhắn nó hiện lại widget, bản này nên thoát.
    Second,
}

/// `action` là mã mục menu mà bản thứ hai nhờ bản đang chạy làm; không có thì chỉ nhờ hiện lại widget.
pub fn claim_single_instance(data_dir: &std::path::Path, action: Option<&str>) -> Claim {
    let name = wide(&instance_name(MUTEX_PREFIX, data_dir));
    // SAFETY: tên kết thúc bằng 0; thuộc tính bảo mật rỗng là hợp lệ.
    let (handle, error) = unsafe {
        let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        (handle, GetLastError())
    };
    // Không tạo được mutex thì cứ chạy như bản đầu, đừng chặn người dùng.
    if handle.is_null() || error != ERROR_ALREADY_EXISTS {
        return Claim::First(Instance(handle));
    }
    // SAFETY: handle vừa tạo; chuỗi kết thúc bằng 0; dữ liệu gửi nằm trong biến cục bộ suốt lúc gửi.
    unsafe {
        CloseHandle(handle);
        let class = wide(&instance_name(CLASS_PREFIX, data_dir));
        let target = FindWindowW(class.as_ptr(), std::ptr::null());
        if !target.is_null() {
            let text = action.unwrap_or_default().as_bytes();
            let data = COPYDATASTRUCT {
                dwData: if action.is_some() {
                    COPY_ACTION
                } else {
                    COPY_SHOW
                },
                cbData: text.len() as u32,
                lpData: text.as_ptr() as *mut std::ffi::c_void,
            };
            let _ = send_copydata(target, &data, SEND_TIMEOUT_MS);
        }
    }
    Claim::Second
}

type ActionHandler = Rc<dyn Fn(&str)>;
type ShowHandler = Rc<dyn Fn()>;

thread_local! {
    static ON_SHOW: RefCell<Option<ShowHandler>> = const { RefCell::new(None) };
    static ON_ACTION: RefCell<Option<ActionHandler>> = const { RefCell::new(None) };
}

/// Gọi hàm xử lý sau khi đã nhả `RefCell`: hàm xử lý được phép đăng ký lại hàm khác mà không panic.
fn run_action(id: &str) {
    let handler = ON_ACTION.with(|f| f.borrow().clone());
    if let Some(handler) = handler {
        handler(id);
    }
}

fn run_show() {
    let handler = ON_SHOW.with(|f| f.borrow().clone());
    if let Some(handler) = handler {
        handler();
    }
}

unsafe extern "system" fn message_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_COPYDATA && lparam != 0 {
        // SAFETY: với WM_COPYDATA, lparam trỏ tới COPYDATASTRUCT hợp lệ trong lúc xử lý.
        let data = unsafe { &*(lparam as *const COPYDATASTRUCT) };
        if data.dwData == COPY_ACTION && !data.lpData.is_null() {
            // Quá dài thì bỏ ngay, không đọc vùng nhớ do bên gửi tự khai.
            if data.cbData as usize > MAX_ACTION_BYTES {
                return 0;
            }
            // SAFETY: lpData trỏ tới cbData (đã giới hạn) byte hợp lệ trong lúc xử lý; chép ra trước khi hoãn.
            let bytes = unsafe {
                std::slice::from_raw_parts(data.lpData as *const u8, data.cbData as usize)
            };
            let Some(id) = action_id(bytes) else {
                return 0;
            };
            let _ = slint::invoke_from_event_loop(move || run_action(&id));
            return 1;
        }
        if data.dwData == COPY_SHOW {
            // Hoãn tới vòng lặp giao diện để không chạm trạng thái giữa chừng một thao tác khác.
            let _ = slint::invoke_from_event_loop(run_show);
            return 1;
        }
    }
    // SAFETY: chuyển nguyên tham số nhận được cho xử lý mặc định.
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

/// Mở cửa sổ ẩn nhận lời nhắn từ bản chạy thứ hai: hiện lại widget, hoặc làm một việc theo mã mục menu. Gọi trên luồng giao diện.
pub fn listen(
    data_dir: &std::path::Path,
    on_show: impl Fn() + 'static,
    on_action: impl Fn(&str) + 'static,
) {
    ON_SHOW.with(|f| *f.borrow_mut() = Some(Rc::new(on_show)));
    ON_ACTION.with(|f| *f.borrow_mut() = Some(Rc::new(on_action)));
    let class = wide(&instance_name(CLASS_PREFIX, data_dir));
    // SAFETY: các chuỗi kết thúc bằng 0 và sống suốt lời gọi; lớp đăng ký một lần cho tiến trình.
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let class_def = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(message_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: std::ptr::null_mut(),
            hCursor: std::ptr::null_mut(),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: class.as_ptr(),
        };
        RegisterClassW(&class_def);
        let window = CreateWindowExW(
            0,
            class.as_ptr(),
            class.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        );
        if window.is_null() {
            eprintln!(
                "không mở được cửa sổ nhận lời nhắn (lỗi {})",
                GetLastError()
            );
        }
    }
}

// ---- Khởi động cùng Windows ----

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const APPROVED_KEY: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run";
/// Giá trị Windows đọc là "đang bật".
const APPROVED_ON: [u8; 12] = [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// Giá trị khởi động cùng Windows, trùng với của bản 1.3.0 để nâng cấp vẫn tự khởi động.
pub const AUTOSTART_VALUE: &str = "LichAmDuong";

fn open_key(path: &str, access: u32) -> Option<HKEY> {
    let path = wide(path);
    let mut key: HKEY = std::ptr::null_mut();
    // SAFETY: đường dẫn kết thúc bằng 0; `key` là biến cục bộ nhận kết quả.
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            path.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            access,
            std::ptr::null(),
            &mut key,
            std::ptr::null_mut(),
        )
    };
    (status == ERROR_SUCCESS).then_some(key)
}

fn query(key: HKEY, name: &str) -> Option<Vec<u8>> {
    let name = wide(name);
    let mut size = 0u32;
    // SAFETY: lần đầu chỉ hỏi kích thước; lần hai ghi vào bộ đệm đúng cỡ.
    unsafe {
        let status = RegQueryValueExW(
            key,
            name.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut size,
        );
        if status != ERROR_SUCCESS {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        let status = RegQueryValueExW(
            key,
            name.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            data.as_mut_ptr(),
            &mut size,
        );
        (status == ERROR_SUCCESS).then(|| {
            data.truncate(size as usize);
            data
        })
    }
}

fn store(key: HKEY, name: &str, kind: u32, data: &[u8]) -> bool {
    let name = wide(name);
    // SAFETY: tên kết thúc bằng 0; `data` sống suốt lời gọi.
    unsafe {
        RegSetValueExW(
            key,
            name.as_ptr(),
            0,
            kind,
            data.as_ptr(),
            data.len() as u32,
        ) == ERROR_SUCCESS
    }
}

fn remove(key: HKEY, name: &str) {
    let name = wide(name);
    // SAFETY: tên kết thúc bằng 0; giá trị không có thì lỗi bị bỏ qua.
    unsafe { RegDeleteValueW(key, name.as_ptr()) };
}

/// Khóa Windows lưu cài đặt từng biểu tượng khay.
pub const TRAY_SETTINGS_KEY: &str = "Control Panel\\NotifyIconSettings";

/// Đặt `IsPromoted` cho các mục khay của `exe` dưới khóa `root`: biểu tượng nằm thẳng trên thanh tác vụ
/// thay vì trong ô mũi tên. Trả về số mục đã đặt; 0 là Windows chưa tạo mục.
pub fn pin_tray_icon(root: &str, exe: &std::path::Path) -> usize {
    let wanted = exe.to_string_lossy().to_lowercase();
    let root_path = wide(root);
    let mut parent: HKEY = std::ptr::null_mut();
    // SAFETY: đường dẫn kết thúc bằng 0; `parent` là biến cục bộ nhận kết quả. Mở để đọc, không tạo khóa.
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            root_path.as_ptr(),
            0,
            KEY_ENUMERATE_SUB_KEYS,
            &mut parent,
        )
    };
    if opened != ERROR_SUCCESS {
        return 0;
    }
    let mut names = Vec::new();
    loop {
        let mut name = [0u16; 256];
        let mut length = name.len() as u32;
        // SAFETY: bộ đệm `name` đủ chỗ cho `length` ký tự; các con trỏ tùy chọn để null.
        let status = unsafe {
            RegEnumKeyExW(
                parent,
                names.len() as u32,
                name.as_mut_ptr(),
                &mut length,
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if status != ERROR_SUCCESS {
            break;
        }
        names.push(String::from_utf16_lossy(&name[..length as usize]));
    }
    // SAFETY: khóa vừa mở.
    unsafe { RegCloseKey(parent) };
    let mut pinned = 0;
    for name in names {
        let Some(key) = open_key(&format!("{root}\\{name}"), KEY_SET_VALUE | KEY_QUERY_VALUE)
        else {
            continue;
        };
        let same = query(key, "ExecutablePath").is_some_and(|bytes| {
            let units: Vec<u16> = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u16::from_le_bytes(*pair))
                .take_while(|unit| *unit != 0)
                .collect();
            String::from_utf16_lossy(&units).to_lowercase() == wanted
        });
        if same && store(key, "IsPromoted", REG_DWORD, &1u32.to_le_bytes()) {
            pinned += 1;
        }
        // SAFETY: khóa vừa mở.
        unsafe { RegCloseKey(key) };
    }
    pinned
}

/// Windows chỉ coi là bật khi có giá trị `Run` và Task Manager chưa tắt nó (byte đầu chẵn).
pub fn autostart_enabled(value: &str) -> bool {
    let Some(run) = open_key(RUN_KEY, KEY_QUERY_VALUE) else {
        return false;
    };
    let present = query(run, value).is_some();
    // SAFETY: khóa vừa mở.
    unsafe { RegCloseKey(run) };
    if !present {
        return false;
    }
    let Some(approved) = open_key(APPROVED_KEY, KEY_QUERY_VALUE) else {
        return true;
    };
    let state = query(approved, value);
    // SAFETY: khóa vừa mở.
    unsafe { RegCloseKey(approved) };
    state
        .and_then(|bytes| bytes.first().copied())
        .is_none_or(|first| first % 2 == 0)
}

/// Ghi xong mà Windows vẫn hiểu khác ý muốn thì phải nói ra, không báo thành công.
fn autostart_result(wanted: bool, now: bool) -> Result<(), String> {
    match (wanted, now) {
        (true, false) => Err(
            "Windows vẫn đang tắt mục này; bật lại trong Task Manager, mục Ứng dụng khởi động"
                .into(),
        ),
        (false, true) => Err("Không xóa được mục khởi động cùng Windows".into()),
        _ => Ok(()),
    }
}

/// Bật hay tắt khởi động cùng Windows cho file chạy hiện tại.
pub fn set_autostart(value: &str, enabled: bool) -> Result<(), String> {
    let exe =
        std::env::current_exe().map_err(|e| format!("Không biết đường dẫn file chạy: {e}"))?;
    let command = format!("\"{}\"", exe.display());
    let run = open_key(RUN_KEY, KEY_SET_VALUE).ok_or("Không mở được khóa Run của Windows")?;
    let approved = open_key(APPROVED_KEY, KEY_SET_VALUE);
    let result = if enabled {
        let bytes: Vec<u8> = wide(&command)
            .iter()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        let ok = store(run, value, REG_SZ, &bytes);
        if let Some(approved) = approved {
            store(approved, value, REG_BINARY, &APPROVED_ON);
        }
        ok.then_some(())
            .ok_or_else(|| "Không ghi được mục khởi động cùng Windows".to_string())
    } else {
        remove(run, value);
        if let Some(approved) = approved {
            remove(approved, value);
        }
        Ok(())
    };
    // SAFETY: các khóa vừa mở.
    unsafe {
        RegCloseKey(run);
        if let Some(approved) = approved {
            RegCloseKey(approved);
        }
    }
    result.and_then(|()| autostart_result(enabled, autostart_enabled(value)))
}

/// Windows có đang bật hiệu ứng động không (Cài đặt > Trợ năng > Hiệu ứng hình ảnh). Tắt thì Pháp luân đứng yên.
pub fn animations_enabled() -> bool {
    let mut on: i32 = 1;
    // SAFETY: `on` là BOOL sống suốt lời gọi, đúng kích thước mà SPI_GETCLIENTAREAANIMATION ghi vào.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            &mut on as *mut i32 as *mut std::ffi::c_void,
            0,
        )
    };
    ok == 0 || on != 0
}

/// Mở hộp chọn màu của Windows trên luồng riêng để giao diện và hẹn giờ soát nhắc nhở không phải
/// chờ nó đóng; cửa sổ `owner` là chủ nên hộp thoại luôn nằm trên nó. Kết quả về qua kênh, `None`
/// khi người dùng hủy.
pub fn choose_color(owner: &slint::Window, initial: [u8; 3]) -> Receiver<Option<[u8; 3]>> {
    let owner = hwnd_of(owner).map_or(0, |handle| handle as isize);
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        // Không còn ai nhận khi Cài đặt đã đóng.
        let _ = tx.send(color_dialog(owner as HWND, initial));
    });
    rx
}

fn color_dialog(owner: HWND, initial: [u8; 3]) -> Option<[u8; 3]> {
    let mut custom = [0u32; 16];
    // SAFETY: CHOOSECOLORW toàn số và con trỏ; để 0 hết rồi điền các trường dùng tới.
    let mut dialog: CHOOSECOLORW = unsafe { std::mem::zeroed() };
    dialog.lStructSize = std::mem::size_of::<CHOOSECOLORW>() as u32;
    dialog.hwndOwner = owner;
    dialog.rgbResult =
        u32::from(initial[0]) | u32::from(initial[1]) << 8 | u32::from(initial[2]) << 16;
    dialog.lpCustColors = custom.as_mut_ptr();
    dialog.Flags = CC_RGBINIT | CC_FULLOPEN;
    // SAFETY: `dialog` và `custom` sống suốt lời gọi (hộp thoại chạy đồng bộ); lpCustColors trỏ 16 DWORD.
    if unsafe { ChooseColorW(&mut dialog) } == 0 {
        return None;
    }
    let c = dialog.rgbResult;
    Some([c as u8, (c >> 8) as u8, (c >> 16) as u8])
}

/// Âm báo của Windows khi có nhắc nhở.
pub fn alert_sound() {
    // SAFETY: MessageBeep chỉ nhận một hằng số.
    unsafe { MessageBeep(MB_ICONEXCLAMATION) };
}

fn foreground_window() -> HWND {
    // SAFETY: không nhận tham số, trả về handle hoặc null.
    unsafe { GetForegroundWindow() }
}

/// Vùng của cửa sổ đang làm việc, nếu nó che được thứ nằm dưới. Bỏ qua desktop, cửa sổ của chính app
/// và các lớp phủ trong suốt (layered hoặc bấm xuyên).
pub fn foreground_cover() -> Option<Rect> {
    let window = foreground_window();
    let mut owner = 0;
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: các lời gọi chỉ đọc; `owner` và `rect` sống suốt lời gọi, handle null hoặc đã đóng làm lời gọi trả 0.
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

fn class_of(window: HWND) -> String {
    let mut name = [0u16; 64];
    // SAFETY: bộ đệm đủ dài theo tham số truyền kèm; handle không hợp lệ trả 0.
    let length = unsafe { GetClassNameW(window, name.as_mut_ptr(), name.len() as i32) };
    String::from_utf16_lossy(&name[..length.max(0) as usize])
}

/// Cửa sổ báo không được che Task Manager: đó là lối thoát khi có sự cố.
pub fn foreground_is_task_manager() -> bool {
    let mut name = [0u16; 64];
    // SAFETY: bộ đệm đủ dài theo tham số truyền kèm; handle không hợp lệ trả 0.
    let length =
        unsafe { GetClassNameW(foreground_window(), name.as_mut_ptr(), name.len() as i32) };
    String::from_utf16_lossy(&name[..length.max(0) as usize]) == "TaskManagerWindow"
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

/// Giữ cửa sổ trên cùng mà không lấy focus. Task Manager đang ở trước thì đặt ngay dưới nó: đó là lối thoát khi có sự cố.
pub fn hold_on_top(window: &slint::Window, below_foreground: bool) {
    let Some(hwnd) = hwnd_of(window) else { return };
    if below_foreground {
        order(hwnd as isize, foreground_window());
    } else {
        order(hwnd as isize, HWND_TOPMOST);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROBE: &str = "LichAmDuongNativeTest";

    #[test]
    fn only_the_tray_entries_of_this_program_are_pinned_to_the_taskbar() {
        use windows_sys::Win32::System::Registry::RegDeleteTreeW;
        const ROOT: &str = "Software\\LichAmDuongTest\\NotifyProbe";
        let entry =
            |name: &str| open_key(&format!("{ROOT}\\{name}"), KEY_SET_VALUE | KEY_QUERY_VALUE);
        let text =
            |value: &str| -> Vec<u8> { wide(value).iter().flat_map(|u| u.to_le_bytes()).collect() };
        for (name, path) in [
            ("1", "C:\\Apps\\Lich\\lunar-widget.exe"),
            ("2", "C:\\khac\\lunar-widget.exe"),
        ] {
            let key = entry(name).unwrap();
            assert!(store(key, "ExecutablePath", REG_SZ, &text(path)));
            assert!(store(key, "IsPromoted", REG_DWORD, &0u32.to_le_bytes()));
            // SAFETY: khóa vừa mở.
            unsafe { RegCloseKey(key) };
        }

        let exe = std::path::Path::new("c:\\apps\\lich\\LUNAR-WIDGET.exe");
        assert_eq!(pin_tray_icon(ROOT, exe), 1);
        let promoted = |name: &str| {
            let key = entry(name).unwrap();
            let value = query(key, "IsPromoted");
            // SAFETY: khóa vừa mở.
            unsafe { RegCloseKey(key) };
            value
        };
        assert_eq!(promoted("1"), Some(1u32.to_le_bytes().to_vec()));
        assert_eq!(promoted("2"), Some(0u32.to_le_bytes().to_vec()));

        // SAFETY: chỉ xóa cây khóa thử do chính test tạo.
        unsafe {
            RegDeleteTreeW(
                HKEY_CURRENT_USER,
                wide("Software\\LichAmDuongTest").as_ptr(),
            )
        };
    }

    #[test]
    fn autostart_that_windows_still_refuses_is_reported() {
        assert!(autostart_result(true, false).is_err());
        assert!(autostart_result(false, true).is_err());
        assert!(autostart_result(true, true).is_ok());
        assert!(autostart_result(false, false).is_ok());
    }

    #[test]
    fn autostart_can_be_switched_on_and_off_without_touching_the_installed_entry() {
        let installed_before = autostart_enabled(AUTOSTART_VALUE);
        assert!(set_autostart(PROBE, true).is_ok());
        assert!(autostart_enabled(PROBE));
        assert!(set_autostart(PROBE, false).is_ok());
        assert!(!autostart_enabled(PROBE));
        // Thử bằng tên riêng, giá trị thật của app không bị đụng tới.
        assert_eq!(autostart_enabled(AUTOSTART_VALUE), installed_before);
    }

    #[test]
    fn sending_to_a_window_that_never_answers_gives_up_instead_of_blocking() {
        let dir = std::env::temp_dir().join("lunar-send-timeout-test");
        let thread_dir = dir.clone();
        // Cửa sổ nhận nằm ở luồng khác và luồng đó ngủ, không bơm tin nhắn: giống bản đang treo.
        let hung = std::thread::spawn(move || {
            listen(&thread_dir, || {}, |_| {});
            std::thread::sleep(std::time::Duration::from_millis(2500));
        });
        std::thread::sleep(std::time::Duration::from_millis(400));
        let class = wide(&instance_name(CLASS_PREFIX, &dir));
        // SAFETY: tên lớp kết thúc bằng 0 và sống suốt lời gọi.
        let target = unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) };
        assert!(!target.is_null(), "không thấy cửa sổ nhận");
        let data = COPYDATASTRUCT {
            dwData: COPY_SHOW,
            cbData: 0,
            lpData: std::ptr::null_mut(),
        };
        let started = std::time::Instant::now();
        // SAFETY: `target` vừa tìm thấy; `data` sống suốt lời gọi.
        let answered = unsafe { send_copydata(target, &data, 300) };
        assert!(!answered);
        assert!(started.elapsed() < std::time::Duration::from_millis(1500));
        hung.join().unwrap();
    }

    #[test]
    fn opacity_maps_to_a_byte_and_never_overflows() {
        assert_eq!(alpha_byte(0), 0);
        assert_eq!(alpha_byte(10), 25);
        assert_eq!(alpha_byte(50), 127);
        assert_eq!(alpha_byte(100), 255);
        assert_eq!(alpha_byte(101), 255);
        assert_eq!(alpha_byte(u32::MAX), 255);
    }

    #[test]
    fn a_handler_may_register_another_handler_while_it_runs() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = seen.clone();
        ON_ACTION.with(|f| {
            *f.borrow_mut() = Some(Rc::new(move |id: &str| {
                log.borrow_mut().push(id.to_string());
                // Đăng ký lại ngay trong lúc chạy: trước đây là BorrowMutError.
                let again = log.clone();
                ON_ACTION.with(|g| {
                    *g.borrow_mut() = Some(Rc::new(move |id: &str| {
                        again.borrow_mut().push(format!("lần hai {id}"))
                    }))
                });
            }))
        });
        run_action("a");
        run_action("b");
        assert_eq!(*seen.borrow(), ["a", "lần hai b"]);
        run_show();
    }

    #[test]
    fn only_short_printable_ascii_ids_are_accepted_from_other_processes() {
        assert_eq!(
            action_id(b"tray:show-all").as_deref(),
            Some("tray:show-all")
        );
        assert_eq!(
            action_id(&[b'a'; MAX_ACTION_BYTES]).map(|s| s.len()),
            Some(64)
        );
        assert_eq!(action_id(&[b'a'; MAX_ACTION_BYTES + 1]), None);
        assert_eq!(action_id(b""), None);
        assert_eq!(action_id(b"tray:\x00x"), None);
        assert_eq!(action_id(b"tray: show"), None);
        assert_eq!(action_id("tray:ế".as_bytes()), None);
        assert_eq!(action_id(&[0xff, 0xfe]), None);
    }
}
