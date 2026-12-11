---
label: ready-for-agent
---

# Đặc tả: giao diện native bằng Slint thay Tauri (cấp XL)

Nguồn quyết định: [bản đồ wayfinder](../wayfinder/native-ui/map.md) (13 ticket đã đóng), ADR 0002, ADR 0004, ADR 0005. Thuật ngữ theo `GLOSSARY.md`.

Người dùng chốt thêm ngày 12/12/2026, ngoài bản đồ: ngày lễ và kỷ niệm có trong bản đầu; bản đầu không có chỗ chọn theme; ẩn cách xếp Bát Quái; chọn màu bằng hộp thoại Windows.

## Problem Statement

Widget Lịch Âm Dương nằm trên màn hình cả ngày nhưng chạy trên WebView2, nên chiếm nhiều bộ nhớ hơn hẳn mức một tiện ích xem lịch nên có. Người dùng muốn giữ đúng những gì đang dùng (bốn Widget, nhắc nhở, khay, báo hẹn) mà máy nhẹ đi, và nâng cấp không mất dữ liệu hay phải cài đặt lại.

## Solution

Viết lại phần giao diện bằng Rust thuần với Slint, vẽ bằng phần mềm. Phần không vẽ và không gọi Windows chuyển vào một crate lõi dùng chung. Bản native đầu có đủ chức năng hiện có, với theme Đơn giản và ba Mặt đồng hồ, chiếm dưới 30MB bộ nhớ riêng khi bật cả bốn Widget, và cài đè lên bản đang dùng.

## User Stories

### Nâng cấp và dữ liệu
1. Là người đang dùng bản 1.3.0, tôi muốn chạy bộ cài mới và có bản native thay đúng chỗ bản cũ, để máy không có hai mục cài đặt.
2. Là người đang dùng, tôi muốn nhắc nhở, cài đặt, vị trí Widget và dữ liệu xem ngày đã lưu còn nguyên sau khi nâng cấp, để không phải làm lại.
3. Là người đã bật "Khởi động cùng Windows", tôi muốn app vẫn tự khởi động sau khi nâng cấp, kể cả khi chọn "gỡ trước khi cài".
4. Là người muốn quay lại, tôi muốn cài lại 1.3.0 và nó vẫn đọc được dữ liệu, để nâng cấp không phải đường một chiều.
5. Là người đang chọn một theme chưa có trong bản đầu, tôi muốn thấy Đơn giản nhưng lựa chọn theme, chế độ màu và màu nhấn đã lưu không bị ghi đè, để theme quay lại khi được làm xong.
6. Là người đang chọn theme chưa có, tôi muốn việc hiện tạm bằng Đơn giản không tự tắt Đồng hồ và Nhắc nhở.
7. Là người đang chọn Mặt đồng hồ chưa có, tôi muốn thấy mặt Tối giản và giữ nguyên lựa chọn đã lưu.
8. Là người nâng cấp, tôi muốn file chạy cũ được dọn còn dữ liệu để nguyên.

