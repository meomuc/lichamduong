# 07: Khay, bật tắt Widget, một bản chạy, tự khởi động

**Status:** done (12/12/2026)
**Blocked by:** 04 (Lõi nhận các quy tắc đang nằm trong vỏ Tauri); 05 (Tờ lịch native đầu tiên)
**Blocks:** 17, 19
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 9, 21, 57–60

## What to build (Goal)

Điều khiển app từ icon khay: bật tắt Widget, hiện hoặc ẩn tất cả, Bấm xuyên, khởi động cùng Windows, Thoát; mở lần hai chỉ hiện lại Widget.

## Files changed (dự kiến)

- `crates/app/`: `SystemTrayIcon`, mutex, cửa sổ ẩn, `WM_COPYDATA`, registry `Run` và `StartupApproved\Run`, module `win32`
- `crates/core/`: tóm tắt khay và menu

## Required Tests

- Qua đối tượng trạng thái: menu và chú thích khay đúng theo nhắc nhở và Widget đang bật
- Bật tắt Widget được lưu

## Expected Output

- [ ] **Thử menu khay động của Slint trước tiên**; không làm được thì dừng và báo
- [ ] Widget đang tắt không tạo cửa sổ
- [ ] Bản thử không ghi đè giá trị `LichAmDuong` của app đã cài
- [ ] Mục menu mở cửa sổ chưa có (nhắc nhở, Cài đặt, Giới thiệu) được nối ở ticket 12, 17, 18
- [ ] Làm giao diện bằng Impeccable, theo `design-system/MASTER.md`, icon Lucide; đi được bằng Tab, Enter, phím cách, thấy viền focus; mọi điều khiển có nhãn và báo được trạng thái chọn.

## Resolution

Điều khiển từ icon khay: bật tắt Widget, hiện/ẩn tất cả, Bấm xuyên, khởi động cùng Windows, Thoát; mở lần hai chỉ hiện lại Widget.
