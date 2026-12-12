# Lịch Âm Dương

Widget lịch âm dương trên màn hình nền Windows. Miễn phí. Tác giả: **Anh Tiên Sinh**.

## Có gì

- **Lịch tổng quan**: tháng, tuần, năm; ngày âm, ngày lễ, tiết khí, ngày tốt và ngày nên tránh.
- **Tờ lịch**: can chi, giờ hoàng đạo, việc nên làm và nên tránh, xem ngày theo tuổi, tên ngày lễ và ngày kỷ niệm.
- **Nhắc nhở**: lặp hằng ngày, hằng tuần, hằng tháng, hằng năm (tháng và năm theo dương lịch hoặc âm lịch); báo đúng giờ, trước 10 phút, 30 phút, 1 giờ, 1 ngày, 2 ngày. Có tab ngày lễ truyền thống và ngày kỷ niệm sắp tới.
- **Đồng hồ**: kim trôi mượt, nhiều mặt phong thủy, canh giờ, quẻ dịch, pha trăng.
- **7 theme**: Đơn giản, Lịch Bloc Hoài Niệm, Thủy Mặc Trung Hoa, Đạo Giáo Trung Hoa, Mật Tông Tây Tạng, Âm Dương Bát Quái, Thiền. Mỗi theme có ít nhất hai chế độ màu và màu nhấn riêng.

## Cài đặt

Cần Windows 10 hoặc 11 bản 64-bit (đã kiểm trên Windows 11).

1. Chạy bộ cài `LichAmDuong_<phiên bản>_x64-setup.exe`. Cài đè lên bản cũ thì giữ nguyên dữ liệu và mục tự khởi động.
2. Bộ cài chưa được ký số nên Windows SmartScreen có thể cảnh báo. Nếu bạn lấy bộ cài từ chính tác giả, bấm **More info** rồi **Run anyway**.

## Dùng nhanh

- **Icon trăng khuyết ở khay hệ thống** (cạnh đồng hồ Windows, đôi khi nằm trong mũi tên `^`): bấm trái để hiện các widget, bấm phải để bật/tắt widget, đổi theme, thêm nhắc nhở, mở Cài đặt, thoát.
- **Bấm phải vào widget** để đổi theme, khóa vị trí hoặc ẩn.
- **Bấm xuyên qua widget**: bật ở menu khay; giữ **Alt** để thao tác tạm với widget.
- Muốn mở cùng Windows: bật "Khởi động cùng Windows" ở menu khay.

## Theme Đơn giản và tài nguyên máy

Theme Đơn giản chỉ mở Lịch tổng quan và Tờ lịch để tốn ít máy nhất. Hạn chế:

- Đồng hồ và Nhắc nhở được tắt khi chuyển sang theme này; bật lại trong Cài đặt hoặc menu khay.
- Muốn xem hay thêm nhắc nhở phải bật widget Nhắc nhở. Nhắc nhở đã đặt vẫn đổ chuông khi widget tắt.
- Widget đang tắt được đóng hẳn: bật lại mất khoảng nửa giây, nội dung đang gõ dở không được giữ.

## Lưu ý

- Danh sách ngày lễ đóng kèm ứng dụng; ngày nghỉ bù và nghỉ liền kề do Chính phủ công bố mỗi năm không được đánh dấu.
- Nội dung ngày tốt xấu lấy từ [xemngay.com](https://xemngay.com), cần mạng, chỉ để tham khảo. Âm lịch tính ngay trên máy theo thuật toán của Hồ Ngọc Đức.
- Nhắc nhở chỉ báo khi ứng dụng đang chạy.

## Ủng hộ

Nếu thấy hữu ích, mở **Giới thiệu** từ menu khay và chọn **Mời tác giả ly cà phê**.

## Giấy phép và quyền riêng tư

[LICENSE](LICENSE) · [PRIVACY.md](PRIVACY.md) · [Thư viện bên thứ ba](THIRD-PARTY-NOTICES.txt) · [Lịch sử thay đổi](CHANGELOG.md)

## Dành cho người phát triển

Rust thuần, giao diện Slint (bộ vẽ phần mềm), không WebView. Lệnh và quy ước ở [AGENTS.md](AGENTS.md).
