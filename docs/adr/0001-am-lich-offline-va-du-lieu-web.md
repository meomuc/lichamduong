# 0001: Tách âm lịch offline khỏi dữ liệu web

Ngày: 10/12/2026. Trạng thái: chấp nhận.

## Bối cảnh
Lưới lịch phải hiện ngày âm ngay; thông tin phong thủy chỉ có trên xemngay.com và trang có thể đổi cấu trúc hoặc mất mạng.

## Quyết định
- Ngày âm, Can Chi, tiết khí, giờ hoàng đạo tính trong Rust (thuật toán Hồ Ngọc Đức, UTC+7), không thêm crate.
- Dữ liệu web cache mỗi ngày một file JSON; không cache kết quả thiếu trường bắt buộc. Không dùng SQLite.

## Hệ quả
Mất mạng hoặc trang đổi HTML chỉ ảnh hưởng phần phong thủy. Parser dựa vào `id` của trang ASP.NET nên cần fixture để phát hiện lỗi.
