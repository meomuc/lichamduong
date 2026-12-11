---
title: Gõ tiếng Việt và hiện chữ Hán trong Slint
label: wayfinder:prototype
status: closed
assignee: claude
blocked-by: []
---

## Question

Trong ô nhập của Slint vẽ phần mềm, gõ tiếng Việt bằng Unikey (hoặc bộ gõ người dùng đang dùng) có đúng không, dấu tiếng Việt và chữ Hán (gồm chữ dọc, ấn chương) hiện có đạt không, và bộ nhớ thành bao nhiêu? Người dùng tự gõ thử.

## Resolution

Đạt (11/12/2026, người dùng tự thử với UniKey).

- **Gõ:** cả ô một dòng, ô nhiều dòng và ô tự vẽ đều đúng, kể cả sửa giữa câu, gõ đè và dán.
- **Tiếng Việt:** dấu đạt ở mọi cỡ chữ, dùng phông hệ thống (Segoe UI Variable Text, Cambria).
- **Chữ Hán:** hiện đủ và đều. Slint không có chữ dọc, nên ấn hai chữ xếp mỗi chữ một `Text` trong `VerticalLayout`.
- **Phông Hán:** người dùng chọn khải thư. DFKai-SB chỉ là [phông tùy chọn của Windows](https://learn.microsoft.com/en-us/typography/fonts/windows_11_font_list), nên bản native đóng kèm một phông khải thư giấy phép mở đã cắt gọn. Chọn phông ở ticket 11.
- **Bộ nhớ:** dưới ngưỡng 30MB (số đo bên dưới, đo với phông hệ thống).

Prototype: `../prototype-04/`, chạy bằng `cargo run --release` trong thư mục đó (`-- --measure` chỉ mở 4 Widget). Đóng cửa sổ gõ thử để thoát.

Đo ngày 11/12/2026, sau 60 giây rảnh, `PrivateMemorySize64`:

- 4 Widget có chữ Việt và chữ Hán: 7,2MB (working set 37,7MB).
- Thêm cửa sổ gõ thử: 9,3MB (working set 38,2MB).

Máy này không có phông KaiTi, nên `--font-han` của bản web rơi xuống SimSun.
