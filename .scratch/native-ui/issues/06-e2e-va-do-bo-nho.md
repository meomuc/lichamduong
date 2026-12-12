# 06: E2E smoke qua UI Automation và đo bộ nhớ

**Status:** done (12/12/2026)
**Blocked by:** 05 (Tờ lịch native đầu tiên)
**Blocks:** 20
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 69

## What to build (Goal)

Kiểm được file chạy native thật, có số đo bộ nhớ riêng và CPU lúc rảnh ngay từ Widget đầu tiên.

## Files changed (dự kiến)

- `tests/e2e/`
- `package.json`
- `AGENTS.md` (lệnh mới)

## Required Tests

- Kịch bản tìm theo nhãn và bấm qua UI Automation: mở Tờ lịch, lùi và tiến ngày, tính theo ngày hiện tại
- Script đo báo lỗi khi vượt 30MB

## Expected Output

- [ ] Smoke chạy được khi app đã cài đang mở, dùng dữ liệu riêng, không đụng khởi động cùng Windows
- [ ] Ghi số đo đầu tiên vào `docs/devlog.md`
- [ ] Các ticket giao diện sau bổ sung kịch bản của mình vào đây

## Resolution

Có E2E smoke qua UI Automation và script đo bộ nhớ/CPU cho bản native; số đo đầu 4,5 MB.
