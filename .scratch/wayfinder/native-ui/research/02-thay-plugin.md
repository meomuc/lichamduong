# 02. Thay các plugin Tauri bằng gì (Slint 1.19.1, thuần Rust, Windows)

- Ngày: 11/12/2026
- Ticket: `.scratch/wayfinder/native-ui/tickets/02-thay-plugin-tauri.md`
- Phạm vi: chỉ đọc mã nguồn cục bộ, registry crate và tài liệu chính thức. Không sửa file nào khác.
- Ghi chú về nguồn: `~/.cargo/registry` chứa các phiên bản đã khóa trong `Cargo.lock`. Các mục đánh dấu **[Chưa xác minh]** chưa đối chiếu được với nguồn chính.

## Bảng khuyến nghị

| Dịch vụ Tauri hiện tại | Thay bằng | Phiên bản | Phụ thuộc thêm | Ghi chú |
|---|---|---|---|---|
| Khay hệ thống + menu (`tray.rs`, `menu.rs`) | `SystemTrayIcon` của Slint, feature `system-tray` (đã nằm trong default của `slint`) | slint 1.19.1 | Không thêm. Trên Windows Slint gọi `Shell_NotifyIconW` và `TrackPopupMenu` trực tiếp | Hỗ trợ submenu, mục đánh dấu được (checkable), separator, mục vô hiệu, sự kiện nhấp chuột trái. Không cần crate `tray-icon` (kéo theo `muda`). |
| Thông báo Windows (`alarm.rs`) | `tauri-winrt-notification` (WinRT toast, cùng crate mà plugin đang dùng bên dưới) | 0.8.1 | Không có runtime async | Bắt buộc có shortcut Start Menu mang `System.AppUserModel.ID`, nếu không toast không hiện. |
| Chỉ một bản (`lib.rs`) | Mutex có tên + cửa sổ ẩn + `WM_COPYDATA`, tự viết bằng `windows-sys` | windows-sys 0.61.2 (đã có) | Không thêm crate | Đây là cách plugin đang làm. Chỉ cần thêm feature Win32 vào `windows-sys`. |
| Tự khởi động (`settings.rs`, `tray.rs`) | Ghi trực tiếp registry `HKCU\...\Run` và `StartupApproved\Run` | winreg 0.56.0 hoặc windows-sys | Chỉ một crate nhỏ | Xem mục 4 về giá trị cần giữ đúng. |
| HTTP của `xemngay/` (`block_on`, `reqwest::Client`) | `ureq` (blocking, rustls) chạy trên `std::thread` | ureq 3.6.0 | Bỏ `tokio`, `reqwest`, `tauri::async_runtime` | Cần kiểm chứng hai điểm (xem mục 5). |
| Giấy phép Slint | Royalty-free 2.0, mục 2(a) hoặc (b) | - | - | Xem mục 6. |

Điều kiện kèm theo: không dùng `tray-icon` (0.27.0 trong `Cargo.lock`) trừ khi Slint không đáp ứng yêu cầu menu. Mục này chưa được thử trên thiết bị thật.

## 1. Khay hệ thống và menu

**Mã hiện tại cần gì** (`src-tauri/src/tray.rs`, `menu.rs`):
- Mục văn bản có vô hiệu hóa (`MenuItem::with_id(..., enabled)`), ví dụ "Nhắc kế tiếp" và "Ẩn tất cả".
- Mục đánh dấu (`CheckMenuItem`): các widget hiển thị, "Bấm xuyên qua", "Khóa vị trí", theme.
- Submenu: "Nhắc hôm nay (n)", "Theme".
- Separator.
- Dựng lại menu khi trạng thái đổi (`Model` so sánh bằng `PartialEq`).
- Sự kiện chuột: `TrayIconEvent` (nhấp trái) và sự kiện chọn mục.

