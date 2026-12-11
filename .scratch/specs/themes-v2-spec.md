# Đặc tả: chế độ màu, màu nhấn và hai theme mới (1.1.0)

Bản xem trước: `themes-v2-mockup.html` (252 cặp màu đã đạt WCAG). Sơ đồ: `themes-v2-architecture.html`.

## Yêu cầu

1. Mỗi theme có ít nhất 2 chế độ màu và chọn được màu nhấn.
2. Đạo Giáo thêm chế độ màu. Thủy Mặc theo hướng tương phản đen trắng.
3. Thêm theme Mật Tông (Kim Cương Thừa): Thangka, Mandala, màu khoáng, tương phản mạnh.
4. Thêm theme Âm Dương – Bát Quái: đối xứng, Thái Cực, Bát Quái, 12 con giáp, Can Chi làm trung tâm.

## 1. Chế độ màu và màu nhấn

- **Mỗi theme nhớ riêng** chế độ màu và màu nhấn. Đổi theme không kéo theo lựa chọn của theme khác.
- Mỗi theme có 4 màu nhấn soạn sẵn (mỗi màu có sắc cho chế độ sáng và tối), kèm ô nhập mã màu riêng; màu khó đọc tự chỉnh đậm nhạt như hiện nay.
- Nâng cấp không đổi vẻ đang dùng: Đạo Giáo vẫn mở ở chế độ tối, Lịch Bloc và Thủy Mặc ở chế độ sáng; theme Mặc định giữ chế độ và màu đã chọn.
- Chế độ "Trong mờ" vẫn chỉ có ở Mặc định.

| Theme | Sáng | Tối | Màu nhấn (đầu tiên là mặc định) |
|---|---|---|---|
| Mặc định | Sáng | Tối | Chàm và 5 màu soạn sẵn có từ 1.0.0 |
| Lịch Bloc | Giấy ngà | **Giấy đêm** (mới) | Đỏ gạch, Xanh mực, Lục cổ, Nâu đồng |
| Thủy Mặc | **Giấy trắng** (làm lại) | **Mực đêm** (mới) | Mực, Son, Chàm, Trúc |
| Đạo Giáo | **Hoàng chỉ** (mới) | Gỗ mun | Vàng kim, Chu sa, Ngọc bích, Chàm |
| Mật Tông | Vải Thangka | Lưu ly | Hoàng kim, Chu sa, Lưu ly, Lục tùng |
| Âm Dương | Dương | Âm | Hỏa, Mộc, Thủy, Thổ |

**Thủy Mặc đen trắng:** giấy trắng chữ đen (và ngược lại), bỏ ngả vàng của giấy tuyên; núi mực và nét cọ giữ lại, vẽ bằng mực đen hoặc trắng. Đỏ son chỉ còn ở ấn, Chủ Nhật, ngày lễ và ngày xấu.

## 2. Theme Mật Tông

- Màu khoáng: son đỏ nâu, lưu ly (xanh chàm), lục tùng, hoàng kim, ngà. Dải ngũ sắc dưới thanh tiêu đề.
- Tờ lịch: số ngày nằm giữa Mandala (vòng lửa, hoa sen, đàn vuông bốn cổng). Hình chìm Mandala sau các widget, viền gấm kiểu Thangka.
- Bộ ký hiệu: đang chọn là vòng cánh sen, hôm nay là vòng hạt, ngày tốt là bảo châu, dấu mục là chày kim cương.
- Chỉ dùng **hình học và biểu tượng cát tường**. Không vẽ tượng Phật, Bổn tôn, không dùng chữ chân ngôn làm trang trí (tránh đặt hình thiêng sau nút bấm).

## 3. Theme Âm Dương

