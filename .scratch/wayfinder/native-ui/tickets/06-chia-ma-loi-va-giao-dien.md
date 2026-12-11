---
title: Chia mã giữa lõi và giao diện
label: wayfinder:grilling
status: closed
assignee: claude
blocked-by: []
---

## Question

Tách crate ra sao (lõi không phụ thuộc giao diện, vỏ Slint), lõi nhận những logic nào đang ở TypeScript (chữ Hán can chi, lưới lịch, quy tắc lặp và báo trước...), và trạng thái dùng chung giữa các Widget đi qua đâu thay cho lệnh IPC?

## Resolution

Chốt với người dùng ngày 11/12/2026.

**Crate và thư mục**
- Cargo workspace ở gốc repo: `crates/core` (`lunar-core`), `crates/app` (Slint và Win32), `src-tauri`. Chưa tách crate nền tảng; `unsafe` Win32 vẫn gom trong `win32.rs`.
- Crate Slint tạm tên `lunar-native` để hai file chạy không đè nhau trong `target/`; gỡ Tauri xong mới đổi về `lunar-widget` (điều kiện nâng cấp đè của ticket 03).
- `target/` ra gốc repo: phải sửa `.gitignore`, chuyển `[profile.release]` lên `Cargo.toml` gốc.

**Ranh giới**
- Lõi nhận mọi thứ không vẽ và không gọi Windows, gồm đọc/ghi file, tải xemngay.com, và các hàm quyết định đang nằm trong vỏ Tauri (đến giờ nhắc, hàng đợi Cửa sổ báo, tóm tắt khay, trạng thái chuột và ngủ, hít mép...). Lõi không phụ thuộc Slint, Tauri, Win32.
- App chỉ còn cửa sổ, khay, toast, chuột, tự khởi động và đổ dữ liệu lên giao diện.
- Mọi quy tắc nghiệp vụ đang ở TypeScript sang lõi; màu, kiểu, hình học mặt đồng hồ ở app. Chỉ chuyển phần bản đầu dùng; chữ riêng của tờ lịch bloc, Đạo Giáo, Âm Dương chuyển khi làm theme đó.

**Trạng thái thay IPC**
- Một đối tượng trạng thái (kiểu của lõi) do app giữ trên luồng giao diện. Luồng nền chỉ tải mạng và đếm giờ, gửi kết quả về bằng `slint::invoke_from_event_loop`. Không runtime async, không bus sự kiện; giữ `revision` để bỏ kết quả đến muộn.
- Lõi trả dữ liệu sẵn để hiện cho từng Widget (cờ và chuỗi tiếng Việt); app chỉ chép sang kiểu Slint.
- Mỗi thao tác trả về "đã đổi gì"; app có một hàm duy nhất đổ lại vào các Widget bị ảnh hưởng.
- Đổi cài đặt giữ đường bản vá JSON hiện có (đọc lại file, trộn, `sanitize`, ghi).
- Trạng thái gập/mở và tab ghi vào `ui-state.json`, không vào `settings.json`. Giá trị cũ trong `localStorage` không chuyển.

**Thứ tự**
- Rút `lunar-core` trước, app Tauri dùng ngay, rồi mới viết vỏ Slint. Logic chuyển từ TypeScript chỉ vỏ Slint dùng; React giữ nguyên.

**Hệ quả cần ghi vào đặc tả**
- Lõi dùng `ureq` (ticket 02) nên hàm tải là đồng bộ; app Tauri gọi qua `spawn_blocking`.
- Chính sách chỉ chuyển hướng trong cùng trang của `reqwest` phải làm lại bằng `ureq`.
- Test xemngay đang dùng `tauri::async_runtime::block_on` thành test đồng bộ.
- `npm run check` và `scripts/third-party-notices.mjs` đang trỏ `src-tauri/Cargo.toml`.
