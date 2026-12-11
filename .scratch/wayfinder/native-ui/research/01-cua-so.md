# Cửa sổ Slint trên Windows: hành vi nào làm bằng API nào

Phạm vi: Slint 1.19.1, backend winit (`i-slint-backend-winit` 1.19.1, winit 0.30.13), renderer phần mềm (softbuffer 0.4.8). Nguồn chính là mã nguồn crate trong `~/.cargo/registry`, đối chiếu với mã hiện tại của app. Tài liệu web chưa được đối chiếu; mọi chỗ ghi "chưa xác minh" cần thử nghiệm trên máy thật.

Đường dẫn viết tắt:
- `SLINT` = `C:/Users/slook/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`
- `APP` = `e:/VIBE_APP/Luna/Lunar_rust/src-tauri/src/`

## Bảng kết luận

Cột "Cách làm": **S** = API Slint, **W** = winit qua `WinitWindowAccessor` (`slint::winit_030`), **H** = Win32 trên HWND (lấy từ winit), **X** = không làm được bằng công cụ có sẵn, phải tự viết.

| Hành vi | Cách làm | Ghi chú và nguồn |
|---|---|---|
| Ẩn khỏi thanh tác vụ | **W** (hook khi tạo) hoặc **W** (runtime) | Slint không có thuộc tính. Dùng `BackendBuilder::with_window_attributes_hook(|a| a.with_skip_taskbar(true))` (`SLINT/i-slint-backend-winit-1.19.1/lib.rs:346`), hoặc `WindowExtWindows::set_skip_taskbar` (`SLINT/winit-0.30.13/src/platform/windows.rs:274, 373`). App hiện dùng `skip_taskbar(true)` của Tauri (`APP/alarm.rs:282`). |
| Lớp: trên cùng | **S** | `always-on-top` (`SLINT/i-slint-compiler-1.19.1/builtin_elements.rs:2260`), đổi thành `set_window_level` (`SLINT/i-slint-backend-winit-1.19.1/winitwindowadapter.rs:2173-2181`). |
| Lớp: bình thường | **S** | `always-on-top: false`. |
| Lớp: gắn desktop (ADR 0002) | **H** | Không có API nào của Slint hay winit. App đặt `GWLP_HWNDPARENT` = Progman và `SetWindowPos(HWND_BOTTOM)` (`APP/win32.rs:35-68`). `with_owner_window` của winit chỉ dùng lúc tạo cửa sổ (`SLINT/winit-0.30.13/src/platform/windows.rs:467`), nên đổi chủ sở hữu lúc chạy phải là Win32. Lấy HWND qua `window_handle()` của winit (chưa xác minh đường đi qua accessor). |
| Bấm xuyên | **W** | `Window::set_cursor_hittest(false)` (`SLINT/winit-0.30.13/src/window.rs:1575`; Windows đặt cờ `IGNORE_CURSOR_EVENT`, `SLINT/winit-0.30.13/src/platform_impl/windows/window.rs:632-642`). Slint không có API này. App hiện gọi `set_ignore_cursor_events` của Tauri (`APP/input.rs:124`). |
| Độ đậm cửa sổ (khi cửa sổ cũng trong suốt từng điểm ảnh) | **Không làm được** bằng Slint; **H** nếu tự làm, chưa xác minh | Không thấy thuộc tính độ đậm ở cấp `Window` trong builtin (`builtin_elements.rs`). Renderer phần mềm đưa ảnh qua softbuffer, và `win32.rs` của softbuffer dùng `BitBlt(..., SRCCOPY)` (`SLINT/softbuffer-0.4.8/src/backends/win32.rs:189`), bỏ qua byte alpha. Trong suốt từng điểm ảnh trên Windows với renderer này **chưa xác minh**. Muốn độ đậm riêng cần `WS_EX_LAYERED` + `SetLayeredWindowAttributes` (H), nhưng hai cách không dùng chung được với alpha từng điểm ảnh (`UpdateLayeredWindow`), chưa xác minh. |
| Kéo cửa sổ không viền | **S** | Phần tử `WindowMoveArea` (`SLINT/i-slint-core-1.19.1/items/input_items.rs:291-355`): kéo quá ngưỡng thì gọi `start_window_move` → `winit drag_window` (`SLINT/i-slint-backend-winit-1.19.1/winitwindowadapter.rs:2309-2311`). Phần tử này có trong builtin (`SLINT/i-slint-compiler-1.19.1/builtin_elements.rs:2335`). |
| Đổi kích thước cửa sổ không viền | **S** (chỉ winit) | `no-frame: true` và `resize-border-width` (`builtin_elements.rs:2285-2296`). Tài liệu ghi rõ `resize-border-width` "This property is winit only for now". Đi qua `drag_resize_window` (`SLINT/i-slint-backend-winit-1.19.1/drag_resize_window.rs:28`). |
| Hít mép (snap) | **X** | Không có API nào. App tự tính trong `APP/snap.rs`, rồi đặt vị trí bằng `set_position` của Slint (`api.rs:554`) hoặc `set_position` của Tauri. |
| Đa màn hình | **S** (vị trí, kích thước) + **W** (liệt kê màn hình) | Slint có `position()`, `set_position()`, `size()`, `set_size()`, `scale_factor()` (`SLINT/i-slint-core-1.19.1/api.rs:541-567`). Slint không có danh sách màn hình (không tìm thấy `available_monitors` trong `slint`, `i-slint-core`, backend). Dùng `Window::available_monitors()` và `current_monitor()` của winit (`SLINT/winit-0.30.13/src/window.rs`, mục "Monitor info") qua accessor. |
| DPI riêng từng màn hình | **S** + **W**, phần xử lý khi đổi DPI là **X** | Winit đặt `PerMonitorV2` (`SLINT/winit-0.30.13/src/platform_impl/windows/dpi.rs:24-33`). `scale_factor()` là của Slint (`api.rs:541`). Khi cửa sổ sang màn hình khác DPI, Windows tự co cửa sổ; app phải đặt lại vị trí và kích thước (`APP/alarm.rs:290-292`). Chưa xác minh là Slint có tự xử lý sự kiện này. |
| Tạo và hủy cửa sổ lúc chạy | **S** | Tạo bằng constructor của component, `show()` / `hide()` (`api.rs:508-515`). Hủy khi bỏ hết tham chiếu. Lưu ý: cửa sổ ẩn vẫn còn sống nếu còn giữ `Arc` của winit window; backend sẽ cảnh báo (`SLINT/i-slint-backend-winit-1.19.1/lib.rs:719`). |
| Chặn đóng cửa sổ báo | **S** | `on_close_requested` trả về `CloseRequestResponse::KeepWindowShown` (`SLINT/i-slint-core-1.19.1/api.rs:458-464, 530`). Winit `CloseRequested` được chuyển thành sự kiện này (`SLINT/i-slint-backend-winit-1.19.1/winitwindowadapter.rs:1535`). Alt+F4 cũng vào đường này. App hiện làm bằng `prevent_close` (`APP/lib.rs:99`). |
| Cửa sổ báo phủ toàn màn hình | **S** | Vị trí và kích thước bằng `set_position` / `set_size`, không khung bằng `no-frame`, luôn trên cùng bằng `always-on-top` (`api.rs:554, 567`; `builtin_elements.rs:2260`). Dùng `set_fullscreen` (`api.rs:578`) thì chưa xác minh có che thanh tác vụ không. |
| Chặn menu Alt (SC_KEYMENU) | **H** | Không có API. App gắn subclass lên HWND (`APP/win32.rs:181-206`). Lấy HWND qua winit, chưa xác minh đường đi qua accessor. |
| Nhận biết cửa sổ bị che | **H** | winit không phát sự kiện `Occluded` trên Windows (không có trong `platform_impl/windows`; tài liệu của `Occluded` chỉ nói iOS, macOS, X11, Web: `SLINT/winit-0.30.13/src/event.rs:406-426`). App dùng `GetForegroundWindow` và `GetWindowRect` (`APP/win32.rs:95-127`). |

