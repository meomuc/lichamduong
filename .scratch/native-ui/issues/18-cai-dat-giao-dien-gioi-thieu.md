# 18: Cài đặt: Giao diện, Giới thiệu, ngày sinh, theme và mặt chưa có

**Status:** done (12/12/2026)
**Blocked by:** 11 (Chi tiết ngày, Ngày tốt nhất, hợp tuổi trên Tờ lịch); 16 (La Kinh, Pháp luân, bảng thông tin, ngăn cài đặt nhanh); 17 (Cài đặt: Chung và Từng widget)
**Blocks:** 20
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 5–7, 24, 63–65

## What to build (Goal)

Chọn chế độ Sáng, Tối, Trong mờ, màu nhấn, Mặt đồng hồ; nhập ngày sinh; trang Giới thiệu. Theme và mặt chưa có hiện tạm mà không mất lựa chọn.

## Files changed (dự kiến)

- `crates/app/`: trang Giao diện, Giới thiệu (mã QR, `AboutSlint`)
- `crates/core/`: quy tắc theme và mặt chưa có

## Required Tests

- Theme chưa có: hiện Đơn giản, `appearance.skin` giữ nguyên, không tự tắt Đồng hồ và Nhắc nhở
- Mặt chưa có: hiện Tối giản, `clock.face` giữ nguyên
- Xóa ngày sinh thì dữ liệu đã lưu theo nó cũng mất

## Expected Output

- [ ] Không có chỗ chọn theme; không hiện cách xếp Bát Quái; chỉ liệt kê mặt đã có
- [ ] Ghi rõ ngày sinh được gửi tới xemngay.com
- [ ] Mục "Giới thiệu" ở khay mở đúng trang
- [ ] Làm giao diện bằng Impeccable, theo `design-system/MASTER.md`, icon Lucide; đi được bằng Tab, Enter, phím cách, thấy viền focus; mọi điều khiển có nhãn và báo được trạng thái chọn.

## Resolution

Cài đặt Giao diện, ngày sinh, Giới thiệu
