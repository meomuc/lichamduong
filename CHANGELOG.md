# Changelog

## [Unreleased]
### Added
- Widget Công việc (tắt sẵn, bật trong menu khay hoặc Cài đặt): hiện việc quá hạn và việc hôm nay, đánh dấu xong ngay tại chỗ.
- Cửa sổ Quản lý công việc (menu khay "Quản lý công việc…"): lọc Hôm nay, Sắp tới, Quá hạn, Tất cả, Có nhắc nhở, Lặp lại, theo danh sách và thẻ; sửa tên, ngày, giờ, ghi chú, việc con.
- Việc có thể lặp hằng ngày, tuần hoặc tháng, và nhắc trước giờ hẹn (đúng giờ, 10 phút, 30 phút, 1 giờ, 1 ngày). Việc không có giờ nhắc lúc 09:00.
- Việc lưu cục bộ trong `tasks.json`; file hỏng thì không bị ghi đè.

### Fixed
- Cài xong, biểu tượng ở khay hệ thống hiện thẳng trên thanh tác vụ thay vì nằm trong ô mũi tên (làm một lần ở lần chạy đầu của bản đã cài; ẩn đi thì không bật lại). Cài im lặng cũng tự mở app.
- Chọn "Ẩn widget" trong menu chuột phải không còn làm cả app tắt.
- Mặt đồng hồ theme Công Bút · Thanh Lục không còn tranh núi tràn ra ngoài vòng tròn.
- Nâng cấp từ bản cũ giữ lại vị trí, cỡ và trạng thái ghim của các widget.
- Bật khởi động cùng Windows mà Windows vẫn đang tắt mục đó thì Cài đặt nói rõ lý do, kể cả khi bấm từ menu khay.
- Hộp chọn màu luôn nằm trên cửa sổ Cài đặt và không làm nhắc nhở bị hoãn.
- Cửa sổ báo trên nhiều màn hình mở lỗi thì không còn để sót cửa sổ không đóng được.
- Qua nửa đêm khi đang xem một ngày khác, lịch, nhắc nhở và ngày lễ vẫn cập nhật "hôm nay".
- "Nạp lại" và lần mở app kế tiếp xóa đúng dữ liệu tra cứu theo tuổi khi ngày sinh đã bị sửa hoặc xóa tay.
- Danh sách nhiều nhắc nhở âm lịch không còn làm giao diện khựng lại.
- Lật nhiều tháng liên tiếp không còn mở một loạt kết nối tải cùng lúc; nội dung đang xem được tải trước.
- Bản phát hành không còn mở kèm cửa sổ console.
- `reminders.json` bị hỏng thì Nhắc nhở báo tên file đã cất, thay vì trống không lời giải thích; file có BOM do Notepad thêm vẫn đọc được.
- `settings.json` hỏng hoặc không ghi được thì ẩn, hiện widget vẫn có tác dụng ngay và Cài đặt nói rõ lý do.
- Menu khay đổi dấu chọn theo theme và Chế độ tối.
- Cửa sổ Cài đặt không còn dựng lại ảnh thẻ theme ở mỗi lần cập nhật.

### Changed
- Giao diện chuyển sang Rust thuần (Slint, bộ vẽ phần mềm), không còn WebView2 hay React: bộ nhớ riêng dưới 30MB khi bật bốn Widget. Dữ liệu, nhắc nhở, vị trí Widget và mục khởi động cùng Windows giữ nguyên khi nâng cấp.
- Bản đầu của giao diện mới có theme Đơn giản, Thiền · Liên Hoa, Đình Làng · Sen Gốm và ba mặt đồng hồ Tối giản, La Kinh, Pháp luân. Theme hoặc mặt khác đã chọn vẫn được giữ trong cài đặt, tạm hiện bằng Đơn giản hoặc Tối giản.

