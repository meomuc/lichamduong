# Đặc tả: Xem ngày theo tuổi

## Mục tiêu
Người dùng nhập ngày sinh một lần trong Cài đặt; tờ lịch tự hiện ngày tốt và ngày xung khắc với tuổi trong tháng đang xem.

## Nguồn dữ liệu (đã khảo sát bằng ngày sinh giả)
`GET https://xemngay.com/Default.aspx?blog=bestDa&d=01MMYYYY&c=0&o=DDMMYYYY` — không cần đăng nhập, một lần tải cho cả tháng.

| Dữ liệu | Vị trí trong trang |
|---|---|
| Ngày sinh âm, can chi | `[id$=lblSinhNgay]` |
| Năm không hợp tuổi | `[id$=lblNamxung]` |
| Tháng âm xung tuổi | `[id$=lblThangxung]` |
| Ngày dương xung khắc, dạng `11 (Kỷ Mùi),13 (Tân Dậu)` | `[id$=lblNgayxung]` |
| Ngày tốt đã loại ngày xung khắc | `ul.day-list > li` (cùng cấu trúc trang tháng đang dùng) |

## Hành vi
- **Cài đặt, nhóm Chung:** ô ngày sinh (dương lịch) và nút Xóa. Chú thích: "Ngày sinh được gửi tới xemngay.com để tra cứu; lưu trên máy này."
- **Tờ lịch:** mục "Xem ngày theo tuổi" ngay dưới Phong thủy, thu gọn được và nhớ trạng thái; theo tháng của ngày đang xem.
  - Chưa nhập ngày sinh: một dòng hướng dẫn và nút "Mở Cài đặt".
  - Đang tải, lỗi (kèm Thử lại), có dữ liệu.
  - Nội dung: ngày sinh âm và can chi; ngày xung khắc nên tránh; ngày tốt hợp tuổi (bấm để chọn ngày); tháng và năm xung tuổi.
- Mục "Ngày tốt nhất" giữ nguyên.

## Kỹ thuật
- `config.rs`: `general.birthDate: Option<String>` (`YYYY-MM-DD`); `sanitize` bỏ giá trị sai, trước 1900 hoặc sau hôm nay.
- `xemngay/age.rs`: bóc tách, dùng lại phần đọc danh sách ngày của `month.rs`.
- Lệnh IPC `get_age_days(year, month, force)`: Rust tự đọc ngày sinh từ cài đặt, webview không truyền vào.
- Cache theo tháng, ghi kèm ngày sinh để biết khi nào cũ; đổi hoặc xóa ngày sinh thì cache cũ bị xóa.

## Riêng tư
- Ngày sinh chỉ gửi tới xemngay.com qua HTTPS, và chỉ khi người dùng đã nhập.
- Nó nằm trong địa chỉ truy vấn: thông báo lỗi và log phải bỏ URL (`reqwest::Error::without_url`).
- Tên file cache không chứa ngày sinh. Fixture test dùng ngày sinh giả.

## Ngoài phạm vi
Chọn việc cụ thể (cưới hỏi, làm nhà, khai trương...; trang có 16 loại), đánh dấu ngày xung tuổi trên widget lịch tổng quan, nhiều người.

## Ticket
| # | Goal | Files changed | Required tests | Expected output | Blocked by |
|---|---|---|---|---|---|
| T1 | Đọc được kết quả theo tuổi | `xemngay/age.rs`, `month.rs`, `tests/fixtures/` | Fixture: ngày sinh, ngày xung, ngày tốt; trang đổi cấu trúc báo lỗi; tháng không có ngày xung | `cargo test` đạt | — |
| T2 | Nhập, sửa, xóa ngày sinh | `config.rs`, `shared/types.ts`, `settings/panels.tsx` | `sanitize` bỏ ngày sai | Giá trị còn sau khi khởi động lại | — |
| T3 | Tải và cache | `xemngay/mod.rs`, `commands.rs` | Cache đúng người; đổi ngày sinh tải lại; lỗi mạng không lộ ngày sinh | Lệnh trả dữ liệu thật | T1, T2 |
| T4 | Mục trên tờ lịch | `tearoff/AgeDays.tsx`, `tearoff/App.tsx`, `openState.ts` | Nhớ thu gọn; đủ 4 trạng thái | Đúng ở 4 theme, không tràn khung | T3 |
| T5 | Ghi nhận và review | CHANGELOG, devlog, MASTER_PLAN, GLOSSARY | e2e hiện có | `/ecc:code-review` không còn lỗi HIGH | T4 |