### Widget chung
9. Là người dùng, tôi muốn bật tắt từng Widget (Lịch tổng quan, Tờ lịch, Nhắc nhở, Đồng hồ), và Widget đang tắt không chiếm bộ nhớ cửa sổ.
10. Là người dùng, tôi muốn kéo Widget bằng thanh đầu và đổi kích thước, và vị trí được nhớ.
11. Là người dùng, tôi muốn Widget Hít mép vào màn hình và Widget khác, bật tắt và chỉnh được khoảng hút.
12. Là người dùng, tôi muốn chọn Lớp hiển thị: gắn desktop (còn hiện khi nhấn Win+D), bình thường, trên cùng.
13. Là người dùng, tôi muốn nút ghim trên đầu Widget để đưa lên trên cùng hoặc bỏ ghim.
14. Là người dùng, tôi muốn khóa vị trí để không kéo nhầm.
15. Là người dùng, tôi muốn Bấm xuyên, và giữ Alt để thao tác tạm.
16. Là người dùng, tôi muốn chỉnh Độ đậm 10-100% và tùy chọn rõ lên khi di chuột vào, với chữ vẫn đậm đều.
17. Là người dùng, tôi muốn chỉnh Kích thước 75-150% và Cỡ chữ 85-130% riêng từng Widget.
18. Là người dùng, tôi muốn đổi màu chữ, màu nền từng Widget, và màu khó đọc được tự chỉnh đậm nhạt.
19. Là người dùng, tôi muốn Chiều cao theo nội dung, tắt được để kéo tay.
20. Là người dùng, tôi muốn chuột phải vào Widget để khóa vị trí, ẩn hoặc mở Cài đặt, còn trong ô nhập thì vẫn sao chép, dán được.
21. Là người dùng, tôi muốn nút ẩn đưa Widget xuống khay và app vẫn chạy.
22. Là người dùng nhiều màn hình khác mức phóng, tôi muốn Widget đúng cỡ và nét khi kéo sang màn hình kia.
23. Là người dùng, tôi muốn Widget không hiện trên thanh tác vụ.
24. Là người dùng, tôi muốn chế độ Sáng, Tối, Trong mờ và màu nhấn của theme Đơn giản.
25. Là người dùng, tôi muốn các trạng thái đang tải, trống, lỗi hiện rõ như hiện nay.

### Lịch tổng quan
26. Là người dùng, tôi muốn xem Tuần, Tháng, Năm với ngày dương và âm, tính offline.
27. Là người dùng, tôi muốn lùi, tiến trong khoảng ngày app hỗ trợ.
28. Là người dùng, tôi muốn bấm một ngày để thành Ngày đang chọn và các Widget khác đổi theo.
29. Là người dùng, tôi muốn thấy mùng 1, rằm, tiết khí, Ngày nghỉ lễ được đánh dấu.
30. Là người dùng, tôi muốn thấy Ngày tốt (Rất đẹp, Tốt), Ngày xấu, ngày có nhắc nhở bằng ký hiệu khác nhau về hình, kèm chú giải.
31. Là người dùng, tôi muốn thử tải lại khi không lấy được Ngày tốt.

### Tờ lịch
32. Là người dùng, tôi muốn xem ngày dương, âm, can chi của Ngày đang chọn và lùi, tiến từng ngày, không cần mạng.
33. Là người dùng, tôi muốn thấy tên ngắn của Ngày truyền thống và Ngày kỷ niệm, rê chuột hoặc bấm để đọc đầy đủ, có ghi "Nghỉ lễ".
34. Là người dùng, tôi muốn xem Chi tiết ngày (nên làm, nên tránh, giờ tốt, xuất hành, xung, trực, nạp âm, tiết khí, sao) và nút làm mới.
35. Là người dùng, tôi muốn thu gọn mục Phong thủy và mục Ngày tốt nhất, và app nhớ.
36. Là người dùng, tôi muốn bấm một Ngày tốt nhất để chọn ngày đó.
37. Là người đã nhập ngày sinh, tôi muốn thấy Ngày xung tuổi, ngày tốt hợp tuổi và tháng, năm xung.
38. Là người mất mạng, tôi muốn thấy dữ liệu đã lưu hoặc thông báo lỗi rõ ràng, còn lịch âm vẫn đúng.

### Nhắc nhở
39. Là người dùng, tôi muốn thêm, sửa, xóa (có xác nhận) và đánh dấu hoàn thành theo từng Lần xảy ra.
40. Là người dùng, tôi muốn gõ tiêu đề và ghi chú tiếng Việt bằng UniKey đúng, kể cả sửa giữa câu và dán.
41. Là người dùng, tôi muốn chọn mọi Kiểu lặp hiện có, theo dương lịch hoặc âm lịch.
42. Là người dùng, tôi muốn chọn nhiều mức Báo trước.
43. Là người dùng, tôi muốn danh sách chia "Hôm nay" và "Sắp tới".
44. Là người dùng, tôi muốn tab Cá nhân, Truyền thống, Kỷ niệm, theo công tắc trong Cài đặt; bấm một ngày lễ để chọn nó, xem thêm hoặc thu gọn danh sách.

