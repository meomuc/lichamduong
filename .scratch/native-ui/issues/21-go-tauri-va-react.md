# 21: Xóa Tauri và React, đổi tên file chạy

**Status:** done (commit ba9517f)
**Blocked by:** 20 (Nghiệm thu bản native)
**Blocks:** Không
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 8

## What to build (Goal)

Repo chỉ còn lõi và app native, sẵn sàng phát hành.

## Files changed (dự kiến)

- Xóa `src-tauri/`, `src/`, file HTML, cấu hình Node không còn dùng
- `crates/app/` đổi file chạy về `lunar-widget.exe`
- `.githooks/pre-commit`, `AGENTS.md`, `CODING_STANDARDS.md`, `README.md`, `CHANGELOG.md`

## Required Tests

- `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` cả workspace
- E2E, đo bộ nhớ và nâng cấp đè chạy lại sau khi đổi tên

## Expected Output

- [ ] Không còn phụ thuộc Tauri, WebView2, React
- [ ] Tài liệu và lệnh khớp repo mới
- [ ] Hỏi người dùng trước khi build bản phát hành

## Resolution

Repo chỉ còn lõi và app native
