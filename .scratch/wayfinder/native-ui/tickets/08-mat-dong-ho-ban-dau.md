---
title: Mặt đồng hồ nào có trong bản đầu
label: wayfinder:grilling
status: closed
assignee: claude
blocked-by: ["05"]
---

## Question

Bản native đầu có những Mặt đồng hồ nào, và người đang chọn mặt chưa chuyển thì thấy gì?

## Resolution

Chốt với người dùng ngày 11/12/2026.

- Bản native đầu có 3 mặt: **Tối giản** (là mặt "Theo theme" của Đơn giản), **La Kinh**, **Pháp luân**.
- Người đang chọn mặt chưa chuyển (Thủy Mặc, Ngũ Hành, Bát Quái, Mandala, Con giáp) thấy Tối giản; giá trị trong `settings.json` giữ nguyên, không ghi đè.
- Cài đặt chỉ cho chọn mặt đã có. Cách xếp Bát Quái chuyển khi làm mặt Bát Quái.
- Pháp luân xưa mang màu theme Thiền; trong bản đầu nó là mặt chọn tay nên dùng bộ màu riêng trong `src/clock/tokens.ts`.
