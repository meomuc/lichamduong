# 15: Đồng hồ mặt Tối giản, biết ngủ

**Status:** done (12/12/2026)
**Blocked by:** 04 (Lõi nhận các quy tắc đang nằm trong vỏ Tauri); 05 (Tờ lịch native đầu tiên)
**Blocks:** 16
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 45, 46, 49

## What to build (Goal)

Widget Đồng hồ kim mặt Tối giản, bật tắt kim giây, ngừng vẽ khi bị che hết hoặc bị ẩn.

## Files changed (dự kiến)

- `crates/app/`: `resvg` dựng mặt, kim là `Path`, kiểm bị che định kỳ
- `crates/core/`: trạng thái ngủ

## Required Tests

- Hình học kim và mặt
- Bị che hoặc ẩn thì không còn nhịp vẽ (ADR 0004)

## Expected Output

- [ ] Ảnh mặt chỉ dựng lại khi nội dung hoặc mức phóng đổi, đã thử đổi mức phóng
- [ ] Đo CPU và bộ nhớ bản native, ghi vào devlog
- [ ] Làm giao diện bằng Impeccable, theo `design-system/MASTER.md`, icon Lucide; đi được bằng Tab, Enter, phím cách, thấy viền focus; mọi điều khiển có nhãn và báo được trạng thái chọn.

## Resolution

Widget Đồng hồ kim mặt Tối giản với kim giây bật/tắt được, ngừng vẽ khi ẩn hoặc bị che hết.
