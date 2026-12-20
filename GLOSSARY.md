# Thuật ngữ

| Thuật ngữ | Nghĩa trong mã |
|---|---|
| Widget | Một trong 4 cửa sổ: `widget-calendar`, `widget-tearoff`, `widget-reminder`, `widget-clock` |
| Ngày đang chọn | `AppState.selected_date`, dùng chung cho 3 widget |
| Chi tiết ngày | `DayDetail`, dữ liệu cào từ xemngay.com |
| Thông tin offline | `DayInfo`, tính bằng `lunar.rs` |
| Ngày mốc | `Reminder.date`, ngày dương của lần nhắc đầu tiên |
| Lần xảy ra | Một ngày cụ thể mà nhắc nhở lặp rơi vào; "hoàn thành" tính theo lần xảy ra |
| Hoàng Đạo / Hắc Đạo | Ngày tốt / xấu theo `dayKind` |
| Xem ngày theo tuổi | `AgeMonth`: kết quả xemngay.com theo `general.birthDate` cho một tháng |
| Ngày xung tuổi | `clashDays`: ngày dương xung khắc với tuổi người xem; khác Ngày xấu (chung cho mọi người) |
| Ngày xấu | `badDayOf`: Tam Nương (âm 3, 7, 13, 18, 22, 27) hoặc Nguyệt Kỵ (âm 5, 14, 23); khác Hắc Đạo |
| Mùng 1, rằm | Ngày 1 và 15 âm lịch, tô đỏ trên lịch |
| Lớp hiển thị | `Layer`: gắn desktop, bình thường, trên cùng |
| Bấm xuyên | `clickThrough`: chuột đi xuyên qua widget, giữ Alt để thao tác |
| Độ đậm | `opacity` của widget, 10-100% |
| Hít mép | `snap`: tự căn vào mép màn hình hoặc widget khác khi thả |
| Thẻ | Phần nhìn thấy của widget, nhỏ hơn cửa sổ 8px mỗi phía |
| Ngày tốt | `GoodDay`: ngày được xemngay.com xếp hạng trong tháng; sao đặc là Rất đẹp (3 hạng đầu), sao rỗng là Tốt |
| Chiều cao theo nội dung | `autoHeight`: cửa sổ cao đúng bằng nội dung; kéo mép trên hoặc dưới thì tắt |
| Cỡ chữ | `fontScale`, chỉ phóng chữ; khác Kích thước (`scale`) phóng cả widget |
| Cửa sổ báo | `alarm-*`: cửa sổ phủ màn hình khi đến giờ nhắc |
| Báo trước | `warnings`: các mức báo (phút trước giờ nhắc), chọn được nhiều; `notified` ghi mức gần nhất đã báo cho từng lần nhắc |
| Kiểu lặp | `repeat`: không lặp, hằng ngày, hằng tuần, hằng tháng, hằng năm; tháng và năm theo dương lịch hoặc âm lịch. Tháng thiếu ngày thì nhắc vào ngày cuối; tháng âm tính cả tháng nhuận, năm âm thì không |

## Đa theme
- **Theme** (mã: `skin`): bộ chất liệu của widget gồm màu, chữ, viền, bóng, họa tiết và bố cục tờ lịch.
- **Chế độ màu** (mã: `appearance.theme`): Sáng, Tối, Trong mờ; mỗi theme khai báo chế độ nó hỗ trợ.
- **Màu nhấn** (mã: `appearance.accent`): màu của ngày đang chọn, nút chính, công tắc. Theme khai vài màu gợi ý; mỗi theme nhớ lựa chọn riêng (mã: `appearance.looks`).
- **Lớp họa tiết** (`overlay`): vân giấy lặp và hình chìm nằm dưới nội dung.
- **Ấn chương** (`seal`): ấn son chữ Hán đánh dấu mùng 1, rằm, ngày bắt đầu tiết khí.
- **Các theme:** `modern` Đơn giản, `bloc` Lịch Bloc, `inkwash` Thủy Mặc, `taoist` Đạo Giáo, `vajrayana` Mật Tông, `yinyang` Âm Dương, `zen` Thiền.
- **Pháp luân:** bánh xe tám nan của nhà Phật. **Ensō:** vòng tròn vẽ một nét hở. **Nút thắt vô tận:** một trong tám biểu tượng cát tường.
- **Ngày truyền thống** (mã: nhóm `traditional`): lễ theo âm lịch hoặc tiết khí. **Ngày kỷ niệm** (mã: `modern`, khác theme cùng mã): ngày theo dương lịch.
- **Ngày nghỉ lễ** (mã: `dayOff`): ngày nghỉ hưởng lương theo luật; chỉ ngày này tô đỏ số.
- **Chi xung:** địa chi cách chi của ngày nửa vòng (Tý–Ngọ, Sửu–Mùi…).
- **Tờ lịch bloc:** bố cục tờ lịch xé gồm gáy, hai dải đỏ và ba cột đáy.
- **Mặt đồng hồ** (`clock.face`): `theme` Theo theme (mặc định), `ink` Thủy Mặc, `elements` Ngũ Hành, `bagua` Bát Quái, `luopan` La Kinh, `mandala` Mandala, `zodiac` Con giáp, `dharma` Pháp luân. Bảy mặt chọn tay không đổi theo theme.
- **Canh giờ:** khoảng 2 giờ ứng với một địa chi; giờ Tý từ 23:00.
- **Quẻ của giờ:** quẻ lập theo Mai Hoa Dịch Số (xem ADR 0003); **hào động** là hào được đánh chấm.
- **Nạp âm:** hành của ngày theo vòng 60 hoa giáp.
