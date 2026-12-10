# Chuẩn review

Phần máy kiểm được nằm ở `npm run check` (build, test, fmt, clippy, `src/standards.test.ts`). Ở đây chỉ có những điều người review phải tự xét.

## Trang cào về (`src-tauri/src/xemngay/`)

- Mỗi câu chữ mà test hoặc mã so khớp phải chép từ trang thật (fixture hoặc phản hồi đã lấy), kể cả trường hợp rỗng và chữ hoa/thường. Chưa thấy trang viết thế nào thì lấy mẫu trước.

## Dữ liệu riêng của người dùng

- Ngày sinh và dữ liệu tương tự: thông báo lỗi, log và tên file không chứa chúng; xóa hoặc đổi thì bản lưu cũ cũng mất.
- Test, fixture và kịch bản dùng giá trị giả.

## Giao diện

- Ngày người dùng nhập và đọc theo thứ tự ngày/tháng/năm.
- Thay đổi nhìn thấy được thì xem ảnh chụp từ app thật trước khi báo xong.

## Kiểm trên app thật (`tests/e2e/`)

- Kịch bản tính theo ngày hiện tại, chạy được ở mọi tháng.
- Công tắc "Khởi động cùng Windows" ghi vào registry dùng chung với app đã cài: kịch bản để yên nó.