### Added
- Mặt đồng hồ "Theo theme" mới cho Thiền (vòng ensō, trăng, sen) và Đình Làng (mái đình bên ao sen); hộp thoại nhắc nhở riêng cho hai theme này, không lớp mờ, không khung.
- Thẻ chọn theme trong Cài đặt có ảnh đại diện, xếp ba thẻ một hàng.
- Hai theme mới cho cả bốn Widget: **Thủy Mặc · Thư Họa** (mực nước, chữ bút lông, ấn son) và **Công Bút · Thanh Lục** (núi xanh ngọc, son và vàng), mỗi theme có chế độ sáng và tối, phông chữ Việt đóng kèm. Với hai theme này, hộp thoại nhắc nhở không còn lớp mờ và khung, chỉ hiện nội dung giữa màn hình.
- Kéo cạnh hoặc góc widget để đổi cỡ; Đồng hồ thu nhỏ được tới 50% và có nút ẩn ngay trên mặt.
- Mục **Đánh giá** trên Tờ lịch chấm từng việc bằng sao. Tờ lịch cao tối đa gấp đôi cỡ thu gọn, dài hơn thì cuộn.
- Ba widget lịch cùng Kích thước thì rộng bằng nhau; mục đang chọn không còn gạch chân.
- Cửa sổ Cài đặt theo kiểu **Đình Làng**, sáng hay tối theo theme đang chọn. Trang Giao diện có ba thẻ xem trước để đổi theme, mỗi theme nhớ chế độ màu và màu nhấn riêng.
- Theme **Đình Làng · Sen Gốm** cho cả bốn Widget, theo truyền thống Việt: mái ngói, góc chạm mây, hoa sen, mái đình; số ngày trượt nhẹ khi lật tờ lịch; có chế độ sáng và tối. Chọn ở menu khay, mục **Giao diện**.
- Theme **Thiền · Liên Hoa** cho cả bốn Widget: hoa sen, bánh xe Pháp, sóng nước, vân mây; phong cách phẳng, mục đang chọn làm nổi bằng kiểu chữ và màu chữ; có chế độ sáng và tối. Chọn ở menu khay, mục **Giao diện**, cùng công tắc **Chế độ tối**.
- Ngày lễ truyền thống và ngày kỷ niệm của Việt Nam: tên ngắn hiện ngay trên Tờ lịch (bấm để đọc đầy đủ, ghi rõ "Nghỉ lễ"), và hai tab **Truyền thống**, **Kỷ niệm** trong Nhắc nhở. Cài đặt cho bật tắt từng nhóm ở từng nơi.
- Chuông ngày lễ trong Cài đặt > Chung: bật riêng ngày truyền thống hoặc ngày kỷ niệm. Mặc định tắt; khi bật thì đổ chuông lúc 7 giờ sáng đúng ngày lễ, hoặc từ 1 hay 2 ngày trước tùy mốc "Nhắc trước". Chuông đi qua cửa sổ báo như nhắc nhở thường.

### Changed
- Mục **Mặt đồng hồ** chuyển từ Giao diện sang Cài đặt > Từng widget > Đồng hồ, cạnh mục Thông tin phong thủy.
- Theme "Mặc định" đổi tên thành **Đơn giản**: chỉ mở Lịch tổng quan và Tờ lịch. Chuyển sang theme này thì Đồng hồ và Nhắc nhở được tắt; bật lại bằng tay lúc nào cũng được.
- Widget đang tắt không còn chiếm bộ nhớ (tắt Đồng hồ và Nhắc nhở bớt khoảng 70 MB). Bật lại mất khoảng nửa giây.
- Ngày 24/11 là số đỏ từ năm 2026 (nghỉ hưởng lương theo Nghị quyết 28/2026/QH16).

## [1.3.0] - 2026-12-11
### Added
- Theme mới **Thiền** với hai chế độ **Giấy dó** và **Gỗ mun** (thêm chế độ Trong mờ), bốn màu nhấn: dấu ensō, hoa sen, chuông chùa và pháp luân trên lịch; tờ lịch có nút thắt vô tận giữa ngày dương và âm, câu nói nằm trong vòng ensō.
- Mặt đồng hồ **Pháp luân**: bánh xe tám nan nhích một nấc theo mỗi giây, đứng yên khi tắt kim giây, khi đồng hồ bị che hoặc khi máy bật giảm chuyển động.

## [1.2.0] - 2026-12-11
### Added
- Nhắc nhở lặp hằng ngày, hằng tuần, hằng tháng; tháng chọn theo dương lịch hoặc âm lịch (mùng 1, ngày rằm…). Việc hằng ngày không chấm dấu lên lịch.
- Lưu ý: đã tạo nhắc nhở lặp kiểu mới thì đừng quay về bản 1.1 trở xuống, bản cũ không đọc được file.

### Changed
- Widget "Lịch hẹn" đổi tên thành "Nhắc nhở".
- Lịch tổng quan, Nhắc nhở và Đồng hồ thu nhỏ được bằng Tờ lịch, xếp thành một cột thẳng hàng.

