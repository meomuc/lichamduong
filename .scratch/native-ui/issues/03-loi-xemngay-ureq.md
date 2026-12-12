# 03: Lõi tải và đọc xemngay.com bằng ureq

**Status:** done (12/12/2026)
**Blocked by:** 02 (Lõi nhận phong thủy, ngày lễ, nhắc nhở, cấu hình, đọc ghi file)
**Blocks:** 10, 11
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 70

## What to build (Goal)

Việc tải và đọc trang nằm trong lõi dưới dạng hàm đồng bộ dùng `ureq` 3; app Tauri gọi qua `spawn_blocking`.

## Files changed (dự kiến)

- `crates/core/`
- `src-tauri/src/` (lệnh gọi lõi, bỏ `reqwest`)
- `src-tauri/tests/fixtures/` chuyển sang lõi
- `AGENTS.md` (đường dẫn parser và fixture)

## Required Tests

- Parser chạy với fixture hiện có
- Chuyển hướng sang trang khác bị từ chối; phản hồi quá cỡ bị từ chối
- Test trang thật vẫn `#[ignore]`

## Expected Output

- [ ] App Tauri tải được chi tiết ngày, Ngày tốt, tuổi như trước
- [ ] `cargo test --lib -- --ignored` xanh khi có mạng
- [ ] Nếu `ureq` không làm được chính sách chuyển hướng hay giới hạn kích thước: dừng và báo

## Resolution

Lõi tải và đọc xemngay.com bằng ureq; chuyển hướng ra ngoài và trang quá cỡ bị từ chối; app Tauri chạy như cũ.
