---
title: Thay các plugin Tauri bằng gì
label: wayfinder:research
status: closed
assignee: claude
blocked-by: []
---

## Question

Thay mỗi dịch vụ Tauri đang cung cấp bằng crate hoặc API Windows nào, ở phiên bản hiện hành: khay hệ thống và menu (tính năng `system-tray` của Slint hay crate `tray-icon`), thông báo Windows (gồm yêu cầu AppUserModelID), chỉ chạy một bản, tự khởi động cùng Windows (đọc được mục registry mà `tauri-plugin-autostart` đã ghi), lệnh bất đồng bộ cho `xemngay`?

Kèm điều kiện ghi công của giấy phép Slint Royalty-free 2.0.

## Resolution

Chi tiết: [research/02-thay-plugin.md](../research/02-thay-plugin.md). Đọc nguồn và tài liệu, chưa chạy thử.

- Khay và menu: `SystemTrayIcon` của Slint (tính năng `system-tray`). Menu động chưa thử.
- Thông báo: `tauri-winrt-notification` 0.8.1, AUMID `vn.lunarwidget.desktop`; cần lối tắt Start Menu mang AUMID, chưa kiểm bộ cài hiện tại có đặt không.
- Một bản chạy: mutex có tên, cửa sổ ẩn, `WM_COPYDATA` bằng `windows-sys`.
- Tự khởi động: tự ghi `HKCU\...\Run` giá trị `LichAmDuong` và `StartupApproved\Run`.
- HTTP: `ureq` 3 trên `std::thread`, bỏ `reqwest` và tokio. Chuyển hướng tùy chỉnh và giới hạn kích thước chưa xác minh.
- Giấy phép Slint Royalty-free 2.0: hiện `AboutSlint` ở trang Giới thiệu, hoặc huy hiệu trên trang tải.
- Báo cáo nói máy có giá trị Run lạ `lunar-widget`; kiểm lại `HKCU\...\Run` thì không có.
