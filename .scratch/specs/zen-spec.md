# Đặc tả: theme "Thiền" (bản 1.3.0)

## Mục tiêu
Thêm theme thứ bảy `zen`, lấy cảm hứng Thiền và di sản Phật giáo, chọn được ở Cài đặt, menu chuột phải và khay.
Khác "Mật Tông" (thangka, màu khoáng, dày chi tiết): Thiền là giấy dó, mực than, nét đơn, nhiều khoảng trống.

## Chế độ màu
| Vai | Sáng "Giấy dó" | Tối "Gỗ mun" |
|---|---|---|
| Nền | `#F8F6F0` | `#1C1917` |
| Chữ chính | `#2C2C2A` | `#EFECE6` |
| Chữ phụ | `#6E6D68` | `#9C958B` |
| Màu nhấn mặc định | Xanh rêu `#4A5D4E` | Vàng kim `#D4AF37` |
| Trang trí | Vàng đồng `#C5A059` | Chu sa `#B83B2A` (tiết chế) |

Thêm chế độ "Trong mờ" như các theme có sẵn. Màu nhấn gợi ý: Rêu, Đồng, Chu sa, Mực.

### Điều chỉnh bắt buộc (đo theo WCAG AA)
- `#C5A059` trên nền ngà chỉ đạt 2,27:1: dùng cho nét trang trí. Chữ vàng ở chế độ sáng dùng sắc đồng đậm hơn.
- `#B83B2A` trên nền tối đạt 3,08:1: dùng làm mảng đỏ có chữ trắng (5,68:1) hoặc nét; chữ đỏ dùng sắc sáng hơn.
- Nền trong mờ 0,82/0,85 làm chữ phụ còn 3,15 và 3,73:1: giữ độ đục tối thiểu 0,9 của Theme Engine.

## Kính mờ
CSS `backdrop-filter` không làm mờ được hình nền desktop phía sau cửa sổ trong suốt. Theme dùng nền trong mờ, không blur.

## Chữ
Serif hệ thống (Cambria, Constantia) cho tiêu đề, ngày, trích dẫn; Segoe UI cho giờ, phút. Không thêm font, không tải mạng.

## Thư viện SVG (`src/shared/zen/icons.tsx`)
`DharmaWheel`, `Lotus`, `LotusBud`, `EndlessKnot`, `Enso`, `BodhiLeaf`, `TempleBell`.
Props: `size`, `color` (mặc định `currentColor`), `strokeWidth` (mặc định 1.25). Nét đơn, đầu nét tròn.

## Áp dụng
| Chỗ | Cách dùng |
|---|---|
| Dấu trên lịch, ô tích, nút thêm, dấu mục | búp sen, chuông, ensō, pháp luân |
| Tờ lịch (bố cục `zen`) | nút thắt chia dương/âm; ensō mờ sau câu trích dẫn; lá bồ đề ở tiết khí |
| Hình chìm | hoa sen góc thẻ, opacity 0.06-0.1 |
| Đồng hồ | mặt `dharma`: pháp luân 8 nan làm vành |
| Nút cài đặt nhanh, chuông báo | pháp luân mini, chuông (chỉ ở theme Thiền) |

## Chuyển động
- Pháp luân nhích mỗi giây một nấc nhỏ theo kim giây, không xoay liên tục (ADR 0004: app vẽ bằng CPU).
  Đứng yên khi tắt kim giây, khi đồng hồ ngủ, khi bật giảm chuyển động.
- Nghiệm thu: `npm run measure` với mặt `dharma` tăng không quá 0,5 điểm CPU so với cùng mặt đứng yên.
- Chuyển sắc khi rê, chọn: 300ms ease-out. Không nảy.

## Giới hạn đã biết
- Khoảng trống 40-50% đạt được ở phần đầu tờ lịch và mặt đồng hồ; lưới lịch, danh sách phong thủy giữ mật độ hiện tại.
- Không có "chỉ số tập trung" hay "vòng tiến trình" trong app, nên ensō và pháp luân không gắn vào số liệu mới.

## Tickets
1. **Khai báo theme** — Goal: chọn được "Thiền" ở mọi menu, đủ 3 chế độ. Files: `themes/zen.ts`, `types.ts`, `config.rs`, `menu.rs`, `tray.rs`, `ThemePicker`. Tests: tương phản mọi chế độ, Rust nhận `zen`. Output: AA đạt. Blocks: 2, 3, 4.
2. **Thư viện SVG và dấu lịch** — Goal: lịch và nhắc nhở mang nét Thiền. Files: `shared/zen/icons.tsx`, `marks.tsx`, `styles.css`. Tests: props size/color/strokeWidth. Blocked by 1.
3. **Tờ lịch Thiền** — Goal: bố cục riêng. Files: `tearoff/ZenSheet.tsx`. Tests: e2e 316px, chữ 130%, không cắt chữ. Blocked by 2.
4. **Mặt Pháp luân** — Goal: mặt đồng hồ nhích theo giây. Files: `clock/faces/Dharma.tsx`, `Dial.tsx`, `config.rs`. Tests: góc theo giây, đứng yên khi ngủ; đo CPU. Blocked by 2.
5. **Nghiệm thu và phát hành** — e2e đủ theme, ảnh chụp, review, tài liệu, 1.3.0. Blocked by 3, 4.
