# Devlog

### [10/12/2026 - 12:04] - Task: Tinh chỉnh giao diện 3 widget theo Impeccable (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `src/`, `design-system/`
  - File tạo/sửa: `src/shared/styles.css` (token chữ, bo góc, bóng); `WidgetFrame.tsx` (thanh tiêu đề mang nội dung); `calendar/` (tab lên tiêu đề, Tuần dạng 7 hàng, `dayStyle.ts`); `tearoff/` (đảo thứ tự thông tin); `reminder/App.tsx` (form gọn); `tauri.conf.json` (+16px cho lề bóng)
  - Dependencies: Không
* **2. Quyết định cốt lõi:** bóng và viền vẽ bằng CSS trong lề trong suốt 8px, không dùng `shadow` của cửa sổ. Quy tắc ở `design-system/MASTER.md`.
* **3. Kiểm chứng:** `npm run build` sạch; `npm test`: 15 passed; kịch bản đầu-cuối: 13/13; chụp trên nền sáng/tối/sặc sỡ và cỡ nhỏ nhất, không tràn ngang.
* **4. Rủi ro / cần review:** lề 8px vẫn nhận chuột; mép kéo đổi kích thước nằm ngoài thẻ 8px (cần thử tay). Nền được giả lập trong WebView, chưa chụp trên desktop thật.

### [10/12/2026 - 11:51] - Task: Xây widget Lịch Âm Dương T1-T11 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src`, `src/`, tài liệu dự án
  - File tạo/sửa: xem `git log` nhánh `feat/lunar-widget`; T4-T7 gộp một commit vì mã nối chéo
  - Dependencies: Tauri v2 + plugin notification, window-state, single-instance; chrono, reqwest, scraper; React, Tailwind, lucide-react
* **2. Quyết định cốt lõi:** `docs/adr/0001-am-lich-offline-va-du-lieu-web.md`. Cửa sổ tạo trong `setup` (`create: false`) sau khi đăng ký state: nếu để Tauri tự tạo, bản release gọi lệnh trước khi state sẵn sàng (bản dev không lộ).
* **3. Kiểm chứng:** `cargo test --lib`: 35 passed; `--ignored` (trang thật): 1 passed; `cargo clippy -D warnings`: sạch; `npm test`: 15 passed; `npm run tauri build`: có bộ cài NSIS; kịch bản đầu-cuối trên bản release: 13/13; `npm audit`: 0 lỗ hổng.
* **4. Rủi ro / cần review:** chưa kiểm tra bằng mắt menu khay và hộp thông báo; `cargo audit` chưa chạy (chưa cài); kịch bản đầu-cuối chưa đưa vào repo; parser phụ thuộc HTML của xemngay.com.
