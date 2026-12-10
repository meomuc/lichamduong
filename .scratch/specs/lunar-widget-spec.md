# Đặc tả: Desktop Widget Lịch Âm Dương (bản nháp)

Ngày lập: 10/12/2026. Trạng thái: chờ duyệt (Stop Gate 1).
Sơ đồ: `lunar-widget-architecture.html` cùng thư mục.

Yêu cầu gốc của người dùng là chuẩn nghiệm thu. File này chỉ ghi quyết định kỹ thuật, giả định và ticket.

## 1. Đã xác minh

- Máy có `rustc 1.99.1` (MSVC), Node `v24.18.0`, npm `11.16.0`, git `2.54.0`.
- `xemngay.com/Default.aspx?blog=xngay&d=DDMMYYYY` trả HTML render sẵn phía server (UTF-8, một phần chữ ở dạng HTML entity).
- `robots.txt` chỉ chặn `/bin/`.
- Có trên trang: ngày âm, Can Chi, Hoàng/Hắc Đạo, đánh giá chung, Trực, Nạp âm, Tiết khí, sao 28 tú, sao tốt/xấu, giờ hoàng đạo, hướng xuất hành, tuổi xung khắc, điểm từng việc.
- Trang gọi hướng là "Tài lộc", "Nhân duyên", "Bất lợi". Không thấy nhãn "Hỷ thần".

## 2. Quyết định đề xuất

| Việc | Chọn | Lý do |
|---|---|---|
| Frontend | React + TypeScript + Tailwind + `lucide-react`, Vite nhiều entry | 3 cửa sổ chung component |
| Âm lịch | Tự viết thuật toán Hồ Ngọc Đức trong Rust, múi giờ UTC+7 | Không thêm crate; đối chiếu được với trang |
| Cache | Mỗi ngày một file `cache/YYYY-MM-DD.json` | Đơn giản hơn SQLite |
| File dữ liệu | Đọc/ghi trong Rust, ghi nguyên tử (file tạm rồi rename) | Không cần plugin `fs`, `store` |
| Plugin | `notification`, `window-state`, `single-instance` | `single-instance` tránh chạy 2 app và báo trùng |
| Danh ngôn | Danh sách đóng gói sẵn, chọn theo ngày | Chạy offline |
| CSP / quyền | CSP chặt, frontend không gọi mạng; HTML cào về chỉ lấy text | Dữ liệu web không được tin cậy |

## 3. Giả định (sửa nếu sai)

1. Nút đóng/ẩn chỉ ẩn widget xuống tray. Thoát hẳn bằng menu tray.
2. Nhắc lặp theo âm lịch: đặt vào tháng nhuận thì các năm sau báo ở tháng thường; ngày 30 gặp tháng thiếu thì báo ngày 29.
3. Nhắc lặp dương lịch ngày 29/02: năm không nhuận báo ngày 28/02.
4. Máy tắt hoặc ngủ qua giờ hẹn: mở lại trong cùng ngày thì báo bù một lần.
5. "Đã hoàn thành" của nhắc lặp tính riêng theo từng lần xảy ra.
6. Khi không có mạng: tờ lịch vẫn hiện phần offline, phần phong thủy báo lỗi và có nút thử lại.
7. Không tự khởi động cùng Windows (yêu cầu không nhắc đến).

## 4. Ticket

| # | Goal | Files | Required tests | Expected output | Blocked by |
|---|---|---|---|---|---|
| T1 | 3 cửa sổ trống kéo thả, ghim, ẩn được | `package.json`, `src-tauri/`, `src/shared/` | build | `cargo check` và `npm run build` sạch | không |
| T2 | Ngày âm và Can Chi đúng, offline | `src-tauri/src/lunar.rs` | 10/12/2026 = 02/11 Bính Ngọ, ngày Mậu Ngọ; Tết 2024-2027; tháng nhuận; đổi ngược | `cargo test lunar` đạt | T1 |
| T3 | Chi tiết ngày từ web, có cache và làm mới | `src-tauri/src/xemngay/`, `tests/fixtures/` | parser trên HTML thật đã lưu; HTML hỏng không panic; trúng cache không gọi mạng | đủ trường ở mục 1 | T1 |
| T4 | Chọn ngày ở một widget, cả ba đổi theo | `state.rs`, `commands.rs` | ngày sai bị từ chối; kết quả tải chậm của ngày cũ không đè ngày mới | event `date-changed` | T2, T3 |
| T5 | Thêm, sửa, xóa, hoàn thành nhắc nhở | `reminders.rs` | CRUD; 3 kiểu lặp; ca biên giả định 2, 3; file hỏng không mất dữ liệu | `reminders.json` | T2 |
| T6 | Thông báo Windows đúng giờ | `worker.rs` | đến hạn, không báo lặp, báo bù | kiểm tra 30 giây/lần | T5 |
| T7 | Tray bật/tắt widget, nhớ vị trí, một instance | `tray.rs`, `lib.rs` | kiểm tra tay | mở lại đúng vị trí và kích thước | T1 |
| T8 | Lịch Tuần/Tháng/Năm | `design-system/MASTER.md`, `src/calendar/` | dựng lưới, chấm nhắc nhở, mùng 1 và rằm đỏ | đúng mục Widget 1 | T4, T5 |
| T9 | Tờ lịch xé | `src/tearoff/` | trạng thái loading/lỗi/có dữ liệu; nút ±1 ngày | đúng mục Widget 2 | T4 |
| T10 | Quản lý nhắc nhở | `src/reminder/` | validate form; đổi ngày khi đang sửa | đúng mục Widget 3 | T4, T5 |
| T11 | Chạy thật, đồng bộ trơn tru | tài liệu | `npm run tauri dev`, chụp màn hình | 3 cửa sổ hiển thị và đồng bộ | T6-T10 |

## 5. Rủi ro

- `xemngay.com` đổi HTML thì parser hỏng. Giảm thiểu: báo lỗi rõ, không cache kết quả thiếu trường bắt buộc.
- Bản dev trên Windows có thể hiện thông báo dưới tên PowerShell. Cần bản cài đặt để kiểm tra đúng tên app.
- Cửa sổ trong suốt không viền trên Windows cần kiểm tra mắt (bo góc, bóng, resize).
