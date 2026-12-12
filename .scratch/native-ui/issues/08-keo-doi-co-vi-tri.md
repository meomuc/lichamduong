# 08: Kéo, đổi cỡ, nhớ vị trí, Hít mép, nhiều màn hình

**Status:** done (12/12/2026)
**Blocked by:** 04 (Lõi nhận các quy tắc đang nằm trong vỏ Tauri); 05 (Tờ lịch native đầu tiên)
**Blocks:** 09
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 10, 11, 17, 19, 22

## What to build (Goal)

Đặt Widget đâu nằm đó; Hít mép; Kích thước 75–150%, Cỡ chữ 85–130%, Chiều cao theo nội dung; đúng cỡ và nét ở mọi mức phóng.

## Files changed (dự kiến)

- `crates/app/`: khung Widget dùng chung, xử lý DPI
- `crates/core/`: vị trí và Hít mép trong đối tượng trạng thái

## Required Tests

- Vị trí được ghi và đọc lại
- Hít mép với màn hình và Widget khác, tắt được, chỉnh được khoảng hút
- Vị trí ngoài màn hình được đưa về

## Expected Output

- [ ] Khung Widget dùng lại được cho ba Widget còn lại
- [ ] Kéo giữa hai màn hình khác mức phóng không lệch, không mờ
- [ ] Làm giao diện bằng Impeccable, theo `design-system/MASTER.md`, icon Lucide; đi được bằng Tab, Enter, phím cách, thấy viền focus; mọi điều khiển có nhãn và báo được trạng thái chọn.

## Resolution

Widget đặt đâu nằm đó, Hít mép, Kích thước/Cỡ chữ theo cài đặt, khung dùng lại cho ba widget còn lại.
