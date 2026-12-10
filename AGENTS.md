# Widget Lịch Âm Dương

Tauri v2 (Rust) + React + TypeScript + Tailwind v4. Chỉ nhắm Windows.

## Lệnh

| Việc | Lệnh |
|---|---|
| Chạy dev | `npm run tauri dev` |
| Test frontend / build | `npm test` / `npm run build` |
| Test, lint Rust (trong `src-tauri/`) | `cargo test --lib`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt` |
| Test với trang thật (cần mạng) | `cargo test --lib -- --ignored` |
| Đóng gói bộ cài | `npm run tauri build` |

## Quy ước

- Chỉ Rust truy cập mạng và file. Frontend gọi qua lệnh IPC trong `src-tauri/src/commands.rs`, `windows.rs`.
- Đầu vào từ webview được kiểm tra ở Rust. HTML cào về chỉ lấy text, không chèn vào DOM.
- Giao diện theo `design-system/MASTER.md`. Thuật ngữ theo `GLOSSARY.md`, quyết định ở `docs/adr/`.
- `xemngay.com` đổi cấu trúc thì sửa `src-tauri/src/xemngay/parser.rs` và cập nhật fixture trong `src-tauri/tests/fixtures/`.
