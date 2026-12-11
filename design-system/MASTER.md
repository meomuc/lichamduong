# LunarWidget - Design System

Widget nhỏ đặt trên desktop, người dùng liếc nhanh: súc tích, yên tĩnh, đọc được trên mọi hình nền. Ba chế độ: Sáng (mô phỏng giấy lịch, mặc định), Tối, Trong mờ; màu nhấn do người dùng chọn. Token khai báo tại `src/shared/styles.css`, giá trị theo theme tại `src/shared/theme.ts`; không dùng giá trị ngoài danh sách.

## Màu

| Token | Sáng | Tối | Dùng cho |
|---|---|---|---|
| `paper` | `#FFFDF8` | `#16181D` | nền widget |
| `surface` | `#F5F1E8` | `#1F232B` | thanh tiêu đề, vùng phụ, nhóm cài đặt |
| `line` | `#E5DFD2` | `#333945` | đường chia trang trí |
| `edge` | `#857D6D` | `#8B93A3` | viền ô nhập, nút (≥ 3:1), thanh cuộn |
| `field` | `#FFFFFF` | `#101216` | nền ô nhập |
| `ink` | `#0F172A` | `#EEF1F6` | chữ chính |
| `muted` | `#475569` | `#B4BCCB` | chữ phụ |
| `accent` | `#1E3A8A` | tự tính | ngày đang chọn, nút chính, focus, công tắc bật |
| `on-accent` | `#FFFFFF` | `#16181D` | chữ trên `accent` |
| `gold` | `#8A5406` | `#E0A94A` | Hoàng Đạo, giờ tốt, nhắc nhở |
| `red` | `#B91C1C` | `#FF8A80` | Chủ Nhật, ngày lễ, mùng 1, rằm, lỗi |
| `green` | `#166534` | `#6FD08C` | việc nên làm |
| `band` | `#B91C1C` | `#8F2D2D` | dải gáy tờ lịch |

- Trong mờ: bảng màu Sáng với `paper` đục 90%, `surface` và `field` 94%; không làm nhòe nền.
- Màu nhấn người dùng nhập được kéo đậm/nhạt tới khi đạt 4.5:1 trên `paper` và `surface`.
- Mọi màu chữ đạt 4.5:1 ở cả ba chế độ (kiểm bằng `src/shared/theme.test.ts`).

## Màu riêng của widget

- Người dùng chọn màu nền: cả bảng màu suy ra từ nền (sáng hay tối theo màu chữ nổi hơn); mọi màu chữ vẫn đạt 4.5:1, viền ô ≥ 3:1.
- Màu chữ riêng thay `ink`, chữ phụ là bản nhạt của nó; không đủ tương phản thì tự chỉnh và Cài đặt báo rõ.
- Trong mờ giữ nền đục 90% nếu vẫn đọc được trên mọi hình nền, ngược lại để đục.

## Ngày tốt

- Dấu ngày tốt màu `gold` ở góc trên phải: đặc là ngày rất đẹp, rỗng là ngày tốt; luôn kèm chú giải một dòng và tên hạng trong nhãn.
- Ngày xấu: dấu màu `red` ở góc trên trái, chỉ cho ngày trong tháng đang xem; kèm chú giải và tên trong nhãn.
- Có nhắc nhở: dấu ở góc dưới phải ô ngày (giữa đáy ô dành cho dấu hôm nay).

## Ngày lễ và ngày kỷ niệm

- Tờ lịch: tối đa hai dòng tên ngắn dưới số ngày; ngày nghỉ đỏ đậm kèm chữ "Nghỉ lễ" (không chỉ dựa vào màu); bấm để mở tên đầy đủ.
- Nhắc nhở: thanh tab Cá nhân / Truyền thống / Kỷ niệm dính đầu vùng cuộn; danh sách chỉ đọc, hiện sẵn 6 ngày; dòng đầu là tên, dòng phụ là thứ, ngày âm và số ngày còn lại.

## Bộ ký hiệu theo theme

Theme khai tên hình trong `ThemeDefinition.marks`; hình vẽ ở `src/shared/marks.tsx`. Thành phần không rẽ nhánh theo tên theme. Các theme khác nhau bằng hình, không chỉ bằng màu (`marks.test.ts`).