**Slint 1.19.1 có gì**:
- Feature `system-tray = ["i-slint-core/system-tray"]` (`slint-1.19.1/Cargo.toml` dòng 211). Feature này nằm trong `default` của `slint` (dòng 130) cùng `renderer-femtovg`. Dự án cần `default-features = false` để tránh femtovg và kéo thêm dependency.
- Trên Windows, backend nằm ở `i-slint-core-1.19.1/items/system_tray/windows.rs` (475 dòng). Mô tả đầu file: "Windows system tray backend using the `Shell_NotifyIconW` API directly".
- Có `MF_CHECKED`, `MF_GRAYED`/`MF_DISABLED`, `MF_SEPARATOR`, `MF_POPUP` (submenu), `TrackPopupMenu`. Cả chuột phải (`WM_RBUTTONUP`, `WM_CONTEXTMENU`) và chuột trái (`WM_LBUTTONUP`) đều được xử lý. Xem `windows.rs` dòng 265-277 và 439-464.
- Không có `NIF_INFO` (balloon). Không cần cho app này vì thông báo dùng WinRT.
- Trên Windows, `SystemTrayIcon` không kéo `ksni` (ksni chỉ dành cho Linux).

**Khoảng trống cần kiểm chứng [Chưa xác minh]**:
- Tooltip nhiều dòng (`tooltip()` trong `tray.rs`) có hiển thị đúng không. Slint đặt `set_tooltip` nhưng chưa đọc giới hạn độ dài.
- Dựng lại menu khi đang mở có gây nhấp nháy không.
- `tray-icon` (0.27.0) dùng `muda` 0.22.2 và có thể cho menu đầy đủ hơn. Chỉ cần chuyển sang nếu bản Slint lộ thiếu.

## 2. Thông báo Windows và AppUserModelID

**Hiện tại**: `alarm.rs` dòng 206-211 gọi `app.notification().builder().title().body().show()`. Plugin (`tauri-plugin-notification-2.8.1/src/desktop.rs` dòng 511-516) đặt `notification.app_id(&self.identifier)` chỉ khi exe không nằm trong `target\debug` hoặc `target\release`. Identifier là `vn.lunarwidget.desktop` (`tauri.conf.json`).

**Yêu cầu của Microsoft**:
- "Without a valid shortcut installed in the Start screen or in All Programs, you cannot raise a toast notification from a desktop app." Nguồn: https://learn.microsoft.com/en-us/windows/win32/shell/enable-desktop-toast-with-appusermodelid
- Shortcut phải đặt `System.AppUserModel.ID` qua `IPropertyStore`, và ID phải được truyền vào `CreateToastNotifier(appId)` khi gửi. Nguồn: cùng trang trên và https://learn.microsoft.com/en-us/windows/win32/shell/quickstart-sending-desktop-toast (đã đối chiếu qua kết quả tìm kiếm, không mở trực tiếp).
- Định dạng AUMID: tối đa 128 ký tự, không có khoảng trắng, dạng `CompanyName.ProductName[.SubProduct][.Version]`. Nguồn: https://learn.microsoft.com/en-us/windows/win32/shell/appids
- Khuyến nghị đặt shortcut trong Windows Installer thay vì trong code app. Nguồn: trang "enable-desktop-toast" ở trên.

**Thư viện**: `tauri-winrt-notification` 0.8.1 (đã có trong registry, là crate mà plugin gọi). Nó là WinRT đơn thuần, không kéo tokio. `notify-rust` 4.19.0 là đa nền tảng và nặng hơn; không cần vì app chỉ chạy Windows.