### Đồng hồ
45. Là người dùng, tôi muốn đồng hồ kim với mặt Tối giản, La Kinh, Pháp luân.
46. Là người dùng, tôi muốn bật tắt kim giây.
47. Là người dùng, tôi muốn bật bảng thông tin phong thủy: canh giờ Hoàng/Hắc Đạo, ngũ hành, Quẻ của giờ, âm lịch, tiết khí, pha trăng.
48. Là người dùng, tôi muốn ngăn cài đặt nhanh đổi mặt, kim giây, thông tin, độ đậm; Esc để đóng.
49. Là người dùng, tôi muốn đồng hồ ngừng vẽ khi bị che hết hoặc bị ẩn, để máy nhàn.
50. Là người bật giảm chuyển động trong Windows, tôi muốn bánh Pháp luân đứng yên.

### Cửa sổ báo và thông báo
51. Là người dùng, tôi muốn đến giờ thì Cửa sổ báo phủ mọi màn hình, ghi rõ còn bao lâu và ngày âm.
52. Là người dùng, tôi muốn "Tắt" từng nhắc nhở, tắt tất cả, hoặc "Nhắc lại sau 5 phút", và Alt+F4 không đóng được.
53. Là người dùng, tôi muốn nhắc nhở đến thêm không bị phím Enter đang bấm tắt nhầm.
54. Là người dùng, tôi muốn Cửa sổ báo không che Task Manager, và có thông báo Windows thay thế nếu cửa sổ không mở được.
55. Là người tắt "Bắt buộc tắt khi đến giờ nhắc", tôi muốn nhận thông báo Windows.
56. Là người dùng, tôi muốn nhắc nhở chưa bấm Tắt được báo lại sau khi mở lại app, và mốc bị lỡ chỉ báo bù một lần.

### Khay
57. Là người dùng, tôi muốn chú thích khay ghi nhắc nhở kế tiếp.
58. Là người dùng, tôi muốn menu khay có: nhắc kế tiếp, nhắc hôm nay, thêm nhắc nhở, bật tắt từng Widget, hiện tất cả, ẩn tất cả, Bấm xuyên, khởi động cùng Windows, Cài đặt, Giới thiệu, mời cà phê, Thoát.
59. Là người dùng, tôi muốn bấm trái icon khay để hiện lại các Widget.
60. Là người dùng, tôi muốn mở app lần hai thì chỉ hiện lại các Widget của bản đang chạy.

### Cài đặt
61. Là người dùng, tôi muốn cửa sổ Cài đặt có đủ mục Chung, Từng widget, Giao diện, Giới thiệu như hiện nay.
62. Là người dùng, tôi muốn mở file cấu hình, sửa tay rồi Nạp lại, và phần sửa tay không bị ghi đè.
63. Là người dùng, tôi muốn Cài đặt chỉ liệt kê theme và Mặt đồng hồ đã có.
64. Là người dùng, tôi muốn nhập ngày sinh theo ngày/tháng/năm, biết nó được gửi tới xemngay.com, và xóa thì dữ liệu đã lưu theo nó cũng mất.
65. Là người dùng, tôi muốn trang Giới thiệu có phiên bản, tác giả, mã QR, nguồn dữ liệu, quyền riêng tư và ghi công Slint.

### Bàn phím và trợ năng
66. Là người dùng bàn phím, tôi muốn đi bằng Tab, bấm bằng Enter và phím cách, luôn thấy viền focus.
67. Là người dùng trình đọc màn hình, tôi muốn mọi điều khiển có nhãn, báo được đang chọn hay đang bật, và không đọc lặp chữ trong nút.
68. Là người dùng trình đọc màn hình, tôi muốn được báo khi tháng đang xem đổi.

