# 11: Chi tiết ngày, Ngày tốt nhất, hợp tuổi trên Tờ lịch

**Status:** done (12/12/2026)
**Blocked by:** 03 (Lõi tải và đọc xemngay.com bằng ureq); 05 (Tờ lịch native đầu tiên)
**Blocks:** 18, 20
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 25, 34–38

## What to build (Goal)

Tờ lịch có Chi tiết ngày, nút làm mới, mục Phong thủy và Ngày tốt nhất thu gọn được, thông tin theo ngày sinh đã nhập.

## Files changed (dự kiến)

- `crates/app/`: Tờ lịch
- `crates/core/`: dữ liệu hiển thị, cache, `ui-state.json`

## Required Tests

- Mất mạng: dùng dữ liệu đã lưu hoặc báo lỗi, lịch âm vẫn đúng
- Trạng thái gập mở được nhớ trong `ui-state.json`
- Ngày xung tuổi và ngày tốt hợp tuổi khi có ngày sinh

## Expected Output

- [ ] Đủ trạng thái đang tải, trống, lỗi
- [ ] Bấm một Ngày tốt nhất thì chọn ngày đó
- [ ] HTML cào về chỉ lấy text
- [ ] Làm giao diện bằng Impeccable, theo `design-system/MASTER.md`, icon Lucide; đi được bằng Tab, Enter, phím cách, thấy viền focus; mọi điều khiển có nhãn và báo được trạng thái chọn.

## Resolution

Tờ lịch có Phong thủy (Chi tiết ngày), nút làm mới, Ngày tốt nhất, Xem ngày theo tuổi; gập mở được nhớ
