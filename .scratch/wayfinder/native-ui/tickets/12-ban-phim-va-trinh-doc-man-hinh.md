---
title: Bàn phím và trình đọc màn hình đạt tới đâu
label: wayfinder:prototype
status: closed
assignee: claude
blocked-by: ["07"]
---

## Question

Trên Widget Slint không viền: đi bằng Tab, Enter, phím cách, vòng focus, và Narrator đọc nhãn qua `accessible-*` đạt được tới đâu so với bản web? Mức nào là bắt buộc cho bản native đầu? Người dùng tự thử. Bắt đầu từ `../prototype-07/` (nút và ô ngày đã có `FocusScope` và `accessible-label`).

## Resolution

Chốt với người dùng ngày 11/12/2026, sau khi họ tự thử prototype 07: đạt.

Bắt buộc cho bản native đầu, ngang bản web: đi bằng Tab, bấm bằng Enter và phím cách, viền focus thấy được, mọi điều khiển có nhãn cho trình đọc màn hình, báo được trạng thái đang chọn / đang bật, Esc đóng ngăn cài đặt nhanh.

Đo bằng UI Automation: nút có tên và nhận focus, bấm ô ngày đổi được Tờ lịch.

Việc cho đặc tả: chữ nằm trong nút đang lộ thêm một lần trong cây trợ năng (đặt `accessible-role: none` cho `Text` con); trạng thái chọn dùng `accessible-checkable`/`accessible-checked`; thông báo đổi tháng dùng vùng live mà bộ nối AccessKit của Slint 1.19 có hỗ trợ (chưa thử).
