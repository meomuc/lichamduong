# Devlog

### [10/12/2026 - 23:48] - Task: Báo lịch hẹn bắt buộc tắt, Hôm nay/Sắp tới, khay thao tác nhanh, A1-A5 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src`, `src/reminder`, `src/alarm`, `src/settings`
  - File tạo/sửa: `alarm.rs` (hàng đợi, cửa sổ phủ, lối thoát), `reminders.rs` (agenda, báo trước), `tray.rs`, `menu.rs`, `win32.rs`, `alarm.html`
  - Dependencies: Không (thêm feature `Win32_System_Diagnostics_Debug` của windows-sys)
* **2. Quyết định cốt lõi:** luồng riêng tạo và canh cửa sổ báo; không sẵn sàng sau 5 giây thì lùi về thông báo Windows; không che Task Manager, không hook bàn phím.
* **3. Kiểm chứng:** `cargo test --lib`: 82 passed; clippy sạch; `npm test`: 39 passed; bản release: cửa sổ báo 15/15 (hai màn hình), lối thoát 2/2 (đóng sau 5,2s). Test hàng đợi báo viết cùng lúc với mã, không có bước đỏ riêng.
* **4. Rủi ro / cần review:** menu khay chưa kiểm bằng tay; lịch đang hoãn mất nếu thoát ứng dụng; chưa review mã độc lập.

### [10/12/2026 - 23:30] - Task: Cá nhân hóa widget và ngày tốt trong tháng, P1-P7 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src`, `src/shared`, `src/calendar`, `src/tearoff`, `src/reminder`, `src/settings`, tài liệu
  - File tạo/sửa: `xemngay/month.rs` (trang ngày tốt tháng), `config.rs` (fontScale, textColor, background, autoHeight), `behavior.rs` (chiều cao theo nội dung), `theme.ts` (suy bảng màu từ nền), `useFitHeight.ts`, `useGoodDays.ts`, `settings/colors.tsx`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** đo phần thân nằm trong vùng cuộn nên đổi cỡ cửa sổ không làm số đo đổi (tránh vòng lặp); khóa chiều cao bằng min=max; mọi màu chữ suy ra đạt 4.5:1.
* **3. Kiểm chứng:** `cargo test --lib`: 68 passed (+2 test trang thật); clippy sạch; `npm test`: 37 passed; bản release: chiều cao 38/38, đầu-cuối 17/17, cài đặt 29/29, cửa sổ Cài đặt 15/15, đổi bề ngang 6/6. Review: 1 MEDIUM + 2 LOW, đã sửa.
* **4. Rủi ro / cần review:** xemngay.com đổi HTML thì mất đánh dấu ngày tốt; chưa thử đổi độ phân giải hay rút màn hình khi chiều cao tự động.

### [10/12/2026 - 13:46] - Task: Thu gọn mục Phong thủy trên tờ lịch (Cấp: S)
* **1. Thay đổi:**
  - Module/thư mục: `src/tearoff`
  - File tạo/sửa: `src/tearoff/App.tsx` (mục Phong thủy nằm trong `<details open>`; nút làm mới nằm ngoài `summary`)
  - Dependencies: Không
* **2. Quyết định cốt lõi:** dùng cùng kiểu `<details>` như hai mục con; mặc định mở.
* **3. Kiểm chứng:** `npm test`: 25 passed; `npm run tauri build`: có bộ cài; trên bản release 5/5 kiểm tra thu gọn.
* **4. Rủi ro / cần review:** trạng thái gập không được lưu, mở lại app thì mục mở.

### [10/12/2026 - 12:46] - Task: Hệ thống cài đặt và cửa sổ Cài đặt, S1-S9 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src`, `src/settings`, `src/shared`, tài liệu
  - File tạo/sửa: `config.rs` (settings.json), `behavior.rs` (áp lên cửa sổ, lưu vị trí), `input.rs` (bấm xuyên, hover), `snap.rs`, `menu.rs`, `settings.rs` (lệnh IPC), `win32.rs` (toàn bộ unsafe); `src/settings/`, `shared/theme.ts`, `useWidgetConfig.ts`; token `navy` đổi thành `accent`
  - Dependencies: thêm tauri-plugin-autostart, windows-sys; bỏ tauri-plugin-window-state
* **2. Quyết định cốt lõi:** `docs/adr/0002-cau-hinh-tap-trung-va-gan-desktop.md`.
* **3. Kiểm chứng:** `cargo test --lib`: 61 passed; `--ignored`: 1 passed; clippy `-D warnings` và fmt sạch; `npm test`: 25 passed; `npm audit`: 0; `npm run tauri build`: có bộ cài. Trên bản release: đầu-cuối 13/13, tính năng 30/30, cửa sổ Cài đặt 15/15, menu chuột phải và file hỏng 5/5, nhớ trạng thái sau khởi động lại. Review bằng agent: 1 MEDIUM + 4 LOW, đã sửa cả 5.
  - Lỗi phát hiện khi chạy thật và đã sửa: chuyển đổi kích thước sai trên màn hình khác DPI; gõ Alt làm app đứng; `always_on_bottom` làm Win+D không che được cửa sổ nào.
* **4. Rủi ro / cần review:** chưa thử tay menu khay, nút "Mở file cấu hình", hít giữa hai widget; gắn desktop phụ thuộc hành vi Windows không tài liệu hóa, chưa thử khi explorer.exe khởi động lại (bấm Nạp lại sẽ áp lại); `cargo audit` chưa cài.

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