## Rủi ro chính

1. **Trong suốt từng điểm ảnh với renderer phần mềm trên Windows (chưa xác minh, rủi ro cao).** softbuffer 0.4.8 ghi bằng `BitBlt` `SRCCOPY` (`SLINT/softbuffer-0.4.8/src/backends/win32.rs:189`), nên byte alpha có thể không đến được DWM. Winit chỉ bật `DwmEnableBlurBehindWindow` khi `transparent` (`SLINT/winit-0.30.13/src/platform_impl/windows/window.rs:1231-1244`). Có thể cửa sổ trong suốt sẽ hiện đen hoặc không có nền. Cần thử nghiệm trên máy thật trước khi chọn renderer phần mềm.
2. **Gắn desktop dựa vào hành vi không được tài liệu hóa của Progman.** Đây là Win32 thuần trên HWND (`APP/win32.rs:35-68`). Slint chỉ đổi lớp khi giá trị `always-on-top` thay đổi (`winitwindowadapter.rs:2173-2181`), nên có thể không đồng bộ với `HWND_BOTTOM`. Đã ghi trong ADR 0002, cần kiểm lại sau mỗi bản Windows lớn.
3. **Phụ thuộc vào accessor của winit.** Hầu hết hành vi cửa sổ (bấm xuyên, ẩn khỏi thanh tác vụ, HWND) chỉ dùng được khi cửa sổ winit đã được tạo (`SLINT/i-slint-backend-winit-1.19.1/lib.rs:1169-1260`). Cửa sổ ẩn có thể không có winit window; cần chờ vòng lặp sự kiện.
4. **Không có sự kiện che khuất từ winit trên Windows.** Vòng lặp phát hiện che khuất phải tự poll Win32 (`APP/input.rs:77`), và chỉ đúng với cửa sổ đang làm việc, không phủ mọi trường hợp.
5. **Đổi DPI giữa các màn hình.** Windows tự co cửa sổ, app phải đặt lại (`APP/alarm.rs:290`). Chưa xác minh là Slint xử lý đúng việc này.
6. **Hai đường vẽ lệch nhau.** Renderer phần mềm đi qua winit + softbuffer, không dùng chung đường với renderer GPU. Các hành vi trên có thể khác nhau giữa các renderer.

## Chưa xác minh

- Tài liệu web chính thức của Slint, winit và Microsoft chưa được đối chiếu. Mọi trích dẫn đều là mã nguồn trong registry.
- Hành vi thực tế trên máy (trong suốt, co DPI, phủ thanh tác vụ, Progman) chưa được chạy thử.
- Đường đi HWND qua `window_handle()` của winit khi dùng accessor chưa được kiểm trong mã.
