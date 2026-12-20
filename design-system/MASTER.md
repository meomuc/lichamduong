# LunarWidget - Design System

Widget nhỏ đặt trên desktop, người dùng liếc nhanh: súc tích, yên tĩnh, đọc được trên mọi hình nền. Ba chế độ: Sáng (mô phỏng giấy lịch, mặc định), Tối, Trong mờ; màu nhấn do người dùng chọn. Giao diện vẽ bằng Slint (bộ vẽ phần mềm). Bảng màu tính ở `crates/app/src/theme.rs` rồi đẩy vào global `Theme` (`crates/app/ui/theme.slint`); thành phần chỉ đọc `Theme`, không viết màu riêng. Ngoại lệ có tên: global `Fixed` giữ ba màu không đổi theo theme (lớp phủ và chữ của Cửa sổ báo, bóng khung widget). Không dùng giá trị ngoài danh sách.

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
- Mọi màu chữ đạt 4.5:1 ở cả ba chế độ (test trong `crates/app/src/theme.rs`).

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
- Chuông ngày lễ (Cài đặt > Chung > Chuông ngày lễ): mặc định tắt. Bật từng nhóm; mốc "Nhắc trước" mặc định là đúng ngày, hoặc 1 hay 2 ngày trước. Chuông đi qua đúng hàng đợi và cửa sổ báo của nhắc nhở cá nhân, lúc 7 giờ sáng ngày lễ, dùng tên ngắn và "Còn … ngày" như mọi lịch khác.

## Bộ ký hiệu theo theme

Bản native có theme **Đơn giản**, **Thiền · Liên Hoa** (cột Thiền) và **Đình Làng · Sen Gốm** (cột Đình Làng, id `bloc`); các theme khác nằm trong bảng dưới để thêm sau. Hình ký hiệu là đường SVG khai trong `Theme.marks` (`theme.slint`), thành phần không rẽ nhánh theo tên theme. Các theme khác nhau bằng hình, không chỉ bằng màu (test `mark_tests`).

| Ký hiệu | Đơn giản | Đình Làng | Thủy Mặc | Đạo Giáo | Mật Tông | Âm Dương | Thiền |
|---|---|---|---|---|---|---|---|
| Đang chọn | vòng tròn `accent` | chữ nghiêng đậm `accent` | vòng mực hở | bát giác `gold` | vòng sen | vòng nửa đậm nửa mảnh | chữ nghiêng đậm `accent` |
| Hôm nay | vòng đứt | vòng gốm hai nét | chấm son | bát giác đứt | chuỗi hạt | bốn góc vuông | vòng 12 chấm |
| Ngày tốt | sao | hoa sen | hoa mai 5 cánh | hình thoi | bảo châu | hào dương | hoa sen |
| Ngày xấu | ✕ | mây giông | nét mực | hào âm | chùy phurba | hai tam giác đối đỉnh | hai gợn sóng |
| Nhắc nhở | chấm | chuông đình | giọt mực | hạt vàng | Tam Bảo (ba chấm) | Thái Cực nhỏ | chuông chùa |
| Ô tích | vuông bo | vòng ensō | khoanh mực hở | hình thoi vàng | vòng kép vàng | tròn nửa đen nửa trắng | vòng ensō |
| Nút thêm | viền `accent` | dấu cộng phẳng | ấn son viền trong | viền đôi vàng | tròn boóc đô viền vàng | tròn viền trong | dấu cộng phẳng |
| Dấu mục / thu gọn | mũi tên | mái đình, hoa sen, hoa chanh | ấn son nhỏ | quẻ ba hào | chày kim cương | Thái Cực nhỏ | pháp luân |

Hoa văn của theme (dải gáy, hình chìm, đường chia, góc khung, mũi tên, dấu mục) là dữ liệu `Theme.art`, khai trong `skin_art` (`theme.rs`). Riêng Đình Làng: dải ngói có cả ở Lịch tổng quan và Nhắc nhở, khung góc mây quanh tờ lịch, lưới tháng và bảng thông tin đồng hồ, số ngày trượt 240ms một lần khi đổi ngày (tắt theo cài đặt hiệu ứng của Windows). Màu gốc ở `.scratch/specs/themes/dinh.theme.json`.

Ngoại lệ: chế độ Năm dùng chung một kiểu (vòng tròn hôm nay, gạch chân ngày có nhắc nhở) cho mọi theme, vì ô ngày rộng khoảng 14px không đủ chỗ cho nét riêng.

- "Nên làm / Nên tránh" dùng dấu ngày tốt và ngày xấu của theme.
- Tiêu đề đầu widget, tab chế độ xem và tiêu đề mục: phông serif của theme, đậm.
- Tên widget thống nhất: "Lịch tổng quan", "Tờ lịch", "Nhắc nhở", "Đồng hồ".

## Xem ngày theo tuổi

- Nằm dưới Phong thủy, thu gọn được. Ngày xung là chip viền `red` kèm dấu ngày xấu của theme; đang chọn thêm vòng `accent` 2px.
- Ngày tháng người dùng nhập luôn theo thứ tự ngày/tháng/năm.

