---
title: Độ đậm layered có chạy khi gắn desktop và bấm xuyên không
label: wayfinder:task
status: closed
assignee: claude
blocked-by: ["07"]
---

## Question

Cửa sổ layered (`WS_EX_LAYERED` + `LWA_ALPHA`, chọn ở ticket 07) có còn trong suốt từng điểm ảnh và đúng Độ đậm khi Widget gắn desktop theo ADR 0002 (kể cả sau Win+D, khởi động lại Explorer) và khi bật bấm xuyên không? Nếu không, đổi sang cách gì?

## Resolution

Đạt, có một điều kiện (11/12/2026).

- Đo trên prototype 07: Độ đậm layered giữ đúng (alpha 127, trong suốt từng điểm ảnh) khi chủ sở hữu là `Progman`, khi bật bấm xuyên, và khi cả hai; bấm xuyên đi qua được cửa sổ.
- Người dùng tự thử Win+D khi đã gắn desktop: đạt.
- **Điều kiện:** winit ghi đè toàn bộ `GWL_EXSTYLE` mỗi khi đổi một cờ cửa sổ. Đo được: bật rồi tắt bấm xuyên thì mất `WS_EX_LAYERED` và Độ đậm. App phải có một chỗ duy nhất đổi cờ cửa sổ và luôn đặt lại Độ đậm sau cùng; test lại sau mỗi lần nâng Slint/winit.
- Chưa thử: khởi động lại Explorer (gắn desktop dùng đúng cách của bản đang phát hành, ADR 0002).