| Ký hiệu | Đơn giản | Lịch Bloc | Thủy Mặc | Đạo Giáo | Mật Tông | Âm Dương | Thiền |
|---|---|---|---|---|---|---|---|
| Đang chọn | vòng tròn `accent` | bút chì đỏ lệch tay | vòng mực hở | bát giác `gold` | vòng sen | vòng nửa đậm nửa mảnh | vòng ensō |
| Hôm nay | vòng đứt | gạch chân đỏ đôi | chấm son | bát giác đứt | chuỗi hạt | bốn góc vuông | nụ sen |
| Ngày tốt | sao | hoa 4 cánh | hoa mai 5 cánh | hình thoi | bảo châu | hào dương | hoa sen |
| Ngày xấu | ✕ | gạch chéo bút | nét mực | hào âm | chùy phurba | hai tam giác đối đỉnh | hai gợn sóng |
| Nhắc nhở | chấm | cờ | giọt mực | hạt vàng | Tam Bảo (ba chấm) | Thái Cực nhỏ | chuông chùa |
| Ô tích | vuông bo | ô in, tích bút đỏ | khoanh mực hở | hình thoi vàng | vòng kép vàng | tròn nửa đen nửa trắng | vòng ensō |
| Nút thêm | viền `accent` | con dấu đỏ đặc | ấn son viền trong | viền đôi vàng | tròn boóc đô viền vàng | tròn viền trong | tròn viền mảnh |
| Dấu mục / thu gọn | mũi tên | thẻ đánh dấu đỏ | ấn son nhỏ | quẻ ba hào | chày kim cương | Thái Cực nhỏ | pháp luân |

Ngoại lệ: chế độ Năm dùng chung một kiểu (vòng tròn hôm nay, gạch chân ngày có nhắc nhở) cho mọi theme, vì ô ngày rộng khoảng 14px không đủ chỗ cho nét riêng.

- "Nên làm / Nên tránh" dùng dấu ngày tốt và ngày xấu của theme.
- Tiêu đề đầu widget, tab chế độ xem và tiêu đề mục: phông serif của theme, đậm.
- Tên widget thống nhất: "Lịch tổng quan", "Tờ lịch", "Nhắc nhở", "Đồng hồ".

## Xem ngày theo tuổi

- Nằm dưới Phong thủy, thu gọn được. Ngày xung là chip viền `red` kèm dấu ngày xấu của theme; đang chọn thêm vòng `accent` 2px.
- Ngày tháng người dùng nhập luôn theo thứ tự ngày/tháng/năm.

## Đánh dấu đang chọn

- Không tô nền cho ngày, dòng hay nút phụ đang chọn; dùng viền.
- Ô ngày: vòng và dấu hôm nay theo bộ ký hiệu của theme. Dòng danh sách và tuần: viền `accent`.

## Cửa sổ Cài đặt

- Cửa sổ có thanh tiêu đề hệ thống, tối thiểu 640×440; không đặt nút cài đặt trên mặt widget.
- Cột điều hướng trái 176px (Chung, Từng widget, Giao diện); nội dung cuộn dọc.
- Mỗi nhóm là một khung `surface` viền `line`, các dòng ngăn bằng đường kẻ: nhãn và chú thích bên trái, điều khiển bên phải; hết chỗ thì xuống dòng.
- Bật/tắt dùng công tắc kèm chữ "Bật"/"Tắt"; slider luôn kèm giá trị và đơn vị; chọn 1 trong vài mục dùng nhóm nút liền.
- Thay đổi áp ngay, không có nút Lưu.

## Chữ

- Heading, số ngày: `Cambria, "Times New Roman", serif`.
- Body: `"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif`.
- Thang: `meta` 11, `body` 13, `title` 15, `day` 17, `display` 96. Không dùng chữ dưới 11px ở 100%. Cỡ chữ riêng của widget nhân cả thang qua `--font-scale`.

## Bố cục

