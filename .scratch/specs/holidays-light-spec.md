# Đặc tả: Ngày lễ, ngày kỷ niệm và theme Đơn giản (nhẹ máy)

Cấp L. Chưa viết mã, chờ duyệt. Không gồm đóng gói và tăng phiên bản.

## 1. Nguồn dữ liệu

- Ngày nghỉ hưởng lương: Điều 112 Bộ luật Lao động 2019 (11 ngày), trích tại <https://luatvietnam.vn/lao-dong-tien-luong/ngay-truyen-thong-tai-viet-nam-562-94513-article.html>.
- 24/11 Ngày Văn hóa Việt Nam là ngày nghỉ hưởng lương từ 2026: Nghị quyết 28/2026/QH16, hiệu lực 01/7/2026, <https://xaydungchinhsach.chinhphu.vn/toan-van-nghi-quyet-so-28-2026-qh16-ve-phat-trien-van-hoa-viet-nam-119260508142130402.htm> (mới đọc qua kết quả tìm kiếm).
- Danh sách ngày kỷ niệm: cùng trang luatvietnam (bài 2023).
- Bản nháp của người dùng: `docs/vietnam_holidays.json`.

Dữ liệu đóng kèm app, không tải mạng lúc chạy. Chỉ Rust đọc và tính ngày.

## 2. Danh mục

**Truyền thống** (âm lịch): Tết Nguyên Đán, Nguyên Tiêu 15/1, Hàn Thực 3/3, Thanh Minh (ngày vào tiết), Giỗ Tổ 10/3, Phật Đản 15/4, Đoan Ngọ 5/5, Vu Lan 15/7, Trung Thu 15/8, Ông Công Ông Táo 23/12, Tất Niên (ngày cuối tháng Chạp). Tháng nhuận không tính.

**Kỷ niệm** (dương lịch): các ngày trong bản nháp, thêm 09/01 Học sinh sinh viên, 21/4 Sách và Văn hóa đọc, 13/10 Doanh nhân, 09/11 Pháp luật, 22/12 Quân đội nhân dân. Sửa 24/11 thành ngày nghỉ, tính từ năm 2026.

Không đưa vào: ngày truyền thống của từng ngành.

Mỗi mục: mã, tên đầy đủ, **tên ngắn** (tối đa 24 ký tự), lịch âm hoặc dương, ngày, tháng, nghỉ lễ từ năm nào, mô tả một câu.

Số đỏ trên lịch chỉ dành cho ngày nghỉ hưởng lương. Ngày nghỉ liền kề Quốc khánh đổi theo năm nên không đánh dấu.

## 3. Cài đặt

Nhóm mới "Ngày lễ và kỷ niệm" ở thẻ Chung:

| Nhóm | Hiện trên Tờ lịch | Đưa vào Nhắc nhở |
|---|---|---|
| Truyền thống | công tắc (mặc định bật) | công tắc (mặc định bật) |
| Kỷ niệm hiện đại | công tắc (mặc định bật) | công tắc (mặc định bật) |

"Đưa vào Nhắc nhở" là hiện trong tab tương ứng, **không đổ chuông**.

## 4. Giao diện (Impeccable)

### Tờ lịch
Ngay dưới số ngày, thay dòng ngày lễ hiện có, dùng chung cho cả bảy theme:

```
            11
     NGHỈ LỄ · Quốc khánh        <- đỏ, đậm: ngày nghỉ
        Trung Thu                <- chữ thường: ngày không nghỉ
```

Chỉ tên ngắn, tối đa hai dòng. Rê chuột hoặc focus thấy tên đầy đủ và mô tả. Ngày không có gì thì không chiếm chỗ. Phân biệt ngày nghỉ bằng chữ "Nghỉ lễ", không chỉ bằng màu.

### Nhắc nhở: ba tab

```
[ Cá nhân ] [ Truyền thống ] [ Kỷ niệm ]

Cá nhân      : như hiện nay (ô thêm, Hôm nay, Sắp tới)
Truyền thống : 12 tháng tới, chỉ đọc
  15/01  Nguyên Tiêu              còn 5 ngày
         Thứ Hai · âm 15/1
Kỷ niệm      : cùng kiểu, nhãn "Nghỉ lễ" nếu là ngày nghỉ
```

Bấm một dòng thì chọn ngày đó trên lịch. Tắt "Đưa vào Nhắc nhở" thì ẩn tab; chỉ còn Cá nhân thì ẩn thanh tab. Tab đang mở được nhớ. Thanh tab dùng được bằng phím mũi tên, vừa bề ngang 316 ở cỡ chữ 130%.

