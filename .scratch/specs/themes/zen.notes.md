# Theme `zen` · Thiền Liên Hoa — chỉ Tờ lịch

**Trạng thái: ĐÃ DUYỆT (12/12/2026)**, gồm cả nhóm `proposed` và màu nhấn mặc định sen hồng. Chưa triển khai mã: chờ người dùng yêu cầu.

Sửa sau duyệt (theo yêu cầu người dùng): trạng thái "đang chọn" đổi sang kiểu chữ và màu chữ, xem cuối `zen.widgets.notes.md`.

## Ý đồ
| Biểu tượng | Dùng ở | 
|---|---|
| Hoa sen | đường chia dưới số ngày, ký hiệu ngày tốt |
| Pháp luân | hình chìm sau số ngày (7%), dấu đầu mỗi mục gấp |
| Sóng nước | dải gáy (thay 8 chấm), ký hiệu ngày xấu |
| Vân mây | đường chia trước câu trích |
| Ánh sáng | quầng radial sau số ngày (8%), tĩnh |

Chuyển động chỉ gợi bằng nhịp đường nét, không animation (brief §1).

## Phông, màu nhấn
- `Palatino Linotype` (số ngày, tiêu đề), `Segoe UI Variable Text` (nội dung); có sẵn trên Windows.
- Nhấn: sen hồng `#9C3D63` (mặc định đề xuất), rêu `#4A5D4E` (gốc của zen), hoàng y `#7A5205`, lam đêm `#2C5A78`.

## Tương phản (WCAG)
| Cặp | Sáng | Tối |
|---|---|---|
| ink/paper · ink/surface | 13.9 · 12.6 | 14.6 · 13.1 |
| muted/paper · muted/surface | 6.5 · 5.9 | 8.7 · 7.8 |
| gold/paper · gold/surface | 6.5 · 5.9 | 9.1 · 8.2 |
| red/paper · red/surface | 6.8 · 6.2 | 8.3 · 7.4 |
| green/paper | 6.4 | 9.0 |
| edge/paper (≥3) | 4.2 | 5.4 |
| paper/band | 7.8 | 1.6 |

`band` Tối chỉ chứa sóng trang trí, không có chữ. Nếu về sau đặt chữ trên đó thì dùng `ink`, không dùng `paper`.

## Cố ý khác chuẩn
- Bo góc 8/12/16 (chuẩn 4/8/12).
- Ngoài hợp đồng §3, gom trong khóa `proposed`: hoa văn gáy, hình chìm, quầng sáng, hai đường chia, dấu mục. Engine hiện chưa nạp được.

## Chưa làm / cần biết khi triển khai
- Chỉ có Tờ lịch; chưa có chế độ Glass.
- Phong thủy, ngày tốt, tuổi xung và câu trích trong preview là **dữ liệu mẫu**.
- Ảnh chụp bằng Chromium, không phải Slint; phông và nét đường có thể lệch nhẹ.
- Màu nhấn được kéo đạt 4.5:1 bằng cách mô phỏng `fitted_accent` trong `theme.rs`.
