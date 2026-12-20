# Theme 5 `qinglu` · Công Bút & Thanh Lục (cả bộ widget và hộp thoại)

**Trạng thái (13/12/2026):** cả bộ ĐÃ DUYỆT (Tờ lịch, Lịch tổng quan, Nhắc nhở, Đồng hồ, Hộp thoại kiểu B). Chưa viết mã, chờ yêu cầu triển khai.

File: `qinglu.preview.html` (mũi tên lật ngày được, có nút so hai bộ phông), `qinglu.theme.json`, `qinglu.preview-1440.png`, `qinglu.preview-375.png`.

## Ý đồ

| Chất liệu | Dùng ở |
|---|---|
| Lam, lục khoáng tô lớp, sống núi viền vàng | tranh sơn thủy quanh số ngày |
| Nét công bút mảnh | lá kim tùng, mây như ý, sóng nước, hạc |
| Son và hồi văn vàng | dải gáy, mặt trời, ấn can chi |
| Khung gấm hai đường vàng | viền thẻ |
| Đĩa khoáng viền vàng | dấu ba mục gấp |

- Bố cục giữ như các theme khác, chỉ đổi vẻ.
- Sáng là lụa vàng; tối là giấy chàm chữ vàng.

## Cần quyết khi duyệt

1. **Phông.** Charmonman Bold cho tiêu đề, thứ, số ngày; chữ nhỏ (≤ 17px) dùng Cormorant Upright SemiBold (13/12/2026, sau Charm; trang xem trước còn nút Srisakdi, Charm và các phông đã thử). Cả hai OFL, phải đóng kèm app.

**Icon nút (vẽ lại 13/12/2026):** nét mực 1,6, lớp màu khoáng 28%, điểm vàng viền; ghim là nút ngọc, thu gọn là trục cuốn, làm mới là vòng mây, mũi tên là nét mác đặc hai đầu cuốn mây; nút lật ngày có vành vàng đôi. Engine cần vẽ được icon nhiều lớp.
2. **Màu nhấn chế độ Tối** đặt riêng `#8CCBFF`, vì engine kéo thạch thanh về trắng thì bạc màu.
3. **Tranh dùng gradient và nhiều đường mảnh.** Slint vẽ được, nhưng cần đo bộ nhớ và xem nét 0,7px ở mức phóng 75%.

## Tương phản (WCAG), paper · surface

| Cặp | Sáng | Tối |
|---|---|---|
| ink | 12.6 · 11.0 | 14.0 · 11.8 |
| muted | 6.4 · 5.6 | 8.4 · 7.1 |
| gold | 6.6 · 5.8 | 9.9 · 8.3 |
| red | 6.3 · 5.5 | 7.7 · 6.4 |
| green | 6.8 · 5.9 | 9.6 · 8.1 |
| edge (≥ 3) | 4.5 · 3.9 | 4.8 · 4.0 |
| màu nhấn | 7.0 · 6.1 | 9.8 · 8.2 |

Chữ trên thanh tiêu đề: sáng 5.5, tối 8.4.

## Đã kiểm trên bản xem trước

- Chụp ở 1440px và 375px; phóng 75%, 100%, 150% không tràn khỏi thẻ.
- Ảnh chụp bằng Chromium, không phải Slint. Chưa có chế độ Glass.
- Câu trích, phong thủy, ngày tốt và tuổi xung là dữ liệu mẫu.

## Ba widget và hộp thoại (`qinglu.widgets.preview.html`)

Ảnh: `qinglu.widgets-1440.png`, `qinglu.widgets-375.png`. Lọc từng nhóm bằng `?w=alarm|clock|calendar|reminder`.

- **Đồng hồ:** A "Sơn thủy" (đề xuất): cả lòng mặt là tranh thanh lục, vành men lam hồi văn. B "Địa chi": vành 12 chi, giữa là hạc và mẫu đơn.
- **Hộp thoại nhắc nhở**, theo yêu cầu "không dùng background": A bỏ lớp mờ toàn màn hình, giữ khung thẻ; B bỏ cả khung, chữ có viền giấy. Người dùng chọn B.
- Khi triển khai: bỏ lớp mờ thì cửa sổ báo ở màn hình phụ không còn gì để hiện, cần quyết định lại. Bản B cần viền chữ (`stroke` của Text trong Slint), chưa kiểm bộ vẽ phần mềm có hỗ trợ không.