## Đánh dấu đang chọn

- Không tô nền cho ngày hay dòng đang chọn; dùng viền. Ngoại lệ: tab và nút chọn một trong nhóm (`TextButton` `active`) tô nền `accent` với chữ `on-accent`, vì chúng là điều khiển chính của hàng.
- Ô ngày: vòng và dấu hôm nay theo bộ ký hiệu của theme. Dòng danh sách và tuần: viền `accent`.
- Theme phẳng (`Theme.flat`, Thiền · Liên Hoa và Đình Làng · Sen Gốm): không tô nền, không vẽ viền cho điều khiển, tab, chip, dòng và ô ngày; đang chọn là chữ nghiêng đậm màu `accent`, không gạch chân. Ô nhập dùng nền `surface`, chỉ có viền khi focus.
- Mọi điều khiển báo trạng thái chọn cho trình đọc màn hình (`accessible-checked`).

## Theme vẽ từ file (Thủy Mặc, Công Bút)

Bảng màu, ký hiệu, icon và tranh nằm trong `crates/app/assets/themes/` (JSON và SVG mẫu có chỗ `{{tên-màu}}`), đọc bởi `skins.rs`. Bản vẽ đã duyệt: `.scratch/specs/themes/{inkwash,qinglu}*.html`.

| | Thủy Mặc · Thư Họa (`inkwash`) | Công Bút · Thanh Lục (`qinglu`) |
|---|---|---|
| Phông | Splash (số ngày, thứ), Playball (còn lại) | Charmonman (đề mục, số), Cormorant Upright (chữ nhỏ) |
| Thanh tiêu đề | cùng màu giấy | dải lam, tab đang chọn là viên lá vàng |
| Tờ lịch | núi mực, ấn can chi đỏ mép đẽo | sơn thủy, ấn can chi viền vàng, mũi tên trong đĩa viền kép |
| Đồng hồ | vòng ensō | tranh thanh lục, số 12 · 3 · 6 · 9 trong huy hiệu |
| Cửa sổ báo | không lớp mờ, không khung; giờ trong vòng ensō | không lớp mờ, không khung; dải mây trên đầu |

Cửa sổ báo của hai theme này chỉ rộng bằng nội dung, đặt giữa màn hình chính; chữ có viền màu giấy 5px để đọc được trên mọi hình nền. Cỡ chữ cả thang nhân thêm 1,15 (Thủy Mặc) hoặc 1,18 (Công Bút).

## Đồng hồ, hộp thoại và thẻ theme (bản 2)

Bản vẽ đã duyệt: `.scratch/specs/themes/zen-dinh.v2.preview.html`.

- Mặt "Theo theme": Thiền là "Ensō Trăng Sen", Đình Làng là cảnh mái đình; cả hai vẽ sẵn ô cho giờ số ở phía dưới (thay mặt Pháp luân lấy màu theme của Thiền).
- Hộp thoại nhắc nhở: Thiền đặt giờ giữa bánh xe pháp có sen đỡ; Đình Làng có dải mái đình, tiêu đề trên biển son, giờ trên đĩa gốm. Cách dựng từng theme khai ở `skins::dialog`.
- Thẻ theme trong Cài đặt: ảnh đại diện 140×96 (`assets/themes/card-*.svg`, tô sẵn màu sáng), ba thẻ một hàng.

## Cửa sổ Cài đặt

- Cửa sổ có thanh tiêu đề hệ thống, tối thiểu 640×440; không đặt nút cài đặt trên mặt widget.
- Cột điều hướng trái 176px: Chung, Giao diện, Từng widget, Giới thiệu; nội dung cuộn dọc. "Từng widget" có thêm hàng nút chọn widget. Mặt đồng hồ nằm ở Từng widget > Đồng hồ, không còn ở Giao diện.
- Mỗi nhóm mở bằng một dòng tiêu đề (chữ serif), các dòng cách nhau bằng khoảng trắng, không bọc khung hay lồng thẻ. Nhãn và chú thích ở trên, điều khiển ở dưới hoặc bên phải.
- Công tắc cao 24px, kèm chữ "Bật"/"Tắt" bên trái; slider luôn kèm giá trị và đơn vị, kéo chỉ ghi khi nhả chuột và dùng được bằng phím mũi tên; chọn 1 trong vài mục dùng nhóm nút; màu có ô gợi ý, nút "Theo theme", "Chọn…" và ô mã `#rrggbb`.
- Thay đổi áp ngay, không có nút Lưu. Lỗi hiện thành một dòng đỏ báo lên trình đọc màn hình.
- Trang Giới thiệu có phiên bản, tác giả, nút "Mời tác giả ly cà phê" mở mã QR, nguồn dữ liệu, quyền riêng tư và ghi công Slint (`AboutSlint`).

## Chữ

