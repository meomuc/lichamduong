# 0002: Một file cấu hình, và cách gắn widget vào desktop

Ngày: 10/12/2026. Trạng thái: chấp nhận.

## Bối cảnh
Người dùng cần chỉnh hành vi và giao diện từng widget, sửa được bằng tay như Rainmeter, và có chế độ "gắn desktop" không bị Win+D che.

## Quyết định
- `%APPDATA%\vn.lunarwidget.desktop\settings.json` là nguồn duy nhất, thay plugin `window-state` và `pinned.json` (chuyển đổi một lần ở lần chạy đầu). Mỗi thay đổi vá lên nội dung đang có trên đĩa; file hỏng thì báo lỗi và không ghi đè.
- Khởi động cùng Windows không lưu trong file mà đọc thẳng từ registry.
- Gắn desktop: đặt cửa sổ desktop (`Progman`) làm chủ sở hữu, rồi đẩy xuống đáy một lần khi áp lớp và khi mất focus.
- Không dùng `set_always_on_bottom` của Tauri: nó ép xuống đáy liên tục, làm Win+D không che được **bất kỳ** cửa sổ nào của app (đo trên Windows 11 build 26200).
- Chặn `SC_KEYMENU` trên cửa sổ của app: gõ Alt khi widget có focus làm app đứng trong vòng lặp menu vô hình.

## Hệ quả
Gắn desktop dựa vào hành vi không được tài liệu hóa của Windows, cần kiểm lại sau các bản cập nhật lớn. `unsafe` Win32 gom trong `src-tauri/src/win32.rs`.
