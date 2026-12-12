# 04: Lõi nhận các quy tắc đang nằm trong vỏ Tauri

**Status:** done (12/12/2026)
**Blocked by:** 02 (Lõi nhận phong thủy, ngày lễ, nhắc nhở, cấu hình, đọc ghi file)
**Blocks:** 07, 08, 14, 15
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 70

## What to build (Goal)

Đến giờ nhắc, hàng đợi Cửa sổ báo, tóm tắt khay, nội dung menu, trạng thái chuột và ngủ, Hít mép thành hàm của lõi.

## Files changed (dự kiến)

- `crates/core/`
- `src-tauri/src/` (alarm, worker, tray, menu, input, snap, behavior chỉ còn phần gọi Windows và Tauri)

## Required Tests

- Test hiện có của các phần này chạy ở lõi, giữ nguyên ý
- Giờ hiện tại được truyền vào, lõi không đọc đồng hồ máy

## Expected Output

- [ ] App Tauri báo hẹn, khay, Hít mép như cũ
- [ ] `npm run check` và `npm run e2e` xanh

## Resolution

Lõi nhận hàng đợi Cửa sổ báo, đến giờ nhắc, tóm tắt khay, hành động menu, trạng thái chuột/ngủ, bố trí cửa sổ, Hít mép; app Tauri chạy như cũ.