## [1.1.0] - 2026-12-11
### Added
- Lịch Bloc có thêm chế độ **Giấy đêm**; Đạo Giáo có thêm chế độ **Hoàng chỉ** (giấy vàng, mực đen, chu sa).
- Thủy Mặc theo hướng đen trắng tương phản mạnh, có **Giấy trắng** và **Mực đêm**; son đỏ chỉ còn ở ấn, Chủ nhật, ngày lễ và ngày xấu.
- Mặt đồng hồ **Theo theme** đổi theo chế độ màu và màu nhấn đang chọn. Mặt bạn tự chọn vẫn giữ màu riêng.
- Theme mới **Mật Tông** (Kim Cương Thừa): màu khoáng thangka với hai chế độ **Vải Thangka** và **Lưu ly**, dải ngũ sắc, tờ lịch có số ngày giữa mandala, mặt đồng hồ **Mandala**.
- Theme mới **Âm Dương** (Bát Quái) với hai chế độ **Dương** và **Âm**; tờ lịch có Thái Cực, Bát Quái Hậu Thiên và vòng 12 con giáp, tô chi của ngày và đánh dấu chi xung; mặt đồng hồ **Con giáp**.
- Theme nào cũng chọn được màu nhấn (4 đến 6 màu soạn sẵn hoặc mã màu riêng), và mỗi theme nhớ chế độ màu, màu nhấn của nó. Cài đặt đang dùng giữ nguyên vẻ sau khi nâng cấp.

### Changed
- App nhẹ hơn nhiều: CPU lúc rảnh còn khoảng một phần ba, gần bằng không khi đồng hồ bị ẩn hoặc bị cửa sổ khác che hết; bớt hơn 120 MB bộ nhớ; bộ cài và file chạy nhỏ hơn. Kim giây vẫn chạy mượt.

### Fixed
- Cửa sổ báo hẹn đôi khi không quay lại được lên trên cùng (ví dụ sau khi mở Task Manager).

## [1.0.0] - 2026-12-11
Bản phát hành đầu tiên.

### Added
- Bộ cài tiếng Việt, ghi tác giả, giấy phép sử dụng miễn phí, chính sách quyền riêng tư và thông báo bản quyền của thư viện đi kèm.
- Bấm chuột phải vào icon khay đổi được theme, bật/tắt bấm xuyên qua widget, mở "Giới thiệu" và "Mời tác giả ly cà phê". Menu chuột phải của đồng hồ cũng đổi được theme.
- Cài đặt có trang "Giới thiệu": phiên bản, tác giả, mã QR mời tác giả ly cà phê, nguồn dữ liệu và ghi chú quyền riêng tư.
- Icon mới "Huyết Nguyệt" (trăng khuyết đỏ than hồng) cho ứng dụng, bộ cài và khay hệ thống.
- Lịch hẹn và Tờ lịch đồng bộ với theme: ô tích, nút thêm, tiêu đề mục, dấu thu gọn và biểu tượng "Nên làm / Nên tránh". Widget "Nhắc nhở" đổi tên thành "Lịch hẹn" ở khay và Cài đặt.
- Mỗi theme có bộ ký hiệu riêng trên lịch: vòng ngày đang chọn, dấu hôm nay, ngày tốt, ngày xấu và dấu có lịch hẹn. Dấu lịch hẹn chuyển xuống góc dưới phải ô ngày.
- Mặt đồng hồ "Theo theme" (mặc định cho bản cài mới): đổi theme thì đồng hồ đổi theo. Số giờ mỗi mặt một kiểu chữ riêng. Ai đã dùng bản trước chọn "Theo theme" ở nút bánh răng.
- Đồng hồ ẩn được bảng thông tin phong thủy: mặc định chỉ còn mặt tròn, bật lại bằng công tắc "Thông tin phong thủy" ở nút bánh răng hoặc trong Cài đặt. Đồng hồ cũng không còn bị kéo giãn nhầm ở mép cửa sổ.
- Lịch hẹn chọn được nhiều mức báo: đúng giờ, trước 10 phút, 30 phút, 1 giờ, 1 ngày, 2 ngày. Cửa sổ báo ghi rõ còn bao lâu; máy tắt lúc đến mốc thì mở lại chỉ báo bù một lần. Lịch hẹn cũ giữ nguyên mức đã đặt. Mức báo trước rơi qua nửa đêm giờ báo vào tối hôm trước thay vì dồn về 00:00.
- Widget mới "Đồng hồ": đồng hồ kim trôi mượt với 4 mặt (Thủy Mặc, Ngũ Hành, Bát Quái, La Kinh), kèm canh giờ Hoàng/Hắc Đạo, ngũ hành, quẻ Kinh Dịch, âm lịch, tiết khí và pha trăng. Nút bánh răng trên đồng hồ đổi nhanh mặt, kim giây, hệ Bát Quái và độ đậm.
- Xem ngày theo tuổi: nhập ngày sinh trong Cài đặt (ngày/tháng/năm), tờ lịch hiện ngày xung tuổi nên tránh, ngày tốt hợp tuổi và tháng, năm xung của tháng đang xem. Ngày sinh được gửi tới xemngay.com để tra cứu.
- Lịch đánh dấu ngày xấu (Tam Nương, Nguyệt Kỵ) bằng dấu ✕ đỏ, có chú giải và tên trong chú thích khi rê chuột.
- Mục "Ngày tốt nhất" trên tờ lịch thu gọn được, nhớ trạng thái.
- Ngày đang chọn và hôm nay được khoanh tròn thay vì tô nền; nút thêm lịch hẹn và dòng đang chọn chỉ còn viền.
- Hai theme mới: "Thủy Mặc Trung Hoa" (giấy tuyên, núi mực, nét cọ, ấn son ngày mùng 1, rằm, tiết khí) và "Đạo Giáo Trung Hoa" (gỗ mun, khung hồi văn, bát quái, tờ lịch có giờ cát).
- Đa theme: chọn "Mặc định" hoặc "Lịch Bloc Hoài Niệm" bằng thẻ xem trước trong Cài đặt, hoặc chuột phải vào widget. Đổi theme không làm dời widget.
- Theme Lịch Bloc: giấy ngà có vân, hình chìm tranh dân gian, dải đỏ gạch; tờ lịch ngày có gáy, số ngày lớn, danh ngôn và ba cột âm lịch, can chi, con giáp.
- Đến giờ hẹn, cửa sổ báo phủ mọi màn hình và chỉ đóng khi bấm "Tắt" hoặc "Nhắc lại sau 5 phút" (tắt được trong Cài đặt).
- Mỗi lịch hẹn chọn báo đúng giờ hoặc trước 5, 10, 30 phút, 1 giờ.
- Widget lịch hẹn chia hai mục "Hôm nay" và "Sắp tới".
- Menu khay: hẹn kế tiếp, hẹn hôm nay, thêm lịch hẹn, ẩn tất cả, khởi động cùng Windows.
- Mỗi widget chỉnh được cỡ chữ (85-130%), màu chữ và màu nền; có nút áp cho cả ba. Màu khó đọc được tự chỉnh đậm nhạt.
- Chiều cao widget tự khớp nội dung (tắt được trong Cài đặt nếu muốn kéo tay).
- Lịch tuần/tháng đánh dấu sao ngày tốt trong tháng theo xemngay.com.
- Khi thu mục Phong thủy, tờ lịch liệt kê các ngày tốt nhất tháng; bấm một ngày để chọn.
- Nút và kiểu lặp trong widget nhắc nhở dùng biểu tượng, rê chuột để xem tên.
- Mục Phong thủy trên tờ lịch thu gọn được.
- Cửa sổ Cài đặt (mở từ biểu tượng khay hoặc chuột phải vào widget) với ba nhóm: Chung, Từng widget, Giao diện.
- Mỗi widget chọn được: gắn desktop (vẫn hiện khi nhấn Win+D), bình thường hoặc luôn trên cùng; khóa vị trí; bấm xuyên (giữ Alt để thao tác).
- Tự hít vào mép màn hình và widget khác khi thả.
- Độ đậm 10-100% (có thể rõ lên khi di chuột vào), kích thước 75-150%.
- Giao diện Sáng, Tối, Trong mờ và màu nhấn tùy chọn.
- Khởi động cùng Windows.
- Toàn bộ cài đặt nằm trong `settings.json`, sửa tay được rồi bấm Nạp lại. Vị trí và trạng thái ghim cũ được giữ.

