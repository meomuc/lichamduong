---
title: Kiểm thử thay cho test web
label: wayfinder:grilling
status: closed
assignee: claude
blocked-by: ["06", "07"]
---

## Question

Cái gì thay cho vitest, e2e qua WebView2, `npm run check`, `npm run measure` và hook `pre-commit`? Đối chiếu âm lịch trước và sau khi tách lõi bằng bản chuẩn nào (đề xuất: kết quả mọi ngày 1900–2199)?

## Resolution

Chốt với người dùng ngày 11/12/2026.

- **Test:** `cargo test` cho cả workspace. Quy tắc nghiệp vụ chuyển từ TypeScript sang lõi thì test viết lại bằng Rust. Test tương phản màu và hình học mặt đồng hồ viết lại ở crate app. Test Rust trong `src-tauri` đi theo mã sang lõi.
- **Âm lịch:** trước khi tách lõi, ghi bản chuẩn cho mọi ngày 1900–2199 từ `lunar.rs` hiện tại; test so sau khi tách.
- **E2E:** bộ smoke nhỏ điều khiển file chạy thật qua Windows UI Automation (thử được ở prototype 07: tìm nút theo nhãn, bấm ô ngày), dùng dữ liệu riêng để chạy được khi app đã cài đang mở.
- **Đo:** thay `npm run measure` bằng script đo bộ nhớ riêng và CPU lúc rảnh; vượt 30MB (theo điều kiện trong bản đồ) là lỗi.
- **Cổng chất lượng:** hook `pre-commit` chạy `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`. Trong lúc còn Tauri và React, `npm run check` vẫn chạy kèm.
- Không dùng bộ thử component nội bộ của Slint.
