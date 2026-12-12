# 09: Lớp hiển thị, ghim, khóa, Bấm xuyên, Độ đậm, menu chuột phải

**Status:** done (12/12/2026)
**Blocked by:** 08 (Kéo, đổi cỡ, nhớ vị trí, Hít mép, nhiều màn hình)
**Blocks:** 17
**Đặc tả:** [native-ui-spec.md](../../specs/native-ui-spec.md), user story 12–16, 20

## What to build (Goal)

Chọn gắn desktop, bình thường, trên cùng; ghim, khóa vị trí; Bấm xuyên (giữ Alt để thao tác); Độ đậm 10–100% và rõ lên khi di chuột; menu chuột phải.

## Files changed (dự kiến)

- `crates/app/`: một chỗ duy nhất đổi cờ cửa sổ, module `win32`, menu
- `crates/core/`: trạng thái chuột và Lớp hiển thị

## Required Tests

- Qua đối tượng trạng thái: cờ cửa sổ mong muốn đúng theo cài đặt, phím Alt, chuột vào và ra
- Mọi lần đổi cờ đều đặt lại Độ đậm sau cùng

## Expected Output

- [ ] Gắn desktop (ADR 0002, không dùng `set_always_on_bottom`) còn hiện khi nhấn Win+D và sau khi khởi động lại Explorer
- [ ] Độ đậm bằng cửa sổ layered, chữ vẫn đậm đều
- [ ] Ô nhập vẫn sao chép, dán được bằng chuột phải
- [ ] Làm giao diện bằng Impeccable, theo `design-system/MASTER.md`, icon Lucide; đi được bằng Tab, Enter, phím cách, thấy viền focus; mọi điều khiển có nhãn và báo được trạng thái chọn.

## Resolution

Lớp Desktop/Thường/Trên cùng, ghim, khóa vị trí, Bấm xuyên (giữ Alt), Độ đậm và menu chuột phải cho Tờ lịch
