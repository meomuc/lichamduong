# Nghiên cứu 03: Nâng cấp đè lên bản 1.3.0

Ngày: 11/12/2026. Ticket: `.scratch/wayfinder/native-ui/tickets/03-nang-cap-de-len-1-3-0.md`.
Phạm vi: chỉ đọc. Không chạy bộ cài, không sửa file, không đổi trạng thái git.

## Kết luận trước

1. **Bộ cài Tauri NSIS hiện tại đã nâng cấp đè đúng cách**, miễn là bản mới giữ nguyên: `productName` (`LichAmDuong`), `identifier` (`vn.lunarwidget.desktop`), `installMode` (`currentUser`), tên `MainBinaryName` (`lunar-widget.exe`). Nhờ vậy khóa gỡ cài đặt ghi đè đúng khóa cũ, không tạo mục thứ hai.
2. **Rủi ro lớn nhất là mục tự khởi động bị mất khi người dùng chọn đường mặc định.** Khi phát hiện bản cũ, trang "Reinstall" chọn sẵn tùy chọn "gỡ trước khi cài". Nhánh này chạy `uninstall.exe` cũ không có `/UPDATE`, nên khóa `Run\LichAmDuong` bị xóa. Bản mới không ghi lại khóa này. Cần sửa (xem mục 5).
3. **Dữ liệu người dùng không bị xóa** trong nhánh nâng cấp thường, vì ô "Xóa dữ liệu ứng dụng" mặc định không tick. Dữ liệu chỉ bị xóa khi tick ô này hoặc chạy `/DELETEAPPDATA`.
4. **Không nên đổi sang cargo-packager cho bản này.** Tài liệu công khai không nói gì về khóa gỡ cài đặt hay hành vi nâng cấp của nó (chưa xác minh được). Giữ bộ cài NSIS của Tauri và chỉnh bằng hook hoặc `template` tùy chỉnh.

## 1. Vị trí cài đặt

| Mục | Giá trị | Nguồn |
|---|---|---|
| Chế độ cài | `currentUser` (không cần quyền admin) | `tauri.conf.json` không khai báo `installMode`, nên dùng mặc định. Xác nhận trong `installer.nsi` dòng 14–16 và 335–336: `!define INSTALLMODE "currentUser"`. |
| Thư mục cài | `$LOCALAPPDATA\LichAmDuong` | `installer.nsi` dòng 335–336. Trên máy này: `C:\Users\slook\AppData\Local\LichAmDuong` (quan sát được, `Get-ChildItem`). |
| File cài | `lunar-widget.exe`, `uninstall.exe`, `LICENSE.txt`, `PRIVACY.md`, `THIRD-PARTY-NOTICES.txt` | `installer.nsi` dòng 395–410. |
| Khóa cài đặt lưu trong registry | `HKCU\Software\Anh Tiên Sinh\LichAmDuong` (giá trị `""` = `$INSTDIR`) | `installer.nsi` dòng 413; `RestorePreviousInstallLocation` dòng 644–646. |

Mặc định đã được xác nhận bởi tài liệu: "installed for the current user only" và cài vào `%LOCALAPPDATA%`. Nguồn: https://v2.tauri.app/distribute/windows-installer/ (mục "Install Modes").

## 2. Registry

**Khóa gỡ cài đặt (Add/Remove Programs):** `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\LichAmDuong`.
Các giá trị ghi bởi `installer.nsi` dòng 422–444: `MainBinaryName`, `DisplayName`, `DisplayIcon`, `DisplayVersion` (`1.3.0`), `Publisher`, `InstallLocation`, `UninstallString`, `NoModify`, `NoRepair`, `EstimatedSize`.
Khóa này có thật trên máy: `reg query` trả về đủ các giá trị trên, `DisplayVersion = 1.3.0`.

