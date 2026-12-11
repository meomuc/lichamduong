# 0003. Cách tính và cách vẽ widget Đồng hồ

Trạng thái: đã duyệt (11/12/2026).

## Bối cảnh

Đồng hồ cần quẻ Kinh Dịch, Ngũ Hành, giờ Hoàng Đạo đổi theo thời gian thực, và kim trôi liên tục trên cửa sổ trong suốt. Cách gán quẻ cho một thời điểm không có chuẩn chung.

## Quyết định

- Rust tính toàn bộ (`src-tauri/src/fengshui`), offline; giao diện chỉ vẽ và hỏi lại ở mốc đổi canh giờ hoặc đổi ngày.
- Quẻ lập theo Mai Hoa Dịch Số từ thời gian âm lịch; số quái Tiên Thiên. 64 câu luận do dự án tự soạn.
- Hành của giờ lấy theo địa chi, hành của ngày lấy theo nạp âm.
- Từ 23:00, Can và Hoàng/Hắc Đạo của giờ Tý tính theo ngày hôm sau; ngày và quẻ vẫn theo ngày hiện tại.
- Mỗi kim là một lớp SVG xoay bằng Web Animations API, đặt lại pha theo giờ máy mỗi phút.
- Mặt đồng hồ có bộ màu riêng, không theo theme chung.

## Hệ quả

- Người theo trường phái khác có thể thấy quẻ khác; bảng thông tin ghi rõ phương pháp trong chú thích.
- Thứ tự quái và cách đánh số tồn tại ở cả Rust (`hexagram.rs`) và TypeScript (`geometry.ts`); sửa một bên phải sửa bên kia.
- Đo trên bản debug: đồng hồ hiện hay ẩn chênh khoảng 1% một lõi CPU. Chưa đo GPU.
