# 14: Cửa sổ báo và thông báo Windows

**Status:** done (12/12/2026)
**Blocked by:** 04 (Lõi nhận các quy tắc đang nằm trong vỏ Tauri); 12 (Nhắc nhở: thêm, sửa, xóa, hoàn thành)
**Blocks:** 20
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 51–56

## What to build (Goal)

Đến giờ, Cửa sổ báo phủ mọi màn hình với "Tắt", tắt tất cả, "Nhắc lại sau 5 phút"; tắt chế độ bắt buộc thì nhận thông báo Windows.

## Files changed (dự kiến)

- `crates/app/`: Cửa sổ báo, `tauri-winrt-notification`, luồng đếm giờ
- `crates/core/`: hàng đợi báo

## Required Tests

- Hàng đợi, nhắc lại, báo lại sau khi mở lại app, mốc lỡ chỉ báo bù một lần
- Cửa sổ không mở được thì chuyển sang thông báo Windows

## Expected Output

- [ ] Alt+F4 không đóng được; không che Task Manager
- [ ] Nhắc nhở đến thêm không bị Enter đang giữ tắt nhầm
- [ ] Thông báo dùng AUMID `vn.lunarwidget.desktop`; ghi rõ cần lối tắt Start Menu nào thì thông báo mới hiện
- [ ] Làm giao diện bằng Impeccable, theo `design-system/MASTER.md`, icon Lucide; đi được bằng Tab, Enter, phím cách, thấy viền focus; mọi điều khiển có nhãn và báo được trạng thái chọn.

## Resolution

Cửa sổ báo phủ mọi màn hình với Tắt/Tắt tất cả/Nhắc lại sau 5 phút; tắt chế độ bắt buộc thì gửi thông báo Windows; có test hàng đợi, báo lại, báo bù một lần.
