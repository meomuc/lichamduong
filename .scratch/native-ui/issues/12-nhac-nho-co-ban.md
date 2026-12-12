# 12: Nhắc nhở: thêm, sửa, xóa, hoàn thành

**Status:** done (12/12/2026)
**Blocked by:** 05 (Tờ lịch native đầu tiên)
**Blocks:** 13, 14
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 25, 39, 40, 43

## What to build (Goal)

Widget Nhắc nhở với danh sách "Hôm nay" và "Sắp tới"; thêm, sửa, xóa có xác nhận, đánh dấu hoàn thành.

## Files changed (dự kiến)

- `crates/app/`: Widget Nhắc nhở, biểu mẫu
- `crates/core/`: kiểm tra đầu vào, danh sách hiển thị

## Required Tests

- Thêm, sửa, xóa, hoàn thành theo Lần xảy ra, ghi đúng định dạng hiện có
- Kiểm tra biểu mẫu viết lại bằng Rust theo test web

## Expected Output

- [ ] Gõ UniKey đúng, kể cả sửa giữa câu và dán
- [ ] Trạng thái trống và lỗi lưu file hiện rõ
- [ ] Mục "thêm nhắc nhở" ở khay nối vào biểu mẫu nếu ticket 07 đã xong
- [ ] Làm giao diện bằng Impeccable, theo `design-system/MASTER.md`, icon Lucide; đi được bằng Tab, Enter, phím cách, thấy viền focus; mọi điều khiển có nhãn và báo được trạng thái chọn.

## Resolution

Widget Nhắc nhở thêm, sửa, xóa có xác nhận, đánh dấu hoàn thành, danh sách Hôm nay và Sắp tới