- Chiều cao theo nội dung: thân widget giữ cỡ tự nhiên (biến thể `auto-height:` cho lưới và khung chờ), chạm đáy màn hình thì cuộn.
- Spacing bội số 4px.
- Bo góc: widget `lg` 12px, nút và ô `md` 8px, dấu nhỏ `sm` 4px.
- Cửa sổ chừa lề trong suốt 8px; thẻ widget dùng `shadow-widget` (viền tối 1px + bóng) để tách khỏi hình nền.
- Thanh tiêu đề 40px, là vùng kéo, mang nội dung thật (tab, tháng, ngày) thay vì tên widget.
- Chia nhóm bằng đường kẻ `line` và khoảng cách; không lồng thẻ trong thẻ.

## Trạng thái và tương tác

- Đủ loading (skeleton tĩnh), empty, error (kèm nút thử lại), success.
- Hover, active đổi màu tức thì; không transition, không hiệu ứng lặp khi chạy nền. Ngoại lệ duy nhất: icon làm mới quay trong lúc đang tải.
- Focus: outline 2px `accent`. Nút bấm tối thiểu 24×24px.
- Icon: Lucide; nút chỉ có icon phải có `aria-label` và `title`.

## Theme
- Định nghĩa ở `src/shared/themes/<id>.ts`; thành phần chỉ dùng token, không viết màu riêng theo theme.
- Thêm theme: tạo file định nghĩa, đăng ký trong `themes/index.ts`, thêm id vào `SKINS` (`config.rs`) và tên vào `menu.rs`.
- Mọi cặp chữ/nền đạt 4.5:1, kể cả trên hình chìm (`theme.test.ts` kiểm tự động). Hình chìm tối đa 8%.
- Mỗi theme có ít nhất hai chế độ và bốn màu nhấn trở lên; mỗi theme nhớ lựa chọn riêng. Họa tiết khác nhau theo chế độ khai ở `variants`, đổi màu một file SVG bằng `recolor`.
- **Lịch Bloc:** Giấy ngà (`#EAE0C8`, dải `#B54434`, ngày thường `#2A4B6C`) và Giấy đêm (`#2A2119`, dải `#8F3327`). Đường chia mục dùng lớp `ruled`/`ruled-below`.
- **Thủy Mặc:** đen trắng tương phản mạnh, Giấy trắng và Mực đêm; núi mực và nét cọ; son chỉ cho ấn, nút thêm, Chủ nhật, ngày lễ, ngày xấu.
- **Đạo Giáo:** Gỗ mun (mặc định) và Hoàng chỉ; khung hồi văn 9-slice, thái cực bát quái (thứ tự Tiên Thiên), tờ lịch riêng.
- **Mật Tông** (`vajrayana`): màu khoáng thangka, Vải Thangka và Lưu ly; thanh tiêu đề boóc đô với dải ngũ sắc (`strip`); tờ lịch có số ngày giữa mandala. Chỉ dùng hình học và biểu tượng cát tường, không vẽ thần Phật hay chân ngôn.
- **Âm Dương** (`yinyang`): Dương và Âm đảo nhau; đối xứng; tờ lịch có Thái Cực, Bát Quái Hậu Thiên (Ly trên, Khảm dưới), vòng 12 chi (Tý dưới, Ngọ trên), tô chi ngày và viền đứt chi xung.
- **Thiền** (`zen`): Giấy dó (`#F8F6F0`, mực `#2C2C2A`) và Gỗ mun (`#1C1917`, mực `#EFECE6`); rêu và vàng làm màu nhấn, chu sa dùng tiết chế; hình chìm hoa sen góc phải dưới; biểu tượng nét đơn ở `src/shared/zen/icons.tsx` (nét 1.25–1.5px, đầu tròn); chuyển màu 300ms ease-out, không nảy. Tờ lịch thoáng, một nút thắt vô tận ngăn ngày dương với ngày âm, ensō quanh câu nói. Không vẽ tượng Phật hay chân ngôn.
- Slot của theme: `seal`, `rule.image`, `overlay.frame`, `strip`, `variants`, `sheet`, `glyphs` (biểu tượng riêng cho chuông và nút cài đặt, hiện chỉ Thiền có). Nền tối tự đặt thì bỏ nét cọ.
- Cửa sổ Cài đặt giữ kiểu Đơn giản, theo sáng/tối của theme đang chọn.
- Vùng bấm tối thiểu 24px.
