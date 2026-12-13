# Theme `zen` · Lịch tổng quan, Nhắc nhở, Đồng hồ

**Trạng thái: ĐÃ DUYỆT (12/12/2026)**, bản phẳng. Chưa triển khai mã. Màu, phông, hình dạng dùng lại `zen.theme.json` đã duyệt cho Tờ lịch (bảng tương phản ở `zen.notes.md`).

Xem: `zen.widgets.preview.html` (thêm `?w=calendar`, `?w=reminder`, `?w=clock`, `&zoom=0.75`).

## Biểu tượng theo widget
| Widget | Dùng ở |
|---|---|
| Lịch tổng quan | pháp luân chìm sau lưới tháng; vòng sen = đang chọn; chuỗi hạt = hôm nay; hoa sen = ngày tốt; gợn sóng = ngày xấu; chuông = nhắc nhở; sen chia trên phần tóm tắt |
| Nhắc nhở | ô tích ensō, nút thêm tròn viền mảnh, pháp luân đầu mục, vân mây chia form và danh sách, hoa sen khi trống |
| Đồng hồ | mặt Pháp luân lấy màu theme, hoa sen trên mặt |

## Màu cấp cho mặt đồng hồ
`dial`=paper · `rim`=gold · `ink`=ink · `muted`=muted · `accent`=accent · `second`=accent · `line`=line · `sealInk`=on-accent

## Đã duyệt kèm bản phẳng
- Ký hiệu "hôm nay" là vành 12 chấm, nét 3px, màu `gold` (thay nụ sen).
- Ô tích ensō: `proposed.done-mark`, ngoài 5 khóa `Marks`.

Cả hai đã ghi vào `zen.theme.json`.

## Lưu ý
- Mặt đồng hồ trong preview chỉ minh họa màu; hình mặt thật do app sinh, theme chỉ cấp màu (brief §1).
- Ngày tốt, ngày xấu, nhắc nhở, quẻ dịch là **dữ liệu mẫu**. Ngày âm và can chi tính thật.
- Chế độ Năm dùng kiểu chung cho mọi theme (`MASTER.md`).
- Chưa thử trên Slint; chưa có chế độ Glass.

## Chỉnh theo phản hồi: trạng thái "đang chọn"
Không tô nền, không viền nhấn. Chỉ đổi kiểu chữ và màu: màu `accent`, đậm, nghiêng, gạch chân 2px; ô ngày tăng 2px. Áp cho tab, nút chu kỳ, mốc báo trước, lựa chọn đồng hồ, ô ngày, hàng tuần, hàng ngày lễ và cả Tờ lịch. Dữ liệu: `proposed.selected-style` trong `zen.theme.json`.

Khi triển khai:
- Vòng sen `marks.selected` vẫn giữ trong file (brief bắt buộc đủ khóa) nhưng không vẽ (`draw-selected-mark: false`). Dòng "vòng sen = đang chọn" ở bảng trên không còn áp dụng.
- Khác quy ước `MASTER.md` (tab và nút chọn tô nền `accent`).
- `TextButton` nằm trong `parts.slint`, Cài đặt cũng dùng. Kiểu mới phải là dữ liệu của theme, mặc định giữ nguyên, để Cài đặt không đổi.
- Viền "hôm nay" (không phải đang chọn) giữ nguyên.

## Chỉnh theo phản hồi: phẳng, bỏ viền (áp cho cả bốn widget)
- Nút, mốc chọn, chip, hàng, ô tháng, bảng thông tin, ngăn đồng hồ: không viền. Danh sách không kẻ dòng.
- Ô nhập: phẳng, nền `surface`, không viền. Focus vẫn có viền 2px `accent` (cần cho bàn phím); lỗi có gạch đáy `red` và dòng chữ.
- Vành mặt đồng hồ đổi từ `gold` sang `line`, mảnh 1px (thay dòng `rim`=gold ở trên).
- Còn giữ: viền ngoài rất mờ của thẻ (tách khỏi hình nền), đường chia có hoa sen và vân mây, các ký hiệu.
- Dữ liệu: `proposed.flat-style` trong `zen.theme.json`.

**Đánh đổi:** ô nhập chỉ phân biệt bằng nền, tương phản với `paper` khoảng 1.1:1. Khác tiêu chí của brief và `MASTER.md` (viền ô nhập, nút ≥ 3:1). Người dùng chọn kiểu phẳng.
