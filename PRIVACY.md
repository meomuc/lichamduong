# Quyền riêng tư: Lịch Âm Dương

Ứng dụng không có tài khoản, không quảng cáo, không thu thập số liệu sử dụng và không gửi gì cho tác giả.

## Dữ liệu lưu trên máy bạn

| Nơi | Nội dung |
|---|---|
| `%APPDATA%\vn.lunarwidget.desktop\settings.json` | Cài đặt, vị trí widget, ngày sinh nếu bạn nhập |
| `%APPDATA%\vn.lunarwidget.desktop\reminders.json` | Lịch hẹn và ghi chú |
| `%APPDATA%\vn.lunarwidget.desktop\reminders.corrupt-*.json` | Bản giữ lại khi file lịch hẹn bị hỏng, vẫn chứa lịch hẹn và ghi chú |
| `%APPDATA%\vn.lunarwidget.desktop\cache\` | Nội dung xem ngày đã tải, để không tải lại |
| `%LOCALAPPDATA%\vn.lunarwidget.desktop\` | Dữ liệu của trình hiển thị WebView2 |

Các file này không được mã hóa: ai đọc được tài khoản Windows của bạn thì đọc được chúng.

## Dữ liệu gửi ra ngoài

Ứng dụng chỉ kết nối tới `xemngay.com`, qua HTTPS, để lấy nội dung ngày tốt xấu.

- Trang được yêu cầu cho biết ngày hoặc tháng bạn đang xem.
- Khi bạn dùng **Xem ngày theo tuổi**, **ngày sinh** bạn nhập được gửi kèm trong địa chỉ trang để xemngay.com lọc ngày.
- Như mọi trang web, xemngay.com thấy địa chỉ IP của bạn và tên ứng dụng kèm phiên bản.

Việc xemngay.com xử lý các thông tin đó theo chính sách của họ. Không muốn gửi ngày sinh thì đừng nhập.

Nếu Windows chưa có WebView2, bộ cài sẽ tải nó từ Microsoft.

## Xóa dữ liệu

- Nút **Xóa** cạnh ngày sinh trong Cài đặt xóa ngày sinh và kết quả đã tra theo tuổi.
- Khi gỡ cài đặt, chọn xóa dữ liệu ứng dụng, hoặc tự xóa hai thư mục `vn.lunarwidget.desktop` ở trên.