- Heading, số ngày: phông serif của theme (`Theme.serif`): Đơn giản dùng Cambria, Thiền · Liên Hoa dùng Palatino Linotype, Đình Làng · Sen Gốm dùng Times New Roman.
- Body: `"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif`.
- Thang: `meta` 11, `body` 13, `title` 15, `day` 17, `display` 96 (`Theme.meta`, `Theme.body`…). Không dùng chữ dưới 11px ở 100%. Cỡ chữ riêng của widget nhân cả thang qua `Theme.scale`, kích thước widget qua `Theme.zoom`.
- Slint không có line-height: mỗi dòng nhận chiều cao cố định (`Theme.meta-line`, `Theme.body-line`).

## Bố cục

- Chiều cao theo nội dung (cài đặt "Chiều cao theo nội dung"): thân widget giữ cỡ tự nhiên, chạm đáy màn hình thì cuộn.
- Spacing bội số 4px.
- Bo góc `lg` / `md` / `sm` (widget / nút và ô / dấu nhỏ): Đơn giản 12 / 8 / 4px, Thiền · Liên Hoa 16 / 12 / 8px, Đình Làng · Sen Gốm 8 / 4 / 4px.
- Cửa sổ chừa lề trong suốt 8px; thẻ widget (`WidgetFrame`) có viền `ring` 1px và bóng `Fixed.shadow` để tách khỏi hình nền.
- Cùng Kích thước thì ba widget lịch rộng bằng nhau: 356px ở 100% kể cả lề. Kích thước 75–150%, riêng Đồng hồ 50–150%.
- Kéo cạnh hoặc góc để đổi cỡ (dải 12px): bề ngang 356–712px; kéo chiều cao thì tắt Chiều cao theo nội dung; Đồng hồ chỉ đổi Kích thước. Khóa vị trí thì không kéo được.
- Tờ lịch cao tối đa gấp đôi cỡ thu gọn (ba mục đều gập), nội dung dài hơn thì cuộn.
- Thanh tiêu đề 40px, là vùng kéo, mang nội dung thật (tab, tháng, ngày) thay vì tên widget.
- Chia nhóm bằng đường kẻ `line` và khoảng cách; không lồng thẻ trong thẻ.

## Trạng thái và tương tác

- Đủ loading (skeleton tĩnh), empty, error (kèm nút thử lại), success.
- Hover, active đổi màu tức thì; không transition (kể cả công tắc), không hiệu ứng lặp khi chạy nền. Đồng hồ có ngoại lệ riêng ở `pages/clock.md`.
- Focus: viền 2px `accent`. Vùng bấm tối thiểu 24×24px (ngoại lệ: ô ngày chế độ Năm, không bấm được).
- Đi được bằng Tab, Enter và phím cách; mọi điều khiển có nhãn (`accessible-label`) và báo được trạng thái bật hoặc chọn.
- Icon: Lucide (đường vẽ ở `Lucide` trong `parts.slint`); nút chỉ có icon phải có nhãn đọc to.

## Theme

- Bản native có **Đơn giản**, **Thiền · Liên Hoa**, **Đình Làng · Sen Gốm**, **Thủy Mặc · Thư Họa** và **Công Bút · Thanh Lục** (`BUILT_SKINS` trong `config.rs`), chọn ở Cài đặt (thẻ xem trước) hoặc menu khay. Cài đặt luôn theo Đình Làng, sáng hay tối theo theme đang chọn; Cửa sổ báo của Đơn giản là hộp thoại thường (ADR 0006); bốn theme còn lại có hộp thoại riêng, không lớp mờ, không khung. Màu nhấn gợi ý: Đơn giản 6, Thiền 4 (`#9c3d63 #4a5d4e #7a5205 #2c5a78`), Đình Làng 4 (`#1f4e79 #6b3e1f #2d6355 #45382c`). Theme đã chọn mà chưa có thì hiện tạm bằng Đơn giản (dùng lựa chọn đã nhớ của Đơn giản), `appearance.skin` giữ nguyên trong file và không tự tắt Đồng hồ hay Nhắc nhở; Cài đặt không liệt kê theme chưa có. Mặt đồng hồ chưa có hiện Tối giản, `clock.face` giữ nguyên.
- Thêm theme: khai bảng màu và bộ ký hiệu dạng dữ liệu, đăng ký trong `SKINS` và `BUILT_SKINS` (`config.rs`); không viết màu riêng theo theme trong `.slint`.
- Mọi cặp chữ/nền đạt 4.5:1, kể cả màu nền và màu chữ người dùng chọn (tự kéo về cực cho đạt). Hình chìm tối đa 8%.
- Mỗi theme có ít nhất hai chế độ và bốn màu nhấn trở lên và nhớ lựa chọn riêng.
- Mô tả các theme dự kiến (Lịch Bloc, Đạo Giáo, Mật Tông, Âm Dương) vẫn theo bảng ký hiệu ở trên; họa tiết và khung riêng sẽ khai khi theme được làm lại cho bản native.
- Vùng bấm tối thiểu 24px.
