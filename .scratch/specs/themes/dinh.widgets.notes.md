# Theme `dinh` · Lịch tổng quan, Nhắc nhở, Đồng hồ

**Trạng thái: ĐÃ DUYỆT (12/12/2026).** Đã triển khai ngày 12/12/2026 với id `bloc` (xem `skin_art` và `dinh_colors` trong `theme.rs`). Màu, phông, hình dạng và họa tiết dùng lại `dinh.theme.json` đã duyệt cho Tờ lịch.

Xem: `dinh.widgets.preview.html` (thêm `?w=calendar`, `?w=reminder`, `?w=clock`, `&zoom=0.75`). Ảnh: `dinh.widgets-1440.png`, `dinh.widgets-375.png`.

Bố cục, trạng thái "đang chọn" và kiểu phẳng giữ đúng bản đã duyệt của theme `zen` (`zen.widgets.notes.md`).

## Họa tiết theo widget

| Widget | Dùng ở |
|---|---|
| Lịch tổng quan | dải ngói dưới thanh tab; khung góc mây quanh lưới tháng; mái đình chìm sau lưới; vòng gốm hai nét = hôm nay; hoa sen = ngày tốt; mây giông = ngày xấu; chuông = nhắc nhở; mũi tên mây |
| Nhắc nhở | dải ngói; vân mây chia form và danh sách; dấu đầu mục: chuông (Hôm nay), hoa chanh (Sắp tới), hoa sen (Trống), mái đình (mục khác) |
| Đồng hồ | khung góc mây quanh bảng thông tin; màu theme cấp cho mặt đồng hồ |

## Cần biết

- Mặt đồng hồ trong preview (mười hai con giáp, vành gốm, hoa sen) **chỉ minh họa màu**. Hình mặt thật do app sinh từ các mặt có sẵn; theme chỉ cấp màu. Muốn đúng hình này là một mặt đồng hồ mới, việc riêng.
- Ngày tốt, ngày xấu, nhắc nhở, quẻ dịch là dữ liệu mẫu.
- Ô nhập phẳng, tương phản nền khoảng 1.1:1, như bản `zen` đã chọn.
- Đã kiểm trên bản xem trước: phóng 75% và 150% không tràn cửa sổ.
- Chưa thử trên Slint; chưa có chế độ Glass.
