# 02: Lõi nhận phong thủy, ngày lễ, nhắc nhở, cấu hình, đọc ghi file

**Status:** done (12/12/2026)
**Blocked by:** 01 (Bản chuẩn âm lịch, Cargo workspace, lõi giữ âm lịch)
**Blocks:** 03, 04, 05
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 70

## What to build (Goal)

Mọi nghiệp vụ không cần mạng nằm trong lõi, app Tauri chạy như cũ.

## Files changed (dự kiến)

- `crates/core/`
- `src-tauri/src/` (bỏ module đã chuyển, giữ lệnh IPC)
- Danh mục ngày lễ và module `observances` đã sang lõi ở ticket 01; ticket này chỉ còn phần logic ngày lễ nào còn ở app

## Required Tests

- Test phong thủy, ngày lễ, nhắc nhở, cấu hình, lưu file chuyển theo mã, giữ nguyên ý
- Đọc `settings.json`, `reminders.json` của 1.3.0 ra đúng dữ liệu; phần chuyển dữ liệu cũ đi theo lõi

## Expected Output

- [ ] Định dạng file dữ liệu không đổi
- [ ] `npm run check` và `npm run e2e` xanh
- [ ] Lõi không phụ thuộc Tauri, Slint, Win32

## Resolution

Chuyển sang `lunar-core`: `config`, `reminders`, `storage`, `state` (ngày đang chọn, `parse_date`), `fengshui`. Test chuyển theo mã (82 test lõi); thêm `tests/files_1_3_0.rs` đọc hai file mẫu theo định dạng 1.3.0. App Tauri re-export lại nên mọi `crate::…` giữ nguyên. `xemngay` (cần mạng) ở lại cho ticket 03. `check` và `e2e` xanh.
