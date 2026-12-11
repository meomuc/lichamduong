---
title: Cửa sổ Slint trên Windows làm được những gì app đang cần
label: wayfinder:research
status: closed
assignee: claude
blocked-by: []
---

## Question

Với Slint 1.19.1 (backend winit, vẽ phần mềm) trên Windows, từng hành vi cửa sổ dưới đây làm bằng API của Slint, bằng winit, bằng Win32 qua HWND, hay không làm được?

Không hiện trên thanh tác vụ; Lớp hiển thị (gắn desktop theo ADR 0002, bình thường, trên cùng); Bấm xuyên; Độ đậm; kéo di chuyển và đổi kích thước cửa sổ không viền; Hít mép; đa màn hình và DPI riêng; tạo và hủy cửa sổ theo lúc bật tắt Widget; chặn đóng Cửa sổ báo; Cửa sổ báo phủ màn hình; nhận biết bị che.

## Resolution

Chi tiết: [research/01-cua-so.md](../research/01-cua-so.md).

- Slint: trên cùng, kéo và đổi kích thước cửa sổ không viền, chặn đóng, vị trí và DPI, tạo và hủy cửa sổ.
- winit qua accessor: ẩn khỏi thanh tác vụ, bấm xuyên, liệt kê màn hình.
- Win32 trên HWND: gắn desktop, chặn menu Alt, nhận biết bị che (phải kiểm định kỳ).
- Tự viết: hít mép; đặt lại vị trí khi đổi DPI giữa hai màn hình.
- Báo cáo ngờ bộ vẽ phần mềm bỏ alpha. Đo thử trên máy (Windows 11): trong suốt hoàn toàn và bán trong suốt 50% đều đúng (`#ff80ff` trên nền magenta). Chưa thử: vẽ lại nhiều lần trên vùng bán trong suốt có dồn độ đục không; cách làm Độ đậm cho cả Widget (chuyển sang ticket 07).
