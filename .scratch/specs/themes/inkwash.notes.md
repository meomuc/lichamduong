# Theme 4 `inkwash` · Thủy Mặc & Thư Họa

**Trạng thái: ĐÃ DUYỆT cả bộ (13/12/2026), mặt đồng hồ A "Sơn thủy".** Chưa viết mã, chờ yêu cầu triển khai.

File: `inkwash.preview.html` (mũi tên lật ngày được), `inkwash.theme.json`, `inkwash.preview-1440.png`, `inkwash.preview-375.png`.

## Ý đồ

| Chất liệu | Dùng ở |
|---|---|
| Phông Splash (nét khô, lấm mực) | chữ lớn: số ngày, thứ |
| Phông Playball (nét bút gọn) | tháng, ngày âm, câu trích, tên mục, hạng ngày tốt |
| Nét bút đậm nhạt | mũi tên lật ngày, đường chia |
| Nét mực khô | thay dải gáy dưới thanh tiêu đề |
| Ba lớp núi mực, một thuyền lẻ | hình chìm sau số ngày |
| Ấn son | can chi của ngày (chữ Hán), dấu ba mục gấp |
| Khoảng trắng (lưu bạch) | bỏ khung tờ và nền thanh tiêu đề |

- Bố cục giữ như các theme khác, chỉ đổi vẻ.
- "Đang chọn" chỉ đổi kiểu chữ và màu chữ, không tô nền, không gạch chân.
- Đổi ngày: hiện dần 240ms, một lần, tắt khi người dùng giảm chuyển động.

## Cần quyết khi duyệt

1. **Phông (đã chốt 13/12/2026).** Splash cho số ngày và thứ; Playball cho mọi chữ còn lại, kể cả chữ nhỏ 15px. Cả hai OFL, đóng kèm app. Cỡ chữ nhỏ vượt thang `meta` 11px nên widget cao hơn. Bộ nhớ tăng thêm chưa đo.
2. **Hình chìm đậm hơn quy định.** Quy chuẩn cho tối đa 8%; núi dùng 5–13% và thuyền 38%. Ép về 8% thì gần như không thấy.
3. **Ấn can chi** là thành phần trang trí mới, dùng phông khải đã đóng kèm (đủ 10 can, 12 chi).

## Tương phản (WCAG), paper · surface

| Cặp | Sáng | Tối |
|---|---|---|
| ink | 16.3 · 14.6 | 15.1 · 13.3 |
| muted | 7.0 · 6.2 | 8.6 · 7.6 |
| gold | 6.2 · 5.6 | 9.2 · 8.1 |
| red | 6.7 · 6.0 | 8.2 · 7.2 |
| green | 7.0 · 6.3 | 9.4 · 8.3 |
| edge (≥ 3) | 4.3 · 3.9 | 5.5 · 4.9 |

Màu nhấn mặc định là hoa thanh (chàm) `#2B4C66`, để dòng đang chọn khác hẳn chữ mực; mực đen vẫn là một lựa chọn. Màu nhấn: Sáng đạt từ 6.8 trở lên. Ở chế độ Tối, bốn màu gốc đều dưới 4.5, nên engine tự làm sáng tới khi đạt (bản mẫu làm giống vậy).

## Đã kiểm trên bản xem trước

- Chụp ở 1440px và 375px; phóng 75%, 100%, 150% không tràn khỏi thẻ.
- Ảnh chụp bằng Chromium, không phải Slint. Chưa có chế độ Glass.
- Câu trích, phong thủy, ngày tốt và tuổi xung là dữ liệu mẫu.

## Lịch tổng quan, Nhắc nhở, Đồng hồ (đã duyệt, 13/12/2026)

Xem: `inkwash.widgets.preview.html` (thêm `?w=calendar`, `?w=reminder`, `?w=clock`, `&zoom=0.75`). Ảnh: `inkwash.widgets-1440.png`, `inkwash.widgets-375.png`.

| Widget | Dùng gì |
|---|---|
| Lịch tổng quan | nét mực khô dưới thanh tab; núi mực nhạt sau hai hàng cuối; vòng bút hở = đang chọn; chấm son = hôm nay; hoa mai = ngày tốt; nét mực chéo = ngày xấu; giọt mực = nhắc nhở; ấn can chi cạnh thứ |
| Nhắc nhở | khóm trúc góc trên phải và ở trạng thái trống; ô tích là vòng bút; nút thêm là ấn son; đầu mục là ấn nhỏ |
| Đồng hồ | mặt A "Sơn thủy" (đã chọn): vòng bút, núi ba lớp, trúc, thuyền, mặt trời son. Mặt B "Thư họa": chữ 巳 (giờ hiện tại) viết bút, ấn 時 |

Cần biết:

- Mặt A và B đều là mặt đồng hồ mới, khác mặt "Thủy Mặc" đang có. App dựng mặt bằng SVG nên làm được dải mực đậm nhạt.
- Mặt B không chọn, nên không cần thêm phông chữ Hán.
- Chế độ Năm giữ chữ số Palatino 11px, vì ô ngày quá hẹp cho chữ thư pháp.
- Đã kiểm trên bản xem trước: phóng 75% và 150% không tràn cửa sổ. Chưa thử trên Slint.
- Nhắc nhở, ngày tốt, quẻ dịch là dữ liệu mẫu.

## Icon (sửa sau khi duyệt, ĐÃ DUYỆT 13/12/2026, chưa triển khai)

- Mọi icon của bốn widget đổi sang nét bút, tô đặc, 18px: ghim, ẩn, thêm, xóa, mở/gập, tải lại, cài đặt, lặp theo tháng âm. Bỏ hai ký tự ⟳ và ☾. Đường vẽ ở `proposed.icons` trong `inkwash.theme.json`.
- App đang vẽ icon bằng nét đều (stroke). Khi triển khai, theme cần cấp được bộ icon tô đặc riêng.
- Mặt đồng hồ trong bản mẫu nay có đủ hai nút như app: ẩn (góc trái), cài đặt (góc phải).
- Ngoài phạm vi: cửa sổ Cài đặt, cửa sổ báo, menu chuột phải (không theo theme).


## Hộp thoại nhắc nhở (thêm 13/12/2026, ĐÃ DUYỆT kiểu B)

Trong `inkwash.widgets.preview.html` (`?w=alarm`), ảnh `inkwash.alarm-1440.png`. Vòng mực ôm giờ, trúc góc phải, nút dùng biểu tượng nét bút.

- Theo yêu cầu "không dùng background": A bỏ lớp mờ toàn màn hình, giữ khung thẻ; B bỏ cả khung, chữ có viền giấy. Người dùng chọn B.
- Phần còn lại của theme 4 vẫn ở trạng thái đã duyệt, chưa triển khai.