### Hiệu năng
69. Là người dùng, tôi muốn app chiếm dưới 30MB bộ nhớ riêng khi bật bốn Widget và rảnh một phút.

### Người phát triển
70. Là người phát triển, tôi muốn app Tauri dùng được lõi mới ngay, để lõi được kiểm bằng app thật trước khi có giao diện mới.
71. Là người phát triển, tôi muốn màu, chữ, ký hiệu của theme là dữ liệu, để thêm sáu theme còn lại không phải viết lại giao diện.
72. Là người phát triển, tôi muốn bản đang phát triển chạy được cạnh app đã cài với dữ liệu riêng.

## Implementation Decisions

### Crate
- Cargo workspace ở gốc repo gồm lõi (`lunar-core`), app native và app Tauri. `target/` và profile release đưa lên gốc.
- App native tạm tên `lunar-native`; gỡ Tauri xong mới đổi file chạy về `lunar-widget.exe`.
- Lõi giữ mọi thứ không vẽ và không gọi Windows: âm lịch, phong thủy, ngày lễ, nhắc nhở và báo trước, cấu hình, đọc ghi file, tải và đọc xemngay.com, hàng đợi Cửa sổ báo, tóm tắt khay, trạng thái chuột và ngủ, Hít mép. Lõi không phụ thuộc Slint, Tauri, Win32.
- App chỉ còn cửa sổ, khay, thông báo, chuột, tự khởi động và đổ dữ liệu lên giao diện.
- Quy tắc nghiệp vụ đang ở TypeScript chuyển sang lõi, chỉ phần bản đầu dùng. Màu, kiểu, hình học mặt đồng hồ nằm ở app. React giữ nguyên.

### Trạng thái thay IPC
- Một đối tượng trạng thái (kiểu của lõi) do app giữ trên luồng giao diện. Giờ hiện tại, thư mục dữ liệu, tỉ lệ màn hình và hàm tải trang được truyền vào.
- Mỗi thao tác trả về "đã đổi gì"; app có một hàm duy nhất đổ lại vào các Widget bị ảnh hưởng.
- Lõi trả dữ liệu sẵn để hiện cho từng Widget (cờ và chuỗi tiếng Việt); app chỉ chép sang kiểu Slint.
- Luồng nền chỉ tải mạng và đếm giờ, gửi kết quả về vòng lặp giao diện. Không runtime async, không bus sự kiện. Giữ `revision` để bỏ kết quả đến muộn.
- Đổi cài đặt giữ đường bản vá JSON: đọc lại file, trộn, `sanitize`, ghi.

### Dữ liệu
- Đọc thẳng `settings.json`, `reminders.json`, cache; không đổi định dạng, không chạy chuyển đổi. Phần chuyển dữ liệu từ bản trước `settings.json` đang có thì đi theo lõi.
- Trạng thái gập/mở và tab ghi vào `ui-state.json` mới. Giá trị cũ trong `localStorage` không chuyển.
- Theme chưa có: hiển thị Đơn giản, dùng và ghi lựa chọn đã nhớ của Đơn giản trong `appearance.looks`; `appearance.skin` và chế độ, màu nhấn của theme đã lưu giữ nguyên.
- Mặt chưa có: hiển thị Tối giản, không ghi đè `clock.face`.
- Bản đầu chỉ có một theme nên không có chỗ chọn theme (Cài đặt, khay, chuột phải). Cách xếp Bát Quái không hiện, giá trị đã lưu giữ nguyên.

