---
title: Nâng cấp đè lên bản 1.3.0
label: wayfinder:research
status: closed
assignee: claude
blocked-by: []
---

## Question

Bộ cài NSIS của Tauri 1.3.0 cài vào đâu, ghi khóa registry gỡ cài đặt, lối tắt và mục tự khởi động nào, dữ liệu người dùng nằm ở đâu? Công cụ đóng gói nào (cargo-packager, NSIS viết tay, khác) tạo được bộ cài mới nâng cấp đè lên mà không để lại hai mục cài đặt và không mất dữ liệu?

## Resolution

Chi tiết: [research/03-nang-cap.md](../research/03-nang-cap.md). Đọc script và registry, chưa chạy bộ cài.

- Giữ nguyên `productName` `LichAmDuong`, `identifier` `vn.lunarwidget.desktop`, cài theo người dùng, tên file `lunar-widget.exe` thì nâng cấp đè, không sinh mục trùng; dữ liệu ở `%APPDATA%\vn.lunarwidget.desktop` còn nguyên.
- Đường mặc định "gỡ trước khi cài" xóa mục tự khởi động (`HKCU\...\Run`, `LichAmDuong`) và bản mới không ghi lại: bộ cài mới phải xử lý.
- Báo cáo khuyên giữ bộ cài NSIS của Tauri thay vì cargo-packager. Chưa kiểm: bộ đóng gói đó có đóng gói được file chạy không dùng Tauri không; chuyển sang ticket 10.
