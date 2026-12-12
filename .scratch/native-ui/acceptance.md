# Nghiệm thu bản native (ticket 20)

Ngày: 12/12/2026. Trạng thái: **người dùng đã xác nhận nghiệm thu** (lời nhắn "nghiệm thu"; các mục 👤 và ⛔ dưới đây chưa có bằng chứng tự động, ghi lại như rủi ro còn mở). Bằng chứng tự động lấy từ `node tests/e2e/native/run.mjs` (0 FAIL), `cargo test --workspace`, `cargo clippy -D warnings`, `npm run measure:native`.

Ký hiệu: ✅ đạt bằng chứng tự động · 🧪 lõi có test, giao diện chưa kiểm tay · 👤 cần người kiểm tay · ⛔ chưa làm được.

| Nhóm | Story | Kết quả | Ghi chú |
|---|---|---|---|
| Nâng cấp | 1–4, 8 | ⛔ | Script NSIS đã viết (ticket 19) nhưng chưa build, chưa thử nâng cấp đè 1.3.0 vì người dùng chưa cho build |
| Nâng cấp | 5–7 | ✅ | Test lõi: theme chưa có hiện Đơn giản, giữ `appearance.skin`, không tắt Đồng hồ/Nhắc nhở; mặt chưa có hiện Tối giản, giữ `clock.face` |
| Widget chung | 9–15, 21, 23, 24 | ✅ | e2e layout, tray, flags, settings; Widget tắt thì không dựng cửa sổ |
| Widget chung | 16–19 | ✅/🧪 | Lõi `settings_view` có test; kiểm UIA hàng đầu của Cài đặt; thanh trượt, hàng màu nằm ngoài vùng nhìn UIA |
| Widget chung | 20 | 👤 | Menu chuột phải có; sao chép/dán trong ô nhập chưa thử tay |
| Widget chung | 22 | 👤 | Hai màn hình khác mức phóng chưa thử |
| Widget chung | 25 | ✅ | Trạng thái tải/trống/lỗi có trong e2e fengshui |
| Lịch tổng quan | 26–31 | ✅ | e2e calendar, fengshui |
| Tờ lịch | 32–38 | ✅ | e2e sheet, fengshui; 38 ngoại tuyến kiểm bằng test lõi |
| Nhắc nhở | 39, 41–44 | ✅ | e2e reminder |
| Nhắc nhở | 40 | 👤 | UniKey chưa thử tay |
| Đồng hồ | 45–49 | ✅ | e2e clock (18 mục, kể cả Esc đóng ngăn, ngừng vẽ khi bị che) |
| Đồng hồ | 50 | 🧪 | Chưa thử khi Windows tắt hiệu ứng thật |
| Cửa sổ báo | 51–53, 55–56 | ✅ | e2e alarm (12 mục) |
| Cửa sổ báo | 54 | 👤 | Không che Task Manager thật, toast Windows thật cần lối tắt AUMID từ bộ cài |
| Khay | 57–60 | ✅ | e2e tray |
| Cài đặt | 61–63, 65 | ✅ | e2e settings (tab Chung, Giao diện, Từng widget, Giới thiệu); ghi công Slint bằng AboutSlint |
| Cài đặt | 62 | 🧪 | Test lõi giữ phần sửa tay; nút Mở file/Nạp lại chưa kiểm bằng UIA |
| Cài đặt | 64 | 🧪 | Test lõi (nhập ngày/tháng/năm, xóa thì xóa bản lưu theo tuổi); ô gõ chưa kiểm UIA |
| Trợ năng | 66–68 | ✅/👤 | Nhãn, trạng thái chọn và Tab kiểm bằng UIA; Narrator thật chưa thử |
| Hiệu năng | 69 | ✅ (tạm) | Đo 4 Widget 30 giây rảnh: 13,5MB (ngưỡng 30MB). Đo chuẩn `--seconds 60` chạy lại khi build bản cuối |
| Người phát triển | 70–72 | ✅ | Lõi dùng chung (`lunar-core`); dữ liệu riêng `vn.lunarwidget.native` hoặc `LUNAR_NATIVE_DATA` |

## Việc cần người dùng
- Kiểm tay: UniKey, Narrator, Win+D, khởi động lại Explorer, hai màn hình khác mức phóng, hộp chọn màu, thiết kế (chưa chạy Impeccable).
- Cho phép build bộ cài và thử nâng cấp đè 1.3.0 (story 1–4, 8).
- Chọn giấy phép Slint (GPL-3.0 hay Royalty-free) trước khi phát hành.
- Xác nhận nghiệm thu.
