# Thuật ngữ

| Thuật ngữ | Nghĩa trong mã |
|---|---|
| Widget | Một trong 3 cửa sổ: `widget-calendar`, `widget-tearoff`, `widget-reminder` |
| Ngày đang chọn | `AppState.selected_date`, dùng chung cho 3 widget |
| Chi tiết ngày | `DayDetail`, dữ liệu cào từ xemngay.com |
| Thông tin offline | `DayInfo`, tính bằng `lunar.rs` |
| Ngày mốc | `Reminder.date`, ngày dương của lần nhắc đầu tiên |
| Lần xảy ra | Một ngày cụ thể mà nhắc nhở lặp rơi vào; "hoàn thành" tính theo lần xảy ra |
| Hoàng Đạo / Hắc Đạo | Ngày tốt / xấu theo `dayKind` |
| Mùng 1, rằm | Ngày 1 và 15 âm lịch, tô đỏ trên lịch |
