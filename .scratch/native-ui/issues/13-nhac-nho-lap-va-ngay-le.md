# 13: Nhắc nhở: Kiểu lặp, Báo trước, tab ngày lễ

**Status:** done (12/12/2026)
**Blocked by:** 12 (Nhắc nhở: thêm, sửa, xóa, hoàn thành)
**Blocks:** 20
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 41, 42, 44

## What to build (Goal)

Chọn mọi Kiểu lặp theo dương hoặc âm lịch, nhiều mức Báo trước; tab Cá nhân, Truyền thống, Kỷ niệm.

## Files changed (dự kiến)

- `crates/app/`: Widget Nhắc nhở
- `crates/core/`: danh sách ngày lễ, tab trong `ui-state.json`

## Required Tests

- Mỗi Kiểu lặp cho đúng lần kế tiếp qua đối tượng trạng thái
- Tab theo công tắc cài đặt, xem thêm và thu gọn, bấm ngày lễ thì chọn ngày

## Expected Output

- [ ] Widget Nhắc nhở đủ chức năng như bản web
- [ ] Làm giao diện bằng Impeccable, theo `design-system/MASTER.md`, icon Lucide; đi được bằng Tab, Enter, phím cách, thấy viền focus; mọi điều khiển có nhãn và báo được trạng thái chọn.

## Resolution

Widget Nhắc nhở đủ chức năng như bản web: lặp dương/âm, nhiều mức báo trước, tab Cá nhân/Truyền thống/Kỷ niệm
