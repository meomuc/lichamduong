# Widget Lịch Âm Dương

Rust thuần, giao diện Slint (bộ vẽ phần mềm), không WebView. Chỉ nhắm Windows. Bộ nhớ riêng phải dưới 30MB khi bật bốn Widget và rảnh một phút.

## Lệnh

| Việc | Lệnh |
|---|---|
| Chạy dev (dữ liệu riêng) | `$env:LUNAR_NATIVE_DATA="<thư mục>"; cargo run -p lunar-native` |
| Kiểm tất cả (hook `pre-commit` cũng chạy) | `npm run check`; bật hook ở bản clone mới: `git config core.hooksPath .githooks` |
| Kiểm trên app thật qua UI Automation (dữ liệu riêng, chạy được khi app đã cài đang mở) | `npm run e2e` (thêm `-- --no-build`, `-- --only=<chuỗi>`) |
| Đo bộ nhớ riêng và CPU lúc rảnh (lỗi nếu quá 30MB) | `npm run measure -- --seconds 60` |
| Test với trang thật (cần mạng) | `cargo test -p lunar-core --lib -- --ignored` |
| Gom thông báo bản quyền | `npm run notices` |
| Dựng bộ cài NSIS (chỉ khi được yêu cầu) | `npm run installer` |

## Cấu trúc

Cargo workspace ở gốc repo: `crates/app` (package `lunar-native`, file chạy `lunar-widget.exe`, giao diện Slint; dữ liệu ở `%APPDATA%\vn.lunarwidget.desktop`, đổi bằng `LUNAR_NATIVE_DATA`) và `crates/core` (`lunar-core`: âm lịch, ngày lễ, cấu hình, phiên làm việc; không phụ thuộc Slint hay Win32). `target/` nằm ở gốc. Bộ cài NSIS ở `scripts/installer/`. Đặc tả và ticket của đợt chuyển sang native: `.scratch/specs/native-ui-spec.md`, `.scratch/native-ui/issues/`.

## Quy ước

- Chỉ Rust truy cập mạng và file. Lõi (`Session`) trả `Changes`, `App::apply` là chỗ duy nhất đổ lại giao diện.
- HTML cào về chỉ lấy text.
- Giao diện theo `design-system/MASTER.md`. Thuật ngữ theo `GLOSSARY.md`, quyết định ở `docs/adr/`.
- Cài đặt mới: thêm trường vào `crates/core/src/config.rs` (kèm giới hạn trong `sanitize`), hàng điều khiển ở `crates/core/src/settings_view.rs`; mọi thay đổi đi qua `Session::settings_change`.
- Lời gọi `unsafe` Win32 chỉ đặt trong `crates/app/src/win.rs`. Không dùng `set_always_on_bottom` (xem ADR 0002).
- Review theo `CODING_STANDARDS.md`.
- `xemngay.com` đổi cấu trúc thì sửa `crates/core/src/xemngay/parser.rs` và cập nhật fixture trong `crates/core/tests/fixtures/`.
- Không tự build bộ cài, tăng phiên bản hay push khi chưa được yêu cầu.
