# Đặc tả: Hệ thống Đa Theme, Giai đoạn 1

Cấp L. Người dùng yêu cầu triển khai ngay và dừng sau audit. Ảnh mẫu được nhắc tới nhưng không kèm theo tin nhắn: Theme 2 dựng theo mô tả chữ.

## Khái niệm
- **Theme** (`appearance.skin`): `modern` (Mặc định), `bloc` (Lịch Bloc Hoài Niệm); chừa sẵn `inkwash` (Thủy Mặc), `taoist` (Đạo Giáo) cho Giai đoạn 2.
- **Chế độ màu** (`appearance.theme`, đã có): sáng, tối, trong mờ. Mỗi theme khai báo chế độ nó hỗ trợ; Bloc chỉ có sáng.

## Cấu trúc
`src/shared/themes/`: mỗi theme một file thỏa interface `ThemeDefinition`:
- bảng màu theo chế độ, màu nhấn (cố định hoặc theo người dùng);
- phông: thân, tiêu đề, số ngày; chỗ cắm phông riêng (`fontFaces`);
- bo góc, đổ bóng, kiểu viền, dải tiêu đề;
- lớp nền: vân giấy và hình chìm SVG kèm độ đậm;
- bố cục tờ lịch (`classic` hoặc `bloc`).
Theme Engine biến định nghĩa thành biến CSS và thuộc tính `data-skin`. Giai đoạn 2 chỉ thêm file định nghĩa và tranh SVG.

## Yêu cầu
- Đổi theme thấy ngay ở mọi cửa sổ, lưu trong `settings.json`, không đổi vị trí widget.
- Cài đặt → Giao diện: thẻ xem trước cho từng theme; theme chưa làm hiện "Giai đoạn 2" và không bấm được.
- Menu chuột phải widget: mục con "Theme" (menu Windows không hiển thị được thẻ ảnh).
- Màu nền, màu chữ, cỡ chữ riêng từng widget vẫn áp lên trên theme.
- Mọi chữ đạt 4.5:1 ở mọi theme và chế độ.

## Theme 2
- Giấy ngà `#EAE0C8` → `#DFD3B6` có vân, tranh dân gian chìm 6-8%.
- Dải tiêu đề và đường kẻ đỏ gạch `#B54434`, chữ trên dải `#F7F0DF`.
- Số ngày lớn đỏ son `#A62C21` (Chủ Nhật, ngày lễ) hoặc xanh mực `#2A4B6C`; chữ phụ nâu mực `#4A3525`.
- Tờ lịch: gáy có bóng, dải Tháng · hình thoi chứa năm, số ngày lớn, câu danh ngôn, đáy ba cột Âm lịch / Can Chi / Con giáp của ngày.

## Ticket
| # | Mục tiêu | Test cần chứng minh | Nghiệm thu |
|---|---|---|---|
| H1 | Theme tokens, engine, cấu hình `skin` | mọi theme × chế độ đạt 4.5:1; id lạ về `modern` | đổi theme tức thì, vị trí giữ nguyên |
| H2 | Cài đặt: thẻ xem trước; menu chuột phải | mã menu đúng | chọn được từ hai nơi, không tràn chữ |
| H3 | Theme 2: chất liệu và tờ lịch bloc | con giáp theo Chi của ngày | ba widget đồng bộ |
| H4 | Audit Impeccable Theme 1 và 2, sửa lỗi P0/P1, bộ cài | toàn bộ test | báo cáo điểm audit |
