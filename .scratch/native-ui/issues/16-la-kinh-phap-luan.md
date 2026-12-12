# 16: La Kinh, Pháp luân, bảng thông tin, ngăn cài đặt nhanh

**Status:** done (12/12/2026)
**Blocked by:** 15 (Đồng hồ mặt Tối giản, biết ngủ)
**Blocks:** 18
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 47, 48, 50

## What to build (Goal)

Đủ ba Mặt đồng hồ, bảng thông tin phong thủy, ngăn cài đặt nhanh đóng bằng Esc.

## Files changed (dự kiến)

- `crates/app/`: mặt La Kinh, Pháp luân, phông TW-Kai cắt gọn kèm giấy phép OFL
- `crates/core/`: thông tin canh giờ, ngũ hành, quẻ, pha trăng
- `scripts/third-party-notices.mjs`, `THIRD-PARTY-NOTICES.txt`

## Required Tests

- Thông tin phong thủy theo giờ truyền vào
- Mọi chữ Hán app dùng đều có trong phông đã cắt
- Giảm chuyển động của Windows thì Pháp luân đứng yên

## Expected Output

- [ ] Chữ Hán hiện đúng cả trong Slint và `resvg`
- [ ] Có bản quyền, toàn văn OFL, dòng ghi nguồn
- [ ] Làm giao diện bằng Impeccable, theo `design-system/MASTER.md`, icon Lucide; đi được bằng Tab, Enter, phím cách, thấy viền focus; mọi điều khiển có nhãn và báo được trạng thái chọn.

## Resolution

Đủ ba Mặt đồng hồ, bảng thông tin phong thủy, ngăn cài đặt nhanh đóng bằng Esc; phông TW-Kai kèm OFL.