- Khác Đạo Giáo (gỗ mun, khung hồi văn) và Thủy Mặc (nét cọ): nét hình học, đối xứng hai nửa âm dương.
- Tờ lịch: Thái Cực ở giữa, vòng Bát Quái, vòng 12 con giáp; tô đậm chi của ngày đang xem, đánh dấu chi xung. Bên dưới là trụ Can Chi ngày, tháng, năm.
- 12 con giáp viết bằng **chữ Hán kèm tên** (子 Tý, 丑 Sửu…).
- Bộ ký hiệu: đang chọn là vòng nửa đặc nửa rỗng, ngày tốt là hào dương, dấu mục là Thái Cực nhỏ.

## 4. Đồng hồ

- Mặt "Theo theme" đổi theo cả **chế độ màu và màu nhấn** (hiện màu của vài mặt bị cố định).
- Thêm hai mặt cho theme mới: "Mandala" và "Con giáp" (kim giờ chỉ canh giờ).
- Các mặt chọn đích danh (Thủy Mặc, Ngũ Hành, Bát Quái, La Kinh) giữ màu riêng.

## Nghiệm thu

- Test tự động: mọi tổ hợp theme × chế độ × màu nhấn đạt 4.5:1 cho chữ.
- Bộ ký hiệu của 6 theme khác nhau bằng hình, không chỉ bằng màu.
- e2e: 6 theme × 2 chế độ, chữ 130%, không tràn ngang; ảnh chụp từng widget.
- Cài đặt cũ nâng lên giữ nguyên theme, chế độ, màu nhấn đang thấy.

## Rủi ro

- Mandala và vòng 12 con giáp nhiều nét: ở widget nhỏ phải lược bớt, cần kiểm bằng ảnh ở tỷ lệ 75%.
- Âm Dương dễ giống Đạo Giáo hoặc Thủy Mặc đen trắng; nếu bản chạy thật chưa đủ khác thì chỉnh bố cục.
- Bản cũ đọc file cài đặt mới sẽ bỏ qua lựa chọn riêng theo theme.

## Ngoài phạm vi

Đổi chế độ màu từ menu khay; theme tự đổi sáng tối theo Windows; hình vẽ 12 con vật.

## Tickets

| # | Goal | Files changed (dự kiến) | Required tests | Expected output | Blocked by |
|---|---|---|---|---|---|
| 1 | Mỗi theme nhớ chế độ và màu nhấn riêng, chọn được trong Cài đặt | `config.rs`, `types.ts`, `theme.ts`, `themes/*`, `settings/panels.tsx` | Nâng cấp cài đặt cũ; lọc giá trị lạ | Chọn được ở mọi theme, vẻ cũ giữ nguyên | — |
| 2 | Lịch Bloc tối, Đạo Giáo sáng | `themes/{bloc,taoist}.ts`, `themes/art` | Tương phản mọi tổ hợp | Ảnh 2 theme × 2 chế độ | 1 |
| 3 | Thủy Mặc đen trắng, sáng và tối | `themes/inkwash.ts`, `themes/art`, `styles.css` | Tương phản mọi tổ hợp | Ảnh 2 chế độ | 1 |
| 4 | Đồng hồ "Theo theme" theo chế độ và màu nhấn | `clock/tokens.ts`, `clock/faces` | Màu mặt lấy từ theme | Ảnh 4 theme × 2 chế độ | 1 |
| 5 | Theme Mật Tông | `themes/vajrayana.ts`, `art`, `marks.tsx`, `tearoff`, `clock/faces`, `config.rs`, `menu.rs` | Ký hiệu khác nhau; id hợp lệ | Chọn được ở Cài đặt, khay, chuột phải | 4 |
| 6 | Theme Âm Dương | như trên với `yinyang` | Chi của ngày và chi xung đúng | Tờ lịch và đồng hồ con giáp đúng ngày | 4 |
| 7 | Rà soát đồng bộ, tài liệu, bộ cài 1.1.0 | `tests/e2e`, `design-system`, `CHANGELOG.md`, `GLOSSARY.md` | e2e đầy đủ | Bộ cài 1.1.0 | 2, 3, 5, 6 |
