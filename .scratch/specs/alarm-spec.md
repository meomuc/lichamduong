# Đặc tả: Báo lịch hẹn bắt buộc tắt, danh sách Hôm nay / Sắp tới, khay thao tác nhanh

Cấp L. Trạng thái: chờ duyệt.

## Hiện có
- Nhắc nhở một lần hoặc hàng năm (dương, âm), đến giờ hiện thông báo Windows rồi tự ẩn.
- Widget nhắc nhở chỉ liệt kê nhắc nhở của ngày đang chọn.
- Đã có biểu tượng khay: chuột trái hiện tất cả widget; chuột phải có bật/tắt từng widget, Cài đặt, Tắt bấm xuyên, Hiện tất cả, Thoát. Windows 11 thường giấu biểu tượng mới vào mục `^` cạnh đồng hồ; ứng dụng không tự ghim ra được.

## 1. Danh sách hai mục
- **Hôm nay**: mọi lần hẹn rơi vào hôm nay, theo giờ; đã xong thì gạch ngang.
- **Sắp tới**: lần kế tiếp của mỗi lịch sau hôm nay, theo ngày rồi giờ, ghi rõ ngày dương và còn mấy ngày.
- Ngày đang chọn trên lịch vẫn dùng làm ngày của form thêm mới (ghi rõ trên form).
- Mỗi mục có trạng thái trống riêng; sang ngày mới danh sách tự cập nhật.

## 2. Báo trước giờ hẹn
Mỗi lịch chọn: đúng giờ (mặc định), trước 5, 10, 30 phút hoặc 1 giờ. Chỉ trong cùng ngày: báo trước không lùi qua 00:00.

## 3. Cửa sổ báo bắt buộc tắt
- Đến giờ: phủ mờ toàn bộ mọi màn hình, luôn trên cùng; giữa màn hình chính là tiêu đề, giờ, ngày âm, ghi chú.
- Hai nút: **Tắt** và **Nhắc lại sau 5 phút**. Enter không tự tắt trong 1 giây đầu để tránh bấm nhầm khi đang gõ.
- Hiệu ứng: viền thẻ nhấp nháy nhẹ vài nhịp; tắt hiệu ứng khi Windows bật giảm chuyển động. Phát âm báo hệ thống.
- Nhiều lịch đến cùng lúc: gom vào một cửa sổ, tắt từng mục hoặc tất cả.
- Đóng bằng Alt+F4 bị chặn; cửa sổ giành lại vị trí trên cùng nếu bị che.
- Cài đặt → Chung: "Bắt buộc tắt khi đến hẹn" (bật mặc định). Tắt thì dùng thông báo Windows như cũ.
- **Lối thoát an toàn**: nếu cửa sổ báo không tải được trong 5 giây thì tự đóng và chuyển sang thông báo Windows. Không để màn hình bị phủ mà không có nút tắt.
- **Giới hạn**: không chặn Ctrl+Alt+Del, Task Manager hay phím Windows; không cài hook bàn phím. Game toàn màn hình độc quyền có thể che mất cửa sổ báo.

## 4. Khay thao tác nhanh (chuột phải)
- Dòng "Hẹn kế tiếp: 14:00 Họp" (bấm để mở widget nhắc nhở); tooltip biểu tượng hiện cùng nội dung.
- "Thêm lịch hẹn…": hiện widget nhắc nhở, chọn hôm nay, con trỏ ở ô tiêu đề.
- "Hẹn hôm nay (N)": menu con liệt kê giờ và tiêu đề.
- Bật/tắt từng widget, "Hiện tất cả", "Ẩn tất cả".
- "Khởi động cùng Windows" (đánh dấu), "Cài đặt…", "Tắt bấm xuyên", "Thoát".

## Ngoài phạm vi
Đồng bộ Google/Outlook Calendar, lặp hàng tuần/tháng, âm báo tự chọn, khóa màn hình thật.

## Ticket
| # | Mục tiêu | File dự kiến | Test cần chứng minh | Nghiệm thu | Phụ thuộc |
|---|---|---|---|---|---|
| A1 | Danh sách Hôm nay / Sắp tới | `reminders.rs`, `commands.rs`, `src/reminder/*` | lần kế tiếp của lịch một lần, dương, âm; thứ tự | hai mục đúng, tự đổi khi qua ngày | Không |
| A2 | Báo trước giờ hẹn | `reminders.rs`, `worker.rs`, `src/reminder/*` | đến hạn đúng phút báo trước; không lùi qua ngày; dữ liệu cũ vẫn đọc được | chọn được và báo đúng | A1 |
| A3 | Cửa sổ báo bắt buộc tắt | `alarm.rs` (mới), `worker.rs`, `alarm.html`, `src/alarm/*`, `config.rs`, Cài đặt | hàng đợi, hoãn 5 phút, không báo trùng, tự lùi khi không tải được | phủ mọi màn hình, chỉ đóng bằng nút | A2 |
| A4 | Khay thao tác nhanh | `tray.rs`, `menu.rs`, `worker.rs` | nội dung menu theo danh sách hẹn | menu đúng và chạy | A1 |
| A5 | Nghiệm thu, bộ cài, tài liệu | tài liệu | toàn bộ test + chạy thật | ảnh chụp, bộ cài | A1-A4 |
