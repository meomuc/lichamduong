# Theme 2, 3: Đồng hồ, hộp thoại nhắc nhở, thẻ theme trong Cài đặt (bản 2)

**Trạng thái: ĐÃ DUYỆT, chọn đồng hồ B (13/12/2026).** Đã triển khai ngày 13/12/2026. Xem `zen-dinh.v2.preview.html` (`?t=zen|dinh|cards`, `&m=light|dark`).

- Đồng hồ (mặt "Theo theme"): theme 2 dùng B "Ensō Trăng Sen", theme 3 dùng B "Đình Làng" (phương án A không dùng). Thay yêu cầu cũ "theme chỉ cấp màu" của hai bản đã duyệt trước.
- Hộp thoại nhắc nhở: không lớp mờ, không khung, chữ viền giấy, giống cách đã duyệt cho theme 4 và 5.
- Thẻ theme: ảnh đại diện cho cả năm theme, xếp 3 cột ở cửa sổ 640px (hiện là một hàng).
- Triển khai sau khi duyệt: tranh thành SVG mẫu trong `crates/app/assets/themes/`; `resvg` cần nạp thêm Palatino Linotype và Times New Roman cho số trên mặt đồng hồ.
