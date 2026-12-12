# 20: Nghiệm thu bản native

**Status:** done (người dùng xác nhận nghiệm thu 12/12/2026)
**Blocked by:** 06 (E2E smoke qua UI Automation và đo bộ nhớ); 10 (Lịch tổng quan và Ngày đang chọn); 11 (Chi tiết ngày, Ngày tốt nhất, hợp tuổi trên Tờ lịch); 13 (Nhắc nhở: Kiểu lặp, Báo trước, tab ngày lễ); 14 (Cửa sổ báo và thông báo Windows); 18 (Cài đặt: Giao diện, Giới thiệu, ngày sinh, theme và mặt chưa có); 19 (Bộ cài NSIS và nâng cấp đè 1.3.0)
**Blocks:** 21
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 25, 66–69

## What to build (Goal)

Bản native đủ chức năng, dưới 30MB, đã được người dùng kiểm tay.

## Files changed (dự kiến)

- `tests/e2e/`
- `docs/devlog.md`, `MASTER_PLAN.md`
- Mã được sửa theo lỗi tìm ra

## Required Tests

- Smoke e2e và script đo cho bản native
- Kiểm tay: nâng cấp từ 1.3.0, UniKey, Narrator, Win+D, khởi động lại Explorer, hai màn hình khác mức phóng

## Expected Output

- [ ] Bộ nhớ riêng dưới 30MB: bốn Widget, rảnh một phút, không mở Cài đặt hay Cửa sổ báo
- [ ] Từng user story của đặc tả được đánh dấu đạt hoặc không đạt
- [ ] Người dùng xác nhận nghiệm thu

## Resolution

Bảng nghiệm thu và thử bộ cài

## Resolution

Ticket 20 đóng
