---
title: Theme Đơn giản trên Slint đạt đến đâu
label: wayfinder:prototype
status: closed
assignee: claude
blocked-by: ["01", "04"]
---

## Question

Dựng thử Widget lịch và tờ lịch theo `design-system/MASTER.md` (kèm icon Lucide, Sáng/Tối/Trong mờ, cỡ chữ, chiều cao theo nội dung). Người dùng có chấp nhận nhìn như vậy không, và cách tổ chức màu, chữ nào để thêm theme sau này không phải viết lại? Độ đậm cho cả Widget làm cách nào (`opacity` của Slint hay cửa sổ layered), và vẽ lại trên vùng bán trong suốt có bị dồn độ đục không?

## Resolution

Đạt (11/12/2026, người dùng xem prototype và đồng ý).

- Giao diện Đơn giản dựng bằng Slint được chấp nhận.
- Độ đậm cả Widget làm bằng cửa sổ layered của Windows, không dùng `opacity` của Slint.
- Theme là dữ liệu: màu, phông, thang chữ, đường ký hiệu do Rust đẩy vào `global Theme`; theme có tờ lịch riêng vẫn viết thêm tờ đó.

### Số liệu và giới hạn

Prototype: `../prototype-07/`, chạy bằng `cargo run --release` trong thư mục đó. Đóng cửa sổ điều khiển để thoát. Ngày âm lấy từ `lunar.rs` thật; ngày tốt và phong thủy là dữ liệu mẫu.

Đã thử trên máy này (màn hình 125%):

- Widget lịch (Tháng) và tờ lịch dựng được ở Sáng, Tối, Trong mờ, chữ 85/100/130%; chiều cao theo nội dung, thu gọn Phong thủy thì cửa sổ co lại.
- Độ đậm: cửa sổ layered (`WS_EX_LAYERED` + `LWA_ALPHA`) vẫn giữ trong suốt từng điểm ảnh và làm mờ cả khối như CSS. `opacity` của Slint nhân alpha từng phần tử nên chữ nhạt hẳn ở 50%.
- Không dồn độ đục: sau 154 lần vẽ lại trên nền 50% × 90%, điểm ảnh giống hệt bản không vẽ lại.
- Slint thiếu: `line-height` (đặt chiều cao từng dòng) và nét đứt (vòng hôm nay ghép từ 18 cung).
- Tổ chức theme: `global Theme` chứa struct màu, đường SVG ký hiệu, phông, thang chữ; Rust đẩy vào từng cửa sổ.
- Bộ nhớ riêng: khoảng 14MB (2 Widget và cửa sổ nền, đo sau vài giây).

Chưa thử: cửa sổ layered khi Widget gắn desktop (ADR 0002) và khi bấm xuyên; đi bằng bàn phím; chế độ Tuần, Năm.
