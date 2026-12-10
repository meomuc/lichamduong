# Đặc tả: Hệ thống Đa Theme, Giai đoạn 2

Cấp L. Nối tiếp `themes-spec.md` (Giai đoạn 1), sơ đồ ở `themes-architecture.html`. Người dùng yêu cầu triển khai ngay và dừng sau audit chéo 4 theme. Dùng lại Theme Engine; không đổi kích thước khung, tọa độ widget, dữ liệu nhắc nhở.

## Theme 3: Thủy Mặc (`inkwash`, chỉ chế độ sáng)
- Giấy tuyên `#F4F0E6` có vân sợi; chữ `#1C1C1C`, chữ phụ `#595959`; nhấn duy nhất đỏ chu sa `#B83B2A`.
- Hình chìm núi non, mây khói bằng SVG, gradient mực loãng, 6-8%, neo ở đáy widget.
- Đường chia mục là nét cọ khô.
- Ấn chương vuông đỏ cho ngày Rằm (望), Mùng 1 (朔), ngày bắt đầu Tiết Khí: trên tờ lịch (kèm chữ Việt) và ô lịch tháng.
- Serif thanh cho số ngày và tiêu đề, sans cho thông tin phụ.

## Theme 4: Đạo Giáo (`taoist`, chỉ chế độ tối)
- Nền `#161B22` / `#1D232C`; chữ `#F0E6D2`, chữ phụ `#9BA3AF`; vàng kim `#D4AF37`, ngọc bích `#2E6F65`, đỏ son `#C0392B`.
- `#2E6F65` và `#C0392B` không đạt 4.5:1 khi làm chữ trên nền tối: dùng làm nền ấn, nền ô, viền; chữ xanh/đỏ dùng bản sáng hơn cùng sắc.
- Khung viền kép có hồi văn ở 4 góc; Thái Cực và tường vân nét vàng 7-10% làm nền chìm.
- Tờ lịch trình bày kiểu ấn phẩm cổ: Can Chi ba cột (Năm, Tháng, Ngày), Tiết Khí, Giờ Hoàng Đạo thành bảng 6 giờ.

## Mở rộng khung
- `ThemeDefinition`: thêm vị trí/cỡ hình chìm, màu và ảnh đường chia, khung trang trí, cờ ấn chương, bố cục `taoist`.
- `DayInfo` và `CalendarDay`: thêm cho biết ngày bắt đầu tiết khí.
- Theme không có bảng màu sáng vẫn áp được màu nền riêng của widget.

## Ticket
| # | Mục tiêu | Test cần chứng minh | Nghiệm thu |
|---|---|---|---|
| K1 | Dữ liệu ngày bắt đầu tiết khí | đúng ngày Đông Chí 2026, ngày kế tiếp thì không | tờ lịch và ô lịch nhận được |
| K2 | Theme Thủy Mặc | 4.5:1 mọi nền kể cả hình chìm; loại ấn theo ngày | ba widget đồng bộ |
| K3 | Theme Đạo Giáo | 4.5:1 kể cả khi đặt nền riêng sáng; tách giờ hoàng đạo | ba widget đồng bộ |
| K4 | Mở khóa 4 thẻ và menu | `SKINS` đủ 4, id lạ về Mặc định | chọn được từ hai nơi |
| K5 | Audit Impeccable chéo 4 theme, sửa P0/P1, bộ cài | toàn bộ test, đo trên bản release | báo cáo điểm |
