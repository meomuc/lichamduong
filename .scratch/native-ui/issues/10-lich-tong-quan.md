# 10: Lịch tổng quan và Ngày đang chọn

**Status:** done (12/12/2026)
**Blocked by:** 03 (Lõi tải và đọc xemngay.com bằng ureq); 05 (Tờ lịch native đầu tiên)
**Blocks:** 20
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 25–31, 68

## What to build (Goal)

Widget xem Tuần, Tháng, Năm với ngày âm dương, mùng 1, rằm, tiết khí, nghỉ lễ, Ngày tốt và xấu; bấm một ngày thì Widget khác đổi theo.

## Files changed (dự kiến)

- `crates/app/`: Widget Lịch tổng quan
- `crates/core/`: lưới lịch, ký hiệu, tải Ngày tốt ở luồng nền, `revision`

## Required Tests

- Lưới tuần, tháng, năm và giới hạn khoảng ngày
- Ngày đang chọn đổi thì Tờ lịch đổi
- Kết quả mạng đến muộn bị bỏ

## Expected Output

- [ ] Ký hiệu khác nhau về hình, có chú giải
- [ ] Đủ trạng thái đang tải, lỗi có nút thử lại
- [ ] Trình đọc màn hình được báo khi đổi tháng (thử vùng live sớm, không được thì báo)
- [ ] Làm giao diện bằng Impeccable, theo `design-system/MASTER.md`, icon Lucide; đi được bằng Tab, Enter, phím cách, thấy viền focus; mọi điều khiển có nhãn và báo được trạng thái chọn.

## Resolution

Widget Lịch tổng quan: Tuần/Tháng/Năm, ngày âm, mùng 1, rằm, ngày lễ, Ngày tốt/xấu, bấm ngày thì Tờ lịch đổi theo
