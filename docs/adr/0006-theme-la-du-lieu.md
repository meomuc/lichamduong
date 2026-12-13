# 0006: Theme là dữ liệu; Cài đặt theo Đình Làng

Ngày: 12/12/2026, sửa 13/12/2026. Trạng thái: chấp nhận.

## Bối cảnh
Bốn Widget có ba theme dùng chung `parts.slint` với Cài đặt. Đợt đầu Cài đặt giữ theme Đơn giản; sau khi có Đình Làng, người dùng yêu cầu Cài đặt theo kiểu đó và chọn theme ngay trong Cài đặt.

## Quyết định
- Khác biệt giữa các theme đi qua dữ liệu của `Theme` (`theme.slint`): bảng màu, ký hiệu, phông serif, bo góc, hoa văn `art`, cờ `flat` và `ornaments`. Giá trị mặc định là Đơn giản.
- `push_theme` áp theme đã chọn cho cửa sổ Widget. Cài đặt (khóa `SETTINGS_THEME`) luôn nhận Đình Làng với màu nhấn Đình Làng đang nhớ, sáng hay tối theo theme đang chọn (Trong mờ hiện như sáng). Cửa sổ báo luôn nhận Đơn giản.
- Chọn theme, chế độ màu và màu nhấn ở Cài đặt, trang Giao diện; menu khay vẫn đổi được theme và chế độ tối. Mỗi theme nhớ lựa chọn riêng (`Config::look_of`).

## Hệ quả
- Thành phần dùng chung phải giữ hành vi cũ khi cờ theme tắt.
- Theme mới cần thêm màu nhấn gợi ý trong `settings_view.rs` và mô tả thẻ trong `app/settings.rs`.
- Đổi sang Đơn giản vẫn tắt Đồng hồ và Nhắc nhở (quy tắc trong `config.rs`), Cài đặt ghi rõ điều này.