**Hành động**:
- Giữ AUMID = `vn.lunarwidget.desktop` để không đổi định danh với bản đang phát hành.
- Tạo hoặc cập nhật shortcut Start Menu có `System.AppUserModel.ID` khi cài đặt hoặc khi khởi động lần đầu (`IShellLink` + `IPropertyStore`, qua `windows-sys`).
- **[Chưa xác minh]** Bộ cài Tauri hiện tại (NSIS) có tạo shortcut với AUMID hay không. Không có `tauri-bundler` trong registry cục bộ nên không kiểm tra được. Cần kiểm tra file shortcut thật trong `%APPDATA%\Microsoft\Windows\Start Menu\Programs` trên máy có bản cài hiện tại.
- Lưu ý: bản chạy `cargo run` sẽ không có shortcut này, toast sẽ không hiện trong dev.

## 3. Chỉ một bản chạy

**Hiện tại**: `lib.rs` dòng 54-56 dùng `tauri_plugin_single_instance`. Cách plugin làm (`tauri-plugin-single-instance-2.5.5/src/platform_impl/windows.rs`):
- `CreateMutexW` với tên cố định để phát hiện bản thứ hai.
- `FindWindowW` tìm cửa sổ ẩn của bản đầu, `AllowSetForegroundWindow`, rồi gửi `WM_COPYDATA` với đối số và thư mục hiện tại.

**Khuyến nghị**: tự viết bằng `windows-sys` (đã là dependency). Cần thêm feature `Win32_System_Threading` (`CreateMutexW`), `Win32_System_DataExchange` (`COPYDATASTRUCT`), và `Win32_UI_WindowsAndMessaging` đã có. Không cần crate mới. Phần việc gồm một cửa sổ ẩn với `WNDPROC` và một hàm `FindWindowW`. Hành vi cần giữ: lần mở thứ hai chỉ gọi `behavior::show_all`.

## 4. Tự khởi động cùng Windows

**Plugin đã ghi gì** (đã đọc trong `~/.cargo/registry`):
- `tauri-plugin-autostart-2.7.0/src/lib.rs` dùng crate `auto-launch` 0.6.1. Tên giá trị lấy từ `app.package_info().name`, vì `lib.rs` truyền `None` làm `app_name`. Đường dẫn exe lấy từ `current_exe()`.
- `auto-launch-0.6.1/src/windows.rs`:
  - Khóa: `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run` (`AL_REGKEY`, dòng 5), giá trị REG_SZ, tên = app_name, dữ liệu = command line có dấu ngoặc kép (`build_command_line`).
  - Bật: ghi thêm vào `HKLM` trước nếu được phép (`WindowsEnableMode::Dynamic`, mặc định), không được thì dùng `HKCU`. Sau đó ghi `StartupApproved\Run` với 12 byte `02 00 ... 00` (dòng 7, 9-11).
  - Tắt: xóa giá trị trong `Run`. Không xóa `StartupApproved`.
  - `is_enabled`: kiểm tra `Run` tồn tại và `StartupApproved` không bị tắt.

**Kiểm tra máy hiện tại (chỉ đọc, PowerShell `Get-ItemProperty`)**:
- `HKCU\...\Run\LichAmDuong` = `"C:\Users\slook\AppData\Local\LichAmDuong\lunar-widget.exe"` (có dấu ngoặc kép).
- `HKCU\...\StartupApproved\Run\LichAmDuong` = `{2, 0, 0, 0, ...}`.
- Có thêm một giá trị `lunar-widget` trong `Run`, không có trong code hiện tại. Đây có thể là dấu vết của bản cũ. Cần quyết định có xóa khi migrate không, nếu không sẽ khởi động hai lần.

**Thay thế bằng**: `winreg` 0.56.0 (hoặc `windows-sys` `RegSetValueExW`):
- Tên giá trị: `LichAmDuong` (lấy từ `productName` trong `tauri.conf.json`, đã khớp với máy hiện tại).
- Bật: `HKCU\...\Run\LichAmDuong` = `"<đường dẫn exe>"` (có ngoặc kép), và `StartupApproved\Run\LichAmDuong` = 12 byte `02 00 ...`.
- Tắt: xóa `Run\LichAmDuong`. Để `StartupApproved` như plugin làm.
- Không ghi `HKLM` (cần quyền admin, app không cần).
- Đọc trạng thái: `Run\LichAmDuong` có tồn tại và `StartupApproved` không bắt đầu bằng byte chẵn `02` là đã bật.

