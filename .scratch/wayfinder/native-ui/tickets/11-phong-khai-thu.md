---
title: Phông khải thư nào đóng kèm, cắt gọn ra sao
label: wayfinder:research
status: closed
assignee: claude
blocked-by: []
---

## Question

Phông khải thư giấy phép mở nào được nhúng vào file chạy và phân phối kèm app, đủ mọi chữ Hán app dùng (gồm chữ phồn thể của 24 tiết khí)? Cắt gọn bằng công cụ nào, giấy phép có cho cắt gọn và có buộc đổi tên phông hay ghi công không, và nhúng vào Slint 1.19 vẽ phần mềm bằng cách nào?

## Resolution

Chi tiết: [research/11-phong-khai-thu.md](../research/11-phong-khai-thu.md).

TW-Kai theo OFL 1.1, cắt bằng HarfBuzz còn 85 chữ (82KB), nhúng bằng `import` của Slint và nạp cùng file cho `resvg`; kèm bản quyền, toàn văn OFL và dòng ghi nguồn. Đã thử hiện đúng ở cả hai đường.
