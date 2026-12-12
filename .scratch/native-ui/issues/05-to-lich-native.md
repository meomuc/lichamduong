# 05: Tờ lịch native đầu tiên

**Status:** done (12/12/2026)
**Blocked by:** 02 (Lõi nhận phong thủy, ngày lễ, nhắc nhở, cấu hình, đọc ghi file)
**Blocks:** 06, 07, 08, 10, 11, 12, 15
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 23, 32, 33, 71, 72

## What to build (Goal)

Chạy `lunar-native` thấy Widget Tờ lịch theme Đơn giản: ngày dương, âm, can chi, tên Ngày truyền thống và Ngày kỷ niệm, lùi và tiến từng ngày, không cần mạng.

## Files changed (dự kiến)

- `crates/app/` (mới): Slint 1.19, winit, bộ vẽ phần mềm
- `crates/core/`: đối tượng trạng thái (giờ, thư mục dữ liệu, tỉ lệ màn hình, hàm tải được truyền vào) và dữ liệu hiển thị Tờ lịch

## Required Tests

- Qua đối tượng trạng thái: đổi ngày trả đúng "đã đổi gì" và dữ liệu hiển thị
- Quy tắc tên ngắn, tên đầy đủ, "Nghỉ lễ" viết lại bằng Rust theo test web
- Tương phản WCAG AA của theme Đơn giản

## Expected Output

- [ ] Cửa sổ trong suốt, không hiện trên thanh tác vụ
- [ ] Màu, phông, thang chữ, ký hiệu do Rust đẩy vào `global Theme`
- [ ] Chạy cạnh app đã cài, dùng thư mục dữ liệu riêng
- [ ] Chụp màn hình so với bản web
- [ ] Làm giao diện bằng Impeccable, theo `design-system/MASTER.md`, icon Lucide; đi được bằng Tab, Enter, phím cách, thấy viền focus; mọi điều khiển có nhãn và báo được trạng thái chọn.

## Resolution

Chạy lunar-native thấy Tờ lịch Đơn giản: ngày dương, âm, can chi, ngày lễ, lùi/tiến từng ngày, không cần mạng, dữ liệu riêng.