Lưu ý khi viết: đường dẫn exe phải được đặt trong ngoặc kép nếu có khoảng trắng.

## 5. Runtime bất đồng bộ cho `xemngay/`

**Hiện tại**: `xemngay/mod.rs` dùng `reqwest::Client` (feature `rustls-tls`, `gzip`), `async fn`, `response.chunk()`, redirect policy tùy chỉnh chỉ cho cùng site (dòng 99-115), timeout 15s. Các hàm được gọi qua `tauri::async_runtime::block_on` ở `worker.rs`/`commands.rs`. `commands.rs` dòng 98 còn dùng `tauri::async_runtime::spawn`.

**Khuyến nghị**: `ureq` 3.6.0 (blocking, không async), feature `rustls` (mặc định dùng `aws-lc-rs`). Chạy trên `std::thread` như các worker khác (`worker.rs` dòng 119, `behavior.rs` dòng 441 đã dùng `std::thread::spawn`). Nguồn: https://docs.rs/ureq/latest/ureq/ (đã mở trang, xác nhận blocking I/O, feature `rustls`, `rustls-webpki-roots`, `platform-verifier`).

**Hai điểm chưa xác minh [Chưa xác minh]**:
1. Redirect chỉ cùng site. Trang docs.rs chung không mô tả callback `Policy::custom`. Cách làm đề xuất: tắt redirect tự động và tự theo dõi `Location`, kiểm tra host trước khi theo. Cần đọc cấu hình redirect trong docs của `ureq` 3.x (trang cấu hình `Agent`/`Config`).
2. Giới hạn kích thước body. Trang chung không nói. Cách làm đề xuất: `body.as_reader().take(LIMIT)` (`Body::as_reader()` đã được xác nhận trên trang chung).

**Phương án khác**: giữ `reqwest` nhưng dùng `reqwest::blocking` (nó tự tạo runtime nội bộ, nặng hơn). Không đề xuất khi đã cần bỏ tokio để giảm bộ nhớ.

**Lợi ích**: bỏ `tokio` và `tauri::async_runtime`. Đây là dependency nặng nhất khi bỏ Tauri.

## 6. Điều kiện ghi công của Slint Royalty-free 2.0

Nguồn chính: `slint-1.19.1/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md` (đã đọc trong registry).

Mục 2 "License Conditions - Attribution": app phải làm **một** trong hai việc:
- (a) Hiển thị widget `AboutSlint` trong màn hình "About" hoặc hộp thoại truy cập được từ menu cấp cao nhất. Nếu không có màn hình About thì hiển thị trong "Splash Screen". Nguồn tham chiếu: https://docs.slint.dev/latest/docs/slint/reference/std-widgets/misc/aboutslint/
- (b) Hiển thị huy hiệu "Made with Slint" trên trang web công khai, nên ở nơi tải file cài đặt, và dễ thấy với người truy cập.

Giới hạn (mục 3):
- Không được phân phối hoặc công khai Slint một mình, không gắn vào app. Trường hợp này dùng GPL-3.0.
- Không dùng trong hệ thống nhúng.
- Không phân phối app có lộ API của Slint ra ngoài.
- Không xóa hoặc sửa thông báo bản quyền trong mã nguồn Slint.

Áp dụng cho dự án: app là "Desktop Application" (mục 1). Vì có khay và menu, cách (a) cần thêm mục "Giới thiệu" truy cập từ menu khay hoặc màn hình Cài đặt. Cách (b) cần trang web tải về.

## Rủi ro hàng đầu