## 5. Theme "Đơn giản" và tiết kiệm tài nguyên

Đổi tên hiển thị "Mặc định" thành "Đơn giản" (mã `modern` giữ nguyên).

### Số đo (bản preview, theme Đơn giản, máy này)

| Trạng thái | Bộ nhớ riêng | CPU một nhân |
|---|---|---|
| Bốn widget, kim giây chạy | 231 MB | 4,43% |
| Ẩn Đồng hồ và Nhắc nhở | 231 MB | 0,26% |

Ẩn không giải phóng bộ nhớ: bốn trang web (30–40 MB mỗi trang) vẫn được giữ.

### Đề xuất

| # | Việc | Lợi ích | Đánh đổi |
|---|---|---|---|
| 1 | Chỉ tạo cửa sổ cho widget đang bật; tắt thì hủy (mọi theme) | ước tính bớt 65–75 MB khi tắt hai widget (khoảng 30%) | bật lại chậm khoảng nửa giây; chữ đang gõ dở trong Nhắc nhở mất khi tắt widget |
| 2 | Theme Đơn giản: tắt Đồng hồ và Nhắc nhở | CPU còn khoảng 0,3% | muốn dùng phải bật tay |
| 3 | Theme Đơn giản: bỏ chuyển màu và nhấp nháy lúc chờ tải | không đáng kể lúc rảnh, chỉ để gọn mắt | không có |

Không đề xuất: tối ưu GPU/CUDA. App không dùng CUDA và đã vẽ bằng CPU (ADR 0004).

### Khi nào tắt hai widget

- Cài mới: chỉ bật Lịch tổng quan và Tờ lịch.
- Người dùng chuyển sang theme Đơn giản: tắt Đồng hồ và Nhắc nhở một lần; bật lại bằng tay thì giữ nguyên.
- Đang dùng sẵn theme này lúc nâng cấp: giữ nguyên bố cục.

### Ghi chú cho người dùng (hiện dưới ô chọn theme và trong README)

> Theme Đơn giản chỉ mở Lịch tổng quan và Tờ lịch để tốn ít máy nhất. Đồng hồ và Nhắc nhở đang tắt, bật lại trong Cài đặt hoặc menu khay. Nhắc nhở đã đặt vẫn đổ chuông khi widget tắt.

## 6. Ticket

| # | Mục tiêu (người dùng thấy) | File chính | Test cần có | Nghiệm thu | Chờ |
|---|---|---|---|---|---|
| 1 | Danh mục ngày lễ đúng theo từng ngày | `src-tauri/src/observances.rs` (mới), `src-tauri/data/holidays.json` (mới), `lunar.rs`, `commands.rs` | Tết, Tất Niên tháng thiếu, tháng nhuận, 24/11 trước và sau 2026 | `cargo test` đạt | |
| 2 | Bốn công tắc trong Cài đặt | `config.rs`, `types.ts`, `settings/panels.tsx` | file cũ thiếu trường vẫn đọc được | tắt/bật có hiệu lực ngay | 1 |
| 3 | Tên ngày trên Tờ lịch | `tearoff/DayObservances.tsx` (mới), bảy tờ lịch | hai dòng, nghỉ lễ có chữ, tắt nhóm thì ẩn | không tràn ở 316 và 130% | 2 |
| 4 | Ba tab trong Nhắc nhở | `reminder/App.tsx`, `reminder/Observances.tsx` (mới) | thứ tự ngày, ẩn tab, phím mũi tên | e2e đạt ở 316 và 130% | 2 |
| 5 | Widget tắt không tốn bộ nhớ | `windows.rs`, `behavior.rs`, `tray.rs`, `lib.rs` | tạo/hủy theo cài đặt; "Thêm nhắc nhở" từ khay khi widget đang tắt | đo: bớt ít nhất 50 MB khi tắt hai widget | |
| 6 | Theme Đơn giản và ghi chú | `modern.ts`, `menu.rs`, `config.rs`, `ThemePicker.tsx`, README | chọn theme thì hai widget tắt đúng một lần | e2e đạt | 5 |

Làm lần lượt 1 → 6. Mỗi ticket một commit.

## 7. Rủi ro

- Tạo cửa sổ từ luồng sự kiện trên Windows có thể treo (hạn chế đã biết của Tauri): ticket 5 phải tạo ngoài luồng giao diện và có e2e bật/tắt nhiều lần. Nếu không đạt 50 MB hoặc không ổn định thì bỏ, giữ cách ẩn.
- Danh mục ngày đóng kèm app: luật đổi thì phải cập nhật bản mới.
