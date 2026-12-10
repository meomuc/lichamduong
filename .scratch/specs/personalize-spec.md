# Đặc tả: Cá nhân hóa widget và ngày tốt trong tháng

Ngày: 10/12/2026. Thiết kế giao diện theo Impeccable và `design-system/MASTER.md`.

## 1. Chữ và màu nền (mỗi widget một bộ)

Thêm vào `settings.json`, mục `widgets.<tên>`; chỉnh ở Cài đặt → Từng widget → nhóm "Chữ và nền".

| Trường | Giá trị | Mặc định |
|---|---|---|
| `fontScale` | 85–130 (%) | 100 |
| `textColor` | `#rrggbb` hoặc `null` (theo theme) | `null` |
| `background` | `#rrggbb` hoặc `null` (theo theme) | `null` |

- `fontScale` chỉ phóng chữ. "Kích thước" (zoom cả widget) đang có giữ nguyên.
- Chọn nền: màu chữ, đường kẻ, màu ngữ nghĩa tự suy theo nền sáng hay tối, đạt 4.5:1.
- Chọn màu chữ khó đọc trên nền: tự kéo đậm/nhạt (như màu nhấn hiện nay), Cài đặt nói rõ đã chỉnh.
- Chế độ Trong mờ giữ độ đục 90% trên màu nền đã chọn.
- Nền: vài màu có sẵn, ô mã màu, nút "Theo theme". Có nút "Áp cho cả ba widget".

## 2. Chiều cao theo nội dung

- Trường `autoHeight` (mặc định bật). Bật: chiều cao cửa sổ bằng chiều cao nội dung, người dùng chỉ kéo được chiều rộng.
- Giao diện đo nội dung và gửi lệnh `fit_height`; Rust kiểm tra, kẹp trong [tối thiểu, mép dưới vùng làm việc của màn hình]. Vượt thì cuộn bên trong, không tự dời widget.
- Tắt: kéo cao thấp tự do như hiện nay.

## 3. Nhắc nhở dùng icon Lucide

| Hiện tại | Thay bằng |
|---|---|
| Nút "Thêm" / "Lưu" | `Plus` / `Check` |
| Nút "Hủy sửa" | `X` |
| "Xóa" / "Giữ lại" khi xác nhận | `Trash2` / `Undo2` |
| Ô chọn "Không lặp / Hàng năm dương / âm" | 3 nút liền: `CalendarOff` / `Sun` / `Moon` |
| Dòng chữ kiểu lặp dưới mỗi mục | icon `Sun` / `Moon` |

Giữ chữ cho nội dung: tiêu đề, ghi chú, giờ, ngày, câu hỏi xác nhận xóa, thông báo trống và lỗi. Mọi nút icon có `aria-label` và `title`.

## 4. Dữ liệu ngày tốt theo tháng

- Nguồn: `https://xemngay.com/Default.aspx?blog=bestDa&d=01MMYYYY` (một lần tải cho cả tháng).
- Mỗi mục: ngày, hạng, Can Chi, trực, hoàng đạo, sao tốt, sao xấu. Giữ đúng thứ tự xếp hạng của trang.
- Cache `cache/month-YYYY-MM.json`; chỉ tải khi chưa có. Không cache kết quả rỗng hoặc sai tháng.
- Lệnh IPC `get_good_days(year, month, refresh)`.
- Mất mạng, không cache: lịch hiện bình thường không đánh dấu, kèm dòng báo và nút thử lại.

## 5. Đánh dấu trên lịch tổng quan

- Ngôi sao nhỏ ở góc ô: sao đặc `gold` cho 3 hạng cao nhất, sao rỗng cho "Rất tốt", "Khá tốt". Phân biệt bằng hình, không chỉ bằng màu.
- Chế độ Tháng và Tuần có đánh dấu; chế độ Tuần ghi thêm tên hạng. Chế độ Năm không đánh dấu (tránh tải 12 trang).
- Chọn ngày tốt: phần tóm tắt dưới lịch ghi hạng và trực. Có chú giải một dòng.
- Chỉ đánh dấu ngày thuộc tháng đang xem.

## 6. Tờ lịch khi gập Phong thủy

- Gập: hiện "Ngày tốt nhất tháng M/YYYY" (tháng của ngày trên tờ lịch): hạng, thứ, ngày dương, ngày âm, trực; theo thứ tự xếp hạng.
- Bấm một dòng thì cả ba widget chuyển sang ngày đó.
- Mở Phong thủy: danh sách ẩn, như hiện nay.
- Nhớ trạng thái gập sau khi mở lại app.

## Ngoài phạm vi

Chọn phông chữ khác; tìm ngày tốt theo mục đích (cưới, khai trương...) hay theo tuổi dù trang có hỗ trợ; đánh dấu ở chế độ Năm.

## Rủi ro

- Parser trang tháng phụ thuộc HTML của xemngay.com: có fixture và test trang thật.
- Chiều cao tự động đụng tới kích thước đã lưu, scale, khóa vị trí: tránh vòng lặp đo → đổi cỡ → đo.
- Chữ 130% trên widget hẹp có thể tràn: kiểm ở cỡ nhỏ nhất.

## Ticket

| ID | Goal | Files changed | Required Tests | Expected Output | Blocked by |
|---|---|---|---|---|---|
| P1 | Có dữ liệu ngày tốt của tháng | `src-tauri/src/xemngay/{month.rs,mod.rs}`, `commands.rs`, `lib.rs`, `tests/fixtures/` | parser theo fixture 2 tháng; cache; sai tháng/rỗng bị từ chối; test trang thật | tháng 12/2026 trả đúng danh sách và thứ tự như trang | – |
| P2 | Lịch đánh dấu ngày tốt | `src/calendar/*`, `src/shared/useGoodDays.ts` | ghép ngày với hạng; phân hai mức; trạng thái lỗi | sao đúng ngày ở Tháng, Tuần; không tràn ở cỡ nhỏ nhất | P1 |
| P3 | Gập Phong thủy thấy thống kê tháng | `src/tearoff/*` | sắp và định dạng danh sách; lưu trạng thái gập | gập thấy danh sách, bấm đồng bộ 3 widget | P1 |
| P4 | Nhắc nhở dùng icon | `src/reminder/*` | chọn kiểu lặp bằng nút vẫn ra đúng dữ liệu | không còn chữ trên nút; thêm/sửa/xóa chạy; đủ nhãn | – |
| P5 | Chỉnh chữ và màu nền | `config.rs`, `theme.ts`, `styles.css`, `useWidgetConfig.ts`, `src/settings/*` | kẹp giá trị; mọi nền thử đều đạt 4.5:1 | đổi từng widget thấy ngay, còn sau khi mở lại | – |
| P6 | Chiều cao theo nội dung | `behavior.rs`, `config.rs`, `settings.rs`, `WidgetFrame.tsx`, 3 `App.tsx`, `tauri.conf.json` | kẹp chiều cao theo màn hình và scale | không thừa khoảng trống, không vòng lặp đổi cỡ | P2, P3, P4, P5 |
| P7 | Nghiệm thu và đóng gói | tài liệu, bộ cài | toàn bộ test, đầu-cuối trên release, ảnh chụp | bộ cài mới | P1–P6 |
