# 19: Bộ cài NSIS và nâng cấp đè 1.3.0

**Status:** done (12/12/2026)
**Blocked by:** 07 (Khay, bật tắt Widget, một bản chạy, tự khởi động)
**Blocks:** 20
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 1–4, 8

## What to build (Goal)

Chạy bộ cài mới đè lên 1.3.0: bản native thay đúng chỗ, còn dữ liệu và mục tự khởi động.

## Files changed (dự kiến)

- File NSIS viết tay trong repo, script build
- `THIRD-PARTY-NOTICES.txt`

## Required Tests

- Thử nâng cấp thật cả hai lựa chọn ở trang cài lại
- Cài lại 1.3.0 vẫn đọc được dữ liệu

## Expected Output

- [ ] Giữ `productName` `LichAmDuong`, `identifier` `vn.lunarwidget.desktop`, cài theo người dùng, tên file chạy
- [ ] Lối tắt Start Menu mang AUMID (kiểm bộ cài hiện tại có đặt không)
- [ ] File chạy cũ được dọn, dữ liệu để nguyên
- [ ] Chọn và ghi lại bản `makensis`
- [ ] **Hỏi người dùng trước khi build bộ cài hay tăng phiên bản**

## Resolution

Viết script bộ cài
