# Widget Đồng hồ

Chỉ ghi phần khác `design-system/MASTER.md`.

## Hình khối

- Cửa sổ 316×316 (bằng bề ngang nhỏ nhất của Tờ lịch): mặt tròn 300px, lề trong suốt 8px. Bật "Thông tin phong thủy" hoặc mở cài đặt nhanh thì cửa sổ cao thêm. Không có thanh tiêu đề; kéo bằng mặt đồng hồ.
- Số giờ `HH:mm:ss` 26px, `tabular-nums lining-nums`, nằm dưới kim. Giờ là thứ dễ đọc nhất; phong thủy là lớp bổ trợ.
- Mỗi mặt một kiểu số (phông có sẵn của Windows): tối giản Segoe UI mảnh; Lịch Bloc Bahnschrift Condensed đậm; Thủy Mặc Palatino Linotype; Ngũ Hành Constantia đậm; Bát Quái Cambria đậm; La Kinh Bahnschrift; Mandala Sylfaen (chỉ chữ số); Con giáp Georgia; Pháp luân Segoe UI Variable Display.

## Màu

- Mặt mặc định "Theo theme" lấy màu của theme, theo cả chế độ và màu nhấn: Đơn giản → tối giản; Lịch Bloc → vành màu dải, dải "GIỜ …"; Thủy Mặc → vòng mực, triện son; Đạo Giáo → Bát Quái; Mật Tông → Mandala; Âm Dương → Con giáp; Thiền → Pháp luân.
- Bảy mặt chọn tay có bộ màu riêng ở `src/clock/tokens.ts` (`dial`, `rim`, `ink`, `muted`, `accent`, `second`, `line`, `sealInk`), không đổi theo theme. Mặt Ngũ Hành có 5 bộ theo hành của giờ.
- Chữ đạt 4.5:1, kim giây đạt 3:1 (`tokens.test.ts`).

## Chuyển động (ngoại lệ so với MASTER)

- Kim giây trôi 60 nhịp mỗi giây trên lớp chỉ rộng bằng cây kim; kim giờ và phút đặt góc theo nửa độ, không chạy hoạt ảnh (ADR 0004).
- Đồng hồ bị tắt hoặc bị cửa sổ đang làm việc che hết thì dừng mọi chuyển động.
- Không thêm hoạt ảnh phủ rộng: app vẽ bằng CPU.
- Mặt Pháp luân: vành tám nan nằm ở lớp riêng, nhích 3° mỗi giây (một vòng 120 giây), không chạy hoạt ảnh liên tục; đứng yên khi tắt kim giây, khi đồng hồ ngủ hoặc khi máy giảm chuyển động.
- Đổi màu 600ms `cubic-bezier(0.25, 1, 0.5, 1)`.
- Máy bật "giảm chuyển động": kim giây nhảy từng giây, không chuyển màu.

## Nút cài đặt nhanh (ngoại lệ)

- Nút bánh răng chỉ hiện khi rê chuột hoặc focus bàn phím; ngăn cài đặt nằm dưới mặt đồng hồ, không che đồng hồ; `Esc` để đóng.

## Chữ nhỏ (ngoại lệ)

- Mặt La Kinh: tên tiết khí chưa tới dùng 8.5px, mờ, chỉ để trang trí; tiết khí hiện tại có ở bảng thông tin cỡ 11px.