### Fixed
- Xóa ngày sinh dọn cả file tạm còn sót; ghi file lỗi không để lại bản dở.
- Ấn son không còn đè nút "Ngày sau"; đường kẻ vẫn thấy khi đặt màu nền tối.
- Lịch hẹn chưa bấm Tắt vẫn được báo lại sau khi khởi động lại ứng dụng.
- Cửa sổ báo không còn che Task Manager, không mở chồng hai lớp; lịch đến thêm không bị phím Enter tắt nhầm.
- Menu khay đếm đúng khi có hơn 10 lịch trong ngày; lịch tháng nhuận ghi đủ chữ "nhuận".
- Gõ phím Alt khi đang chọn một widget không còn làm ứng dụng đứng hình.

### Changed
- Widget có viền và bóng đổ, rõ trên mọi hình nền.
- Tab, tháng và ngày nằm trên thanh tiêu đề; chế độ Tuần hiển thị 7 hàng.
- Tờ lịch đưa "Nên làm / Nên tránh" lên trên; form nhắc nhở gọn hơn.

### Added
- Ba widget: lịch Tuần/Tháng/Năm, tờ lịch xé, nhắc nhở; đổi ngày ở một widget thì cả ba đổi theo.
- Lịch âm chạy không cần mạng.
- Thông tin phong thủy từ xemngay.com, lưu lại trên máy, có nút làm mới.
- Nhắc nhở một lần hoặc hàng năm theo dương lịch, âm lịch, báo bằng thông báo Windows.
- Khay hệ thống bật/tắt từng widget; nhớ vị trí, kích thước và trạng thái ghim.