**Mục tự khởi động:** `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, giá trị `LichAmDuong` (REG_SZ, trỏ tới `lunar-widget.exe`). Quan sát bằng `reg query`.
- Plugin ghi qua thư viện `auto-launch` 0.6.1 (đúng phiên bản trong `src-tauri/Cargo.lock`). Đường dẫn khóa `SOFTWARE\Microsoft\Windows\CurrentVersion\Run` ở `auto-launch-0.6.1/src/windows.rs` dòng 5. Tên giá trị lấy từ `app_name` (`auto-launch-0.6.1/src/windows.rs` dòng 76, 84).
- Tên giá trị là `LichAmDuong` chứ không phải `lunar-widget`. Đây là điều quan sát được. Mã nguồn cho thấy plugin dùng `app.package_info().name` khi không có `app_name` (`tauri-plugin-autostart-2.7.0/src/lib.rs` dòng 225–228), còn tên đó được lấy từ `productName`. Chưa kiểm tra mục này trong mã nguồn Tauri, nên đánh dấu là **quan sát, chưa xác minh nguồn**.
- Khi có bật, `StartupApproved\Run` cũng có giá trị `LichAmDuong`. Đây là trạng thái do Windows quản lý.

**Khóa cài đặt cấp công ty:** `HKCU\Software\Anh Tiên Sinh` và `...\LichAmDuong` được xóa khi gỡ với "xóa dữ liệu" (`installer.nsi` dòng 599–605).

## 3. Lối tắt

- Menu Start: `%APPDATA%\Microsoft\Windows\Start Menu\Programs\LichAmDuong.lnk`. Tạo bởi `shortcuts.nsh` dòng 54–55. Có trên máy.
- Desktop: `$DESKTOP\LichAmDuong.lnk`. Tạo bởi `shortcuts.nsh` dòng 78–79 (và tùy chọn ở trang kết thúc). Có trên máy.
- Gỡ cài đặt xóa cả hai, nhưng chỉ khi trỏ đúng tới `$INSTDIR\lunar-widget.exe` (`installer.nsi` dòng 553–574).

## 4. Dữ liệu người dùng và WebView2

| Dữ liệu | Đường dẫn | Nguồn |
|---|---|---|
| `settings.json`, `reminders.json`, `pinned.json`, `.window-state.json`, các bản sao lưu `*.before-*.json`, thư mục `cache\` | `%APPDATA%\vn.lunarwidget.desktop\` (Roaming) | `src-tauri/src/lib.rs` dòng 63–72 dùng `app.path().app_data_dir()`. Tauri ánh xạ `app_data_dir` sang `data_dir()`, khớp với `path/desktop.rs` dòng 251–256. Đã kiểm tra thư mục: có các file trên. |
| WebView2 (`EBWebView\`) | `%LOCALAPPDATA%\vn.lunarwidget.desktop\EBWebView` | Tauri gán `data_directory = app_local_data_dir()` khi không có cấu hình (`tauri-2.13.0/src/manager/webview.rs` dòng 580–593). Đã thấy thư mục `EBWebView` trên máy. |
| Cài đặt ứng dụng (không phải dữ liệu) | `%LOCALAPPDATA%\LichAmDuong` | Thư mục cài đặt, mục 1. |

**Dữ liệu WebView2 còn lại khi gỡ:** Thư mục `%LOCALAPPDATA%\vn.lunarwidget.desktop` (gồm `EBWebView`, `cache`) và `%APPDATA%\vn.lunarwidget.desktop` **không** bị xóa khi gỡ bình thường. Chỉ bị xóa khi tick "Xóa dữ liệu ứng dụng" (`installer.nsi` dòng 596–609, `RmDir /r` cả hai thư mục).

Cờ điều khiển:
- `/DELETEAPPDATA` đặt sẵn ô tick (`pages/uninstall-confirm.nsh` dòng 36–38, `installer.nsi` dòng 512–514).
- Ô tick không đặt sẵn khi chạy GUI. Mặc định là **không xóa**.

## 5. Luồng nâng cấp đè khi gặp bản 1.3.0

Được xác định từ `pages/reinstall.nsh` và `installer.nsi`:

1. `.onInit` và `PageReinstall` so sánh `DisplayVersion` cũ với `1.x` mới bằng `SemverCompare` (`reinstall.nsh` dòng 114). Kết quả `1` tức là nâng cấp.
2. Trang "Reinstall" hiện với tùy chọn đầu được chọn sẵn: **"Gỡ bỏ trước khi cài đặt"** (`reinstall.nsh` dòng 132, 137, nhánh `ReinstallPageCheck` mặc định = 1).
3. Nếu chọn tùy chọn đầu, `PageLeaveReinstall` chạy `uninstall.exe` cũ với `_?=<thư mục>`, **không có `/UPDATE`** (`reinstall.nsh` dòng 241–246).
4. Gỡ cũ (không ở chế độ `UpdateMode`) xóa khóa `Run\LichAmDuong`, lối tắt và khóa Uninstall (`installer.nsi` dòng 548–592). Dữ liệu được giữ vì ô tick không đặt sẵn.
5. Bản mới cài lại. Bản mới **không** ghi lại `Run\LichAmDuong`. Người dùng phải bật lại tự khởi động.
6. Nếu chọn tùy chọn thứ hai ("không gỡ"), `PageLeaveReinstall` nhảy tới `reinst_done` (`reinstall.nsh` dòng 223, 229). Bộ cài ghi đè trực tiếp, giữ khóa `Run`, không tạo mục trùng.

Ở chế độ `/UPDATE` (ví dụ `/S /UPDATE`), bộ cài bỏ qua gỡ cũ và giữ `Run` (`installer.nsi` dòng 590, 209). Đây là đường đi đúng để tự động hóa.

Ghi chú: Với `/S` (silent) và không có `/UPDATE`, chưa kiểm tra đường đi đầy đủ. Cần kiểm chứng bằng chạy thử trên máy sạch, nhưng ticket không cho phép chạy bộ cài nên chưa kiểm chứng.

## 6. Công cụ đóng gói

| Tiêu chí | Tauri NSIS (đang dùng) | cargo-packager |
|---|---|---|
| Khóa gỡ cài đặt | Có sẵn, đã xác minh qua file sinh ra và registry trên máy | **Chưa xác minh.** Trang `NsisConfig` không ghi khóa gỡ cài đặt. Nguồn: https://docs.rs/cargo-packager/latest/cargo_packager/config/struct.NsisConfig.html |
| Hành vi nâng cấp đè | Có thể làm được, như mục 5 | **Chưa xác minh.** Tài liệu không mô tả. |
| Giữ dữ liệu | Đúng với mặc định; xóa chỉ khi tick hoặc `/DELETEAPPDATA` | Có tùy chọn `appdata_paths` để hiện ô tùy chọn xóa dữ liệu, mặc định tắt. Nguồn: cùng trang trên. |
| Tùy biến | Hook `NSIS_HOOK_*` và `template` | `template` (file `.nsi` tùy chỉnh), `install_mode` |

Kết luận: cargo-packager **không** được chứng minh là tốt hơn. Không có lý do đổi công cụ để giải quyết vấn đề hiện tại. Giải pháp nhỏ hơn là dùng hook `NSIS_HOOK_PREUNINSTALL`/`POSTINSTALL` hoặc một `.nsi` tùy chỉnh qua khóa `template` để ghi lại `Run\LichAmDuong` sau khi cài. Tài liệu Tauri nói về hook gỡ cài đặt: https://v2.tauri.app/distribute/windows-installer/ (mục "Extending the Installer").

## 7. Điều kiện để nâng cấp đè không tạo mục trùng và không mất dữ liệu

Bản mới phải giữ nguyên:
- `productName` = `LichAmDuong` (quyết định tên khóa `Uninstall\LichAmDuong`).
- `identifier` = `vn.lunarwidget.desktop` (quyết định đường dẫn dữ liệu).
- `installMode` = `currentUser` (nếu đổi thành `perMachine` sẽ tạo mục HKLM và thư mục `Program Files` riêng, trùng với bản cũ).
- `MainBinaryName` = `lunar-widget.exe`.
- `publisher` (dùng cho khóa cài đặt công ty).

Cách kiểm chứng trước khi phát hành (chưa làm vì ticket cấm chạy bộ cài): cài 1.3.0, tạo dữ liệu giả, nâng cấp lên bản thử, đếm mục trong `Uninstall`, kiểm tra `Run`, kiểm tra file dữ liệu còn nguyên.

## 8. Rủi ro hàng đầu

1. **Mất tự khởi động sau khi nâng cấp** (cao). Đường mặc định gỡ cũ rồi cài lại, và bản mới không khôi phục khóa `Run`. Cách khắc phục: hook để ghi lại `Run\LichAmDuong` hoặc hướng người dùng chọn "không gỡ" (tùy chọn thứ hai). Hook cần dựa trên trạng thái `StartupApproved`.
2. **Tên khóa `Run` không khớp** (trung bình). Khóa đang là `LichAmDuong` theo quan sát, nhưng nếu đổi `productName` thì tên đổi theo và khóa cũ bị bỏ lại.
3. **Đổi `installMode` hoặc `productName`** (cao nếu xảy ra). Sinh mục trùng trong Add/Remove Programs và thư mục cài thứ hai.
4. **Xóa dữ liệu ngoài ý muốn** (thấp). Chỉ xảy ra khi tick ô hoặc chạy `/DELETEAPPDATA`. Không nên đặt cờ này trong script nâng cấp.
5. **Dữ liệu WebView2 nằm ở `%LOCALAPPDATA%`** (thấp). Không xóa khi nâng cấp. Nếu có thay đổi cấu trúc dữ liệu thì cần migration như `settings.before-1.3.0.json` đã làm.
6. **Mã nguồn bộ cài lộ thông tin cá nhân** (quan sát). `installer.nsi` có đường dẫn cục bộ và tên tác giả. Không đưa vào yêu cầu web.

## Chưa xác minh

- Hành vi `/S` không kèm `/UPDATE` và cách Tauri xử lý khi bản cũ không phải NSIS.
- Tên `productName` → `package_info().name` → tên giá trị `Run` (chỉ quan sát trên registry).
- Mọi hành vi cargo-packager liên quan đến khóa gỡ cài đặt và nâng cấp.
- Hành vi thực tế của bộ cài (chưa chạy, theo ràng buộc của ticket).

## Nguồn

Cục bộ:
- `src-tauri/tauri.conf.json` (toàn bộ file)
- `src-tauri/target/release/nsis/x64/installer.nsi` dòng 14–16, 335–336, 395–444, 512–514, 548–609, 644–646
- `src-tauri/target/release/nsis/x64/pages/reinstall.nsh` dòng 114, 132, 137, 209, 223, 229, 241–246, 274–278
- `src-tauri/target/release/nsis/x64/pages/uninstall-confirm.nsh` dòng 36–38
- `src-tauri/target/release/nsis/x64/shortcuts.nsh` dòng 54–55, 78–79
- `src-tauri/src/lib.rs` dòng 57–60, 63–72
- `src-tauri/Cargo.toml` dòng 2–3, 19–22; `src-tauri/Cargo.lock` (tauri 2.13.0, auto-launch 0.6.1, tauri-plugin-autostart 2.7.0)
- `~/.cargo/registry/.../tauri-2.13.0/src/manager/webview.rs` dòng 580–593
- `~/.cargo/registry/.../tauri-2.13.0/src/path/desktop.rs` dòng 251–269
- `~/.cargo/registry/.../auto-launch-0.6.1/src/windows.rs` dòng 5, 76, 84
- `~/.cargo/registry/.../tauri-plugin-autostart-2.7.0/src/lib.rs` dòng 225–229
- Registry và hệ thống tệp của máy (chỉ đọc): `HKCU\...\Uninstall\LichAmDuong`, `HKCU\...\Run` (giá trị `LichAmDuong`), `HKCU\...\StartupApproved\Run`, `%LOCALAPPDATA%\LichAmDuong`, `%LOCALAPPDATA%\vn.lunarwidget.desktop\EBWebView`, `%APPDATA%\vn.lunarwidget.desktop`

Web (truy cập ngày 11/12/2026):
- https://v2.tauri.app/distribute/windows-installer/ (Install Modes, Extending the Installer)
- https://docs.rs/cargo-packager/latest/cargo_packager/config/struct.NsisConfig.html
- https://github.com/crabnebula-dev/cargo-packager (không có thông tin về khóa gỡ cài đặt hay nâng cấp)
- https://v2.tauri.app/plugin/autostart/ (không có thông tin về khóa registry hay tên ứng dụng)

Không có truy vấn web nào chứa thông tin cá nhân hay tên dự án.
