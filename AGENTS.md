# Widget Lịch Âm Dương

Tauri v2 (Rust) + React + TypeScript + Tailwind v4. Chỉ nhắm Windows.

## Lệnh

| Việc | Lệnh |
|---|---|
| Chạy dev | `npm run tauri dev` |
| Kiểm tất cả (hook `pre-commit` cũng chạy) | `npm run check`; bật hook ở bản clone mới: `git config core.hooksPath .githooks` |
| Kiểm trên app thật (cần mạng) | `npm run e2e`: dùng bản preview dữ liệu riêng, chạy được khi app đã cài đang mở |
| Kiểm bản native qua UI Automation (dữ liệu riêng) | `npm run e2e:native` |
| Đo bộ nhớ riêng bản native (lỗi nếu quá 30MB) | `npm run measure:native -- --seconds 60` |
| Đo CPU, bộ nhớ lúc rảnh (khoảng 2 phút) | `npm run measure`: bản preview, mặt La Kinh; so trước/sau trên cùng một máy |
| Test với trang thật (cần mạng) | `cargo test --lib -- --ignored` (trong `src-tauri/`) |
| Đóng gói bộ cài | `npm run tauri build` |

## Cấu trúc

Cargo workspace ở gốc repo: `crates/app` (`lunar-native`, giao diện Slint; dữ liệu riêng ở `%APPDATA%\vn.lunarwidget.native` hoặc `LUNAR_NATIVE_DATA`), `crates/core` (`lunar-core`: âm lịch, ngày lễ; không phụ thuộc Tauri, Slint, Win32) và `src-tauri` (app Tauri). `target/` nằm ở gốc. Đang chuyển sang giao diện native: xem `.scratch/specs/native-ui-spec.md`, ticket ở `.scratch/native-ui/issues/`.

## Quy ước

- Chỉ Rust truy cập mạng và file. Frontend gọi qua lệnh IPC trong `src-tauri/src/commands.rs`, `windows.rs`.
- Đầu vào từ webview được kiểm tra ở Rust. HTML cào về chỉ lấy text, không chèn vào DOM.
- Giao diện theo `design-system/MASTER.md`. Thuật ngữ theo `GLOSSARY.md`, quyết định ở `docs/adr/`.
- Cài đặt mới: thêm trường vào `crates/core/src/config.rs` (kèm giới hạn trong `sanitize`) và `src/shared/types.ts`; mọi thay đổi đi qua `behavior::change`.
- Lời gọi `unsafe` Win32 chỉ đặt trong `src-tauri/src/win32.rs`. Không dùng `set_always_on_bottom` (xem ADR 0002).
- Review theo `CODING_STANDARDS.md`.
- `xemngay.com` đổi cấu trúc thì sửa `crates/core/src/xemngay/parser.rs` và cập nhật fixture trong `crates/core/tests/fixtures/`.
