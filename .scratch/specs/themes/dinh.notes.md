# Theme `dinh` · Đình Làng · Sen Gốm (chỉ Tờ lịch)

**Trạng thái: ĐÃ DUYỆT (12/12/2026)**, gồm cả nhóm `proposed` và màu nhấn mặc định men lam. Đã triển khai ngày 12/12/2026 với id `bloc` (xem `skin_art` và `dinh_colors` trong `theme.rs`).

File: `dinh.preview.html` (mở trong trình duyệt, mũi tên lật ngày được), `dinh.theme.json`, `dinh.preview-1440.png`, `dinh.preview-375.png`.

## Ý đồ

| Họa tiết | Dùng ở |
|---|---|
| Ngói mũi hài | dải gáy dưới thanh tiêu đề |
| Mây cổ | bốn góc khung tờ, đường chia trước câu trích, mũi tên lật ngày |
| Hoa sen | đường chia dưới số ngày, ký hiệu ngày tốt, mục "Ngày tốt nhất" |
| Mái đình đầu đao, mặt nguyệt | hình chìm sau số ngày, mục "Phong thủy" |
| Hoa chanh (gốm) | mục "Xem ngày theo tuổi" |
| Chuông đình | nhắc nhở |

- Chạm khắc gỗ được tinh giản thành nét mảnh ở góc khung.
- Khung chỉ bao phần "tờ" (thứ, ngày, âm lịch, câu trích). Các mục gấp bên dưới để phẳng.
- Giữ quy tắc đã duyệt ở theme `zen`: không viền khối, "đang chọn" chỉ đổi kiểu chữ và màu chữ.
- Chuyển ngày: trượt 12px và hiện dần trong 240ms, một lần, tắt khi người dùng giảm chuyển động.

## Màu

- Nền giấy dó (sáng), sơn mài (tối). Son đỏ dành cho dải ngói và ngày lễ.
- Màu nhấn mặc định là **men lam** `#1F4E79`, để ngày thường không lẫn với ngày lễ màu son. Ba màu còn lại: gỗ lim `#6B3E1F`, men ngọc `#2D6355`, mực nho `#45382C`.

## Tương phản (WCAG)

| Cặp (paper · surface) | Sáng | Tối |
|---|---|---|
| ink | 14.5 · 12.8 | 15.1 · 13.7 |
| muted | 7.3 · 6.5 | 8.6 · 7.8 |
| gold | 6.2 · 5.5 | 9.3 · 8.4 |
| red | 6.7 · 5.9 | 8.6 · 7.8 |
| green | 6.2 · 5.5 | 9.5 · 8.6 |
| edge (≥ 3) | 4.2 · 3.7 | 5.0 · 4.5 |
| màu nhấn, thấp nhất | 6.2 · 5.5 | 5.2 · 4.7 |

Hình chìm, cạnh khung và đường chia là trang trí, không mang thông tin.

## Đã kiểm trên bản xem trước

- Lật ngày tới và lui, dừng đúng ở đầu mút dữ liệu mẫu.
- Phóng 75% và 150%: không phần tử nào tràn khỏi thẻ.

## Cần biết khi triển khai

- Ngoài hợp đồng §3 của brief, gom trong khóa `proposed`: hoa văn gáy (màu nét khác nhau giữa Sáng và Tối), góc khung, mũi tên riêng, ba dấu mục, chuyển ngày.
- Id `bloc` (Lịch Bloc, truyền thống Việt) đã đăng ký mà chưa dựng; theme này có thể chiếm chỗ đó thay vì thêm id `dinh`.
- Câu trích, phong thủy, ngày tốt và tuổi xung là dữ liệu mẫu.
- Ảnh chụp bằng Chromium, không phải Slint. Chưa có chế độ Glass.
