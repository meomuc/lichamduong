---
title: Vẽ mặt đồng hồ khi không xoay được phần tử
label: wayfinder:prototype
status: closed
assignee: claude
blocked-by: []
---

## Question

Mặt La Kinh (vòng chữ xoay theo góc) vẽ cách nào cho đạt: dựng sẵn ảnh từ SVG (ví dụ `resvg`), vẽ bằng `Path`, hay cách khác? Chất lượng nhìn, bộ nhớ và CPU lúc rảnh của từng cách?

## Prototype

`../prototype-05/`, chạy bằng `cargo run --release` trong thư mục đó. Không tham số: ba cách cạnh nhau, Esc để thoát; `--fast`: thời gian nhanh 600 lần; `a` | `b` | `c`: chỉ một cách.

Đo ngày 11/12/2026, một đồng hồ La Kinh 300px logic ở 125%, kim giây 60 nhịp; rảnh 60 giây rồi đo CPU 60 giây, máy 32 luồng:

| Cách | Bộ nhớ riêng | CPU (một nhân) | Dựng lại mặt |
|---|---|---|---|
| A: `resvg` dựng ảnh | 6,1MB | 1,6% | 14ms |
| B: đường nét đổ vào 81 `Path` | 6,8MB | 13,4% | 4,8ms |
| C: `Path` + `Text` đứng thẳng | 5,8MB | 6,0% | 0,5ms |

A và B nhìn gần như bản web. B, C vẽ dải sáng của chi hiện tại bị thừa một vệt. C không xoay chữ nên khác thiết kế.

## Resolution

Chọn A (11/12/2026, người dùng xem ba cách cạnh nhau và đồng ý).

- **Mặt:** Rust sinh SVG, `resvg` dựng thành ảnh đúng cỡ điểm ảnh thật; chỉ dựng lại khi nội dung mặt đổi (La Kinh: mỗi phút).
- **Kim:** `Path` của Slint đè lên ảnh, góc tính trong Slint, khung chỉ rộng bằng cây kim.
- **Chữ số giờ:** `Text` của Slint.
- **Chưa kiểm:** đổi mức phóng khi kéo sang màn hình khác (phải dựng lại ảnh).