1. **Toast không hiện nếu thiếu shortcut có AUMID.** Không báo lỗi rõ ràng. Cần kiểm tra trên máy sạch, và kiểm tra bản cài hiện tại có tạo shortcut không [Chưa xác minh].
2. **Giá trị `lunar-widget` cũ trong `Run`** có thể khiến app khởi động hai lần sau khi chuyển. Cần migrate hoặc xóa có chủ đích.
3. **Dựng lại menu Slint trên Windows** chưa thử với nhiều mục động. Nếu lỗi, `tray-icon` là phương án dự phòng.
4. **Redirect và giới hạn kích thước của `ureq`** cần kiểm chứng trước khi bỏ `reqwest`. Ảnh hưởng đến bảo mật (chỉ cùng site) và bộ nhớ (giới hạn body).
5. **Giấy phép**: nếu bỏ mục About hoặc huy hiệu, app vi phạm điều kiện Royalty-free. Cần thêm vào checklist phát hành.

## Nguồn

Mã nguồn cục bộ (đường dẫn đầy đủ trong `~/.cargo/registry/src/<index>/`):
- `tauri-plugin-autostart-2.7.0/src/lib.rs` (dòng 82-117, `enable`, `disable`, `is_enabled`)
- `auto-launch-0.6.1/src/windows.rs` (dòng 1-170, registry key, StartupApproved, bật/tắt)
- `tauri-plugin-notification-2.8.1/src/desktop.rs` (dòng 495-516, `app_id`)
- `tauri-plugin-single-instance-2.5.5/src/platform_impl/windows.rs` (CreateMutexW, FindWindowW, WM_COPYDATA)
- `slint-1.19.1/Cargo.toml` (dòng 130, 211; default features)
- `slint-1.19.1/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md` (mục 1, 2, 3)
- `i-slint-core-1.19.1/items/system_tray/windows.rs` (Shell_NotifyIconW, TrackPopupMenu, MF_*)
- `i-slint-core-1.19.1/Cargo.toml` (dòng 110-115, feature `system-tray`)
- `tray-icon-0.27.0` (phiên bản đã khóa trong `src-tauri/Cargo.lock`, dòng 4514)
- `tauri-winrt-notification-0.8.1`, `ureq` (xem registry)

Mã của dự án (đường dẫn tương đối tới `e:\VIBE_APP\Luna\Lunar_rust\src-tauri\`):
- `src/tray.rs` (dòng 1-150), `src/menu.rs`, `src/settings.rs` (dòng 59-70), `src/alarm.rs` (dòng 206-211)
- `src/lib.rs` (dòng 52-61, plugin đăng ký)
- `src/xemngay/mod.rs` (dòng 99-163, reqwest, redirect, chunk)
- `Cargo.toml`, `Cargo.lock`, `tauri.conf.json` (`productName`, `identifier`)

Tài liệu Microsoft (truy cập 11/12/2026):
- https://learn.microsoft.com/en-us/windows/win32/shell/enable-desktop-toast-with-appusermodelid (shortcut bắt buộc)
- https://learn.microsoft.com/en-us/windows/win32/shell/appids (định dạng AUMID, 128 ký tự)
- https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-quickstart (dành cho app đóng gói MSIX, không áp dụng trực tiếp cho app này)

Tài liệu khác:
- https://docs.rs/ureq/latest/ureq/ (ureq 3.6.0, blocking, feature rustls)
- https://docs.slint.dev/latest/docs/slint/reference/std-widgets/misc/aboutslint/ (widget AboutSlint)

Không xác minh được (ghi nhận):
- Phiên bản mới nhất của `tray-icon`, `winreg`, `tauri-winrt-notification` trên crates.io (không lấy được trang crates.io; chỉ có phiên bản trong registry cục bộ).
- Bộ cài Tauri hiện tại có tạo shortcut AUMID không.
- Cấu hình redirect tùy chỉnh và giới hạn kích thước body của `ureq` 3.6.0.
- Hành vi dựng menu động của `SystemTrayIcon` trên Windows khi chạy thật.
