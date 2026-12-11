# Widget Đồng hồ

Chỉ ghi phần khác `design-system/MASTER.md`.

## Hình khối

- Cửa sổ 336×480: mặt tròn 320px, bảng thông tin bên dưới, lề trong suốt 8px. Không có thanh tiêu đề; kéo bằng mặt đồng hồ.
- Số giờ `HH:mm:ss` 26px, `tabular-nums`, nằm dưới kim. Giờ là thứ dễ đọc nhất; phong thủy là lớp bổ trợ.

## Màu

- Mỗi mặt có bộ riêng ở `src/clock/tokens.ts` (`dial`, `rim`, `ink`, `muted`, `accent`, `second`, `line`, `sealInk`), không theo theme chung. Mặt Ngũ Hành có 5 bộ theo hành của giờ.
- Chữ đạt 4.5:1, kim giây đạt 3:1 (`tokens.test.ts`).

## Chuyển động (ngoại lệ so với MASTER)

- Kim trôi liên tục, mỗi kim một lớp riêng, chỉ xoay `transform`.
- Đổi màu 600ms `cubic-bezier(0.25, 1, 0.5, 1)`.
- Máy bật "giảm chuyển động": kim giây nhảy từng giây, không chuyển màu.

## Nút cài đặt nhanh (ngoại lệ)

- Nút bánh răng chỉ hiện khi rê chuột hoặc focus bàn phím; ngăn cài đặt thay chỗ bảng thông tin, không che đồng hồ; `Esc` để đóng.

## Chữ nhỏ (ngoại lệ)

- Mặt La Kinh: tên tiết khí chưa tới dùng 8.5px, mờ, chỉ để trang trí; tiết khí hiện tại có ở bảng thông tin cỡ 11px.
