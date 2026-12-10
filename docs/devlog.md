# Devlog

### [10/12/2026 - 11:51] - Task: Xây widget Lịch Âm Dương T1-T11 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src`, `src/`, tài liệu dự án
  - File tạo/sửa: xem `git log` nhánh `feat/lunar-widget`; T4-T7 gộp một commit vì mã nối chéo
  - Dependencies: Tauri v2 + plugin notification, window-state, single-instance; chrono, reqwest, scraper; React, Tailwind, lucide-react
* **2. Quyết định cốt lõi:** `docs/adr/0001-am-lich-offline-va-du-lieu-web.md`. Cửa sổ tạo trong `setup` (`create: false`) sau khi đăng ký state: nếu để Tauri tự tạo, bản release gọi lệnh trước khi state sẵn sàng (bản dev không lộ).
* **3. Kiểm chứng:** `cargo test --lib`: 35 passed; `--ignored` (trang thật): 1 passed; `cargo clippy -D warnings`: sạch; `npm test`: 15 passed; `npm run tauri build`: có bộ cài NSIS; kịch bản đầu-cuối trên bản release: 13/13; `npm audit`: 0 lỗ hổng.
* **4. Rủi ro / cần review:** chưa kiểm tra bằng mắt menu khay và hộp thông báo; `cargo audit` chưa chạy (chưa cài); kịch bản đầu-cuối chưa đưa vào repo; parser phụ thuộc HTML của xemngay.com.
