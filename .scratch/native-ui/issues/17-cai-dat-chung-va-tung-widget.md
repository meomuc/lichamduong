# 17: Cài đặt: Chung và Từng widget

**Status:** done (12/12/2026)
**Blocked by:** 07 (Khay, bật tắt Widget, một bản chạy, tự khởi động); 09 (Lớp hiển thị, ghim, khóa, Bấm xuyên, Độ đậm, menu chuột phải)
**Blocks:** 18
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 18, 61, 62

## What to build (Goal)

Cửa sổ Cài đặt chỉnh được mọi mục Chung và Từng widget, gồm màu chữ, màu nền; mở file cấu hình và Nạp lại.

## Files changed (dự kiến)

- `crates/app/`: cửa sổ Cài đặt, hộp chọn màu Windows trong `win32`
- `crates/core/`: bản vá JSON, `sanitize`

## Required Tests

- Mỗi thay đổi đi qua đọc lại file, trộn, `sanitize`, ghi
- Phần sửa tay không bị ghi đè
- Màu khó đọc được tự chỉnh đậm nhạt

## Expected Output

- [ ] Thay đổi thấy ngay trên Widget
- [ ] Có ô mã `#rrggbb` và màu gợi ý
- [ ] Mục "Cài đặt" ở khay và menu chuột phải mở cửa sổ này
- [ ] Đóng cửa sổ thì giải phóng
- [ ] Làm giao diện bằng Impeccable, theo `design-system/MASTER.md`, icon Lucide; đi được bằng Tab, Enter, phím cách, thấy viền focus; mọi điều khiển có nhãn và báo được trạng thái chọn.

## Resolution

Cửa sổ Cài đặt Chung và Từng widget