### Giao diện
- Slint 1.19, backend winit, bộ vẽ phần mềm, giấy phép Royalty-free, ghi công bằng `AboutSlint`.
- Bố cục, màu, chữ theo `design-system/MASTER.md`; icon Lucide; mọi thay đổi giao diện làm bằng Impeccable. Chấp nhận khác ở bóng đổ trong, hiệu ứng xoay, làm mượt.
- Theme là dữ liệu: màu, phông, thang chữ, đường ký hiệu do Rust đẩy vào `global Theme` của từng cửa sổ.
- Chữ giao diện dùng phông hệ thống. Chữ Hán dùng TW-Kai (OFL 1.1) cắt còn các chữ app dùng, đóng kèm, nạp cho cả Slint và `resvg`, kèm bản quyền, toàn văn OFL và dòng ghi nguồn.
- Slint thiếu `line-height`, nét đứt, chữ dọc: đặt chiều cao từng dòng, ghép nét đứt từ cung, xếp từng chữ.
- Mặt đồng hồ: Rust sinh SVG, `resvg` dựng ảnh đúng cỡ điểm ảnh thật, chỉ dựng lại khi nội dung mặt hoặc mức phóng đổi; kim là `Path` của Slint đè lên; chữ số giờ là `Text`. Pháp luân dùng bộ màu riêng của mặt chọn tay.
- Chọn màu tùy ý dùng hộp chọn màu của Windows, kèm ô mã `#rrggbb` và màu gợi ý.
- Trợ năng ngang bản web: `accessible-role: none` cho chữ con trong nút, `accessible-checkable`/`accessible-checked` cho trạng thái chọn, vùng live cho đổi tháng.

### Cửa sổ và Windows
- Slint lo trên cùng, kéo, đổi cỡ, chặn đóng, vị trí và DPI, tạo và hủy cửa sổ; winit lo ẩn thanh tác vụ, Bấm xuyên, liệt kê màn hình; Win32 lo gắn desktop (ADR 0002, không dùng `set_always_on_bottom`), chặn menu Alt, nhận biết bị che bằng kiểm định kỳ; tự viết Hít mép và đặt lại vị trí khi đổi DPI.
- Độ đậm làm bằng cửa sổ layered (`WS_EX_LAYERED` + `LWA_ALPHA`), không dùng `opacity` của Slint.
- winit ghi đè toàn bộ `GWL_EXSTYLE` mỗi lần đổi một cờ, nên **chỉ một chỗ** được đổi cờ cửa sổ và luôn đặt lại Độ đậm sau cùng.
- Lời gọi `unsafe` Win32 gom trong một module.

### Thay plugin Tauri
- Khay và menu: `SystemTrayIcon` của Slint.
- Thông báo: `tauri-winrt-notification`, AUMID `vn.lunarwidget.desktop`, cần lối tắt Start Menu mang AUMID do bộ cài đặt.
- Một bản chạy: mutex có tên, cửa sổ ẩn, `WM_COPYDATA`.
- Tự khởi động: tự ghi `HKCU\...\Run` giá trị `LichAmDuong` và `StartupApproved\Run`.
- HTTP: `ureq` 3, hàm đồng bộ ở lõi; app Tauri gọi qua `spawn_blocking`. Làm lại chính sách chỉ chuyển hướng trong cùng trang và giới hạn kích thước phản hồi đang có.

### Bộ cài và gỡ Tauri
- File NSIS viết tay trong repo, dựa trên script đang sinh. Giữ `productName` `LichAmDuong`, `identifier` `vn.lunarwidget.desktop`, cài theo người dùng, tên file chạy.
- Không làm mất mục tự khởi động khi nâng cấp; dọn file chạy cũ, để nguyên dữ liệu.
- App Tauri và React chỉ sửa lỗi, giữ chạy được tới khi bản native đạt nghiệm thu, rồi xóa một lần trước khi phát hành.

### Thứ tự
1. Ghi bản chuẩn âm lịch 1900–2199 từ mã hiện tại.
2. Rút lõi, app Tauri dùng ngay, `npm run check` và e2e hiện có xanh.
3. Viết app native.
4. Nghiệm thu, bộ cài, thử nâng cấp từ 1.3.0.
5. Xóa Tauri và React, đổi tên file chạy, phát hành.

