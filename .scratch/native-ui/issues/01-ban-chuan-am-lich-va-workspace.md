# 01: Bản chuẩn âm lịch, Cargo workspace, lõi giữ âm lịch

**Status:** done (12/12/2026)
**Blocked by:** Không (làm được ngay)
**Blocks:** 02
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 70

## What to build (Goal)

Repo thành Cargo workspace, âm lịch nằm trong `lunar-core` và app Tauri dùng ngay; người dùng không thấy khác gì.

## Files changed (dự kiến)

- `Cargo.toml` gốc (workspace, profile release), `Cargo.lock`
- `crates/core/` (mới)
- `src-tauri/` (dùng lõi)
- `package.json`, `.gitignore`, `scripts/third-party-notices.mjs`, `tests/e2e/` nếu trỏ `target/` cũ

## Required Tests

- Ghi bản chuẩn mọi ngày 1900–2199 từ mã **trước khi** di chuyển; test so lõi với bản chuẩn
- Test âm lịch đang có chạy trong lõi

## Expected Output

- [ ] Mọi ngày 1900–2199 khớp bản chuẩn
- [ ] `npm run check` và `npm run e2e` xanh; hook `pre-commit` kiểm cả workspace
- [ ] File chạy Tauri build ra từ `target/` ở gốc, vẫn tên `lunar-widget.exe`

## Resolution

- `lunar-core` giữ cả `lunar` và `observances` cùng danh mục `holidays.json`, vì `DayInfo` chứa ngày lễ nên hai module gọi lẫn nhau. App Tauri `pub use` lại hai module nên các lời gọi `crate::lunar::…` giữ nguyên.
- Bản chuẩn: `crates/core/tests/golden/lunar-1900-2199.txt`, mỗi năm một mã băm FNV-1a của mọi trường âm lịch trong `day_info` (không gồm ngày lễ). Ghi từ mã cũ trước khi di chuyển.
- **Lỗi có sẵn:** `solar_to_lunar` trả ngày âm 0 cho 7/5/2054 và 9/4/2062, nên `lunar_to_solar` không khứ hồi được hai ngày này. Bản chuẩn giữ nguyên giá trị đó; test khứ hồi loại riêng hai ngày (hằng `KNOWN_DAY_ZERO`). Cần sửa thuật toán ở ticket riêng.
- `npm run check` (fmt, clippy, test cả workspace, vitest, build) và `npm run e2e` xanh.