## Testing Decisions

Test tốt chỉ nhìn hành vi bên ngoài: gọi thao tác, kiểm dữ liệu hiển thị, "đã đổi gì" và file ghi ra; không kiểm cách làm bên trong.

- **Điểm test chính (đã chốt với người dùng 12/12/2026):** giao diện công khai của đối tượng trạng thái ở lõi, với giờ, thư mục dữ liệu tạm và hàm tải trang giả. Phủ chọn ngày, lịch, nhắc nhở và lặp, báo trước, hàng đợi báo, đổi cài đặt, theme và mặt chưa có, tóm tắt khay, kết quả mạng đến muộn.
- **Test module đang có** (âm lịch, phong thủy, nhắc nhở, cấu hình, hàng đợi báo, tóm tắt khay, menu, Hít mép, đọc trang với fixture) đi theo mã sang lõi, giữ nguyên ý. Test xemngay đang chạy qua runtime của Tauri đổi thành đồng bộ. Test với trang thật vẫn `#[ignore]`.
- **Quy tắc chuyển từ TypeScript:** viết lại test bằng Rust, theo các test web hiện có.
- **Âm lịch:** so mọi ngày 1900–2199 với bản chuẩn ghi trước khi tách.
- **Crate app:** tương phản WCAG AA và hình học mặt đồng hồ. Không dùng bộ thử component nội bộ của Slint.
- **E2E smoke:** điều khiển file chạy thật qua Windows UI Automation (tìm theo nhãn, bấm), dữ liệu riêng, chạy được khi app đã cài đang mở. Không đụng công tắc khởi động cùng Windows. Kịch bản tính theo ngày hiện tại.
- **Đo:** script đo bộ nhớ riêng và CPU lúc rảnh; vượt 30MB (bốn Widget, rảnh một phút, không mở Cài đặt hay Cửa sổ báo) là lỗi. CPU ghi lại để so, không đặt ngưỡng.
- **Cổng chất lượng:** hook `pre-commit` chạy `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` cho cả workspace; còn Tauri thì `npm run check` chạy kèm.
- **Kiểm tay khi nghiệm thu:** nâng cấp thật từ 1.3.0 với cả hai lựa chọn ở trang cài lại; gõ UniKey; Narrator; Win+D và khởi động lại Explorer khi gắn desktop; kéo giữa hai màn hình khác mức phóng.

## Out of Scope

- Sáu theme còn lại (Lịch Bloc, Thủy Mặc, Đạo Giáo, Mật Tông, Âm Dương, Thiền) và các mặt Thủy Mặc, Ngũ Hành, Bát Quái, Mandala, Con giáp.
- Tính năng mới, gồm sao lưu nhắc nhở.
- Nền tảng ngoài Windows.
- Crate nền tảng riêng, ký số bộ cài, tự động cập nhật.

## Further Notes

Rủi ro còn mở, phải kiểm sớm khi triển khai:
- Menu khay động của Slint chưa thử.
- Bộ cài hiện tại có đặt AUMID cho lối tắt Start Menu không, chưa kiểm.
- Chuyển hướng tùy chỉnh và giới hạn kích thước với `ureq` chưa xác minh.
- Dựng lại ảnh mặt đồng hồ khi đổi mức phóng chưa thử.
- Cửa sổ layered sau khi khởi động lại Explorer chưa thử; phải thử lại Độ đậm mỗi lần nâng Slint hay winit.
- Vùng live cho trình đọc màn hình chưa thử.
- Chưa chọn bản `makensis` dùng để build.
- Bộ nhớ mới đo trên prototype (7-14MB), chưa đo app đủ chức năng.

Các số đo và prototype nằm cạnh bản đồ wayfinder.
