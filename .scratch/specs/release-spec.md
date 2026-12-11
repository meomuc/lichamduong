# Đặc tả: đồng bộ theme, nhắc trước nhiều mức, sẵn sàng phát hành (cấp L)

Phương án icon: [icon-options.html](icon-options.html) · Sơ đồ: [release-architecture.html](release-architecture.html)

## Rà soát giao diện hiện tại (yêu cầu 4)

Chụp trên app thật: 4 widget × 4 theme (11/12/2026).

| # | Mức | Widget | Chưa đồng bộ |
|---|---|---|---|
| R1 | P1 | Đồng hồ | Không theo theme: Lịch Bloc và Đạo Giáo vẫn là mặt sứ trắng, bảng trắng |
| R2 | P1 | Lịch tổng quan | Vòng chọn, sao, dấu ✕, chấm lịch hẹn giống hệt nhau ở cả 4 theme |
| R3 | P1 | Lịch hẹn | Chỉ đổi màu đầu và hình chìm; ô tích, nút thêm, nút kiểu lặp, tiêu đề nhóm không mang chất theme (ô tích xám lạc trên Đạo Giáo) |
| R4 | P2 | Tờ lịch | Phần trên theo theme tốt; từ "Phong thủy" trở xuống (tam giác thu gọn, tiêu đề, "Nên làm / Nên tránh", bảng) giống nhau ở mọi theme |
| R5 | P2 | Lịch hẹn | Tên không nhất quán: đầu widget ghi "Lịch hẹn", khay và Cài đặt ghi "Nhắc nhở" |
| R6 | P3 | Cả 4 | Kiểu tiêu đề đầu widget khác nhau (tab, serif, đậm) chưa có quy tắc chung |

Cửa sổ Cài đặt và cửa sổ báo hẹn chưa chụp trong đợt này; sẽ rà ở ticket cuối.

## 1. Đồng hồ

- Công tắc **"Thông tin phong thủy"** trong ngăn cài đặt nhanh và Cài đặt. Mặc định **tắt**: cửa sổ chỉ còn mặt tròn (336×336). Mở ngăn cài đặt thì cửa sổ tự cao thêm.
- Thêm mặt **"Theo theme"**, làm mặc định: Mặc định → mặt tối giản theo màu của theme; Lịch Bloc → giấy ngà, vành đỏ gạch; Thủy Mặc → mặt Thủy Mặc; Đạo Giáo → mặt Bát Quái. 4 mặt cũ vẫn chọn tay được.
- Số giờ đổi phông theo mặt, chỉ dùng phông có sẵn của Windows: Thủy Mặc → Palatino Linotype; Ngũ Hành → Constantia; Bát Quái → Cambria đậm; La Kinh → Bahnschrift; Lịch Bloc → Bahnschrift Condensed; Mặc định → Segoe UI nét mảnh.

## 2. Bộ ký hiệu theo theme

Mỗi theme khai báo bộ ký hiệu; thành phần không rẽ nhánh theo tên theme. Icon dùng Lucide, vòng chọn vẽ SVG.

| Ký hiệu | Mặc định | Lịch Bloc | Thủy Mặc | Đạo Giáo |
|---|---|---|---|---|
| Ngày đang chọn | vòng tròn | vòng bút chì đỏ lệch tay | vòng mực hở nét | bát giác vàng |
| Hôm nay | vòng đứt | gạch chân đỏ đôi | chấm son dưới số | bát giác đứt |
| Rất đẹp / tốt | sao đặc / rỗng | hoa đặc / rỗng | hoa mai đặc / rỗng | hình thoi đặc / rỗng |
| Ngày xấu | ✕ | gạch chéo bút đỏ | nét mực chéo | hào âm đỏ |
| Có lịch hẹn | chấm | cờ nhỏ | giọt mực | hạt vàng |

Cùng bộ ký hiệu dùng cho lịch, danh sách ngày tốt, lịch hẹn và chú giải. Luôn khác nhau bằng hình, không chỉ bằng màu. Ô tích, nút thêm, tiêu đề mục và dấu thu gọn cũng lấy từ bộ này (xử lý R3, R4). Thống nhất tên **"Lịch hẹn"** (R5).

## 3. Báo trước

- Chọn được **nhiều mức**: đúng giờ, 10 phút, 30 phút, 1 giờ, 1 ngày, 2 ngày. Mặc định: đúng giờ.
- Mỗi mức báo một lần cho mỗi lần xảy ra. Cửa sổ báo ghi rõ "còn 1 ngày", "còn 30 phút".
- Mức theo ngày báo đúng giờ hẹn của ngày trước đó; chạy được với lịch lặp dương và âm.
- Máy tắt lúc đến mốc: khi mở lại, nếu lịch hẹn chưa qua thì báo bù một lần (mốc gần nhất).
- Dữ liệu cũ giữ đúng nghĩa: `remindBefore: 30` thành `[30]`. Mức 5 phút cũ vẫn chạy nhưng không còn trong danh sách chọn.

## 5. Sẵn sàng phát hành

- Cài đặt thêm mục **"Giới thiệu"**: tên, phiên bản, tác giả **Anh Tiên Sinh**, "Phần mềm miễn phí", nút **"Mời tác giả ly cà phê"** hiện mã QR (chép từ `E:\VIBE_APP\Donate\qrcode.png`), nguồn dữ liệu xemngay.com, ghi chú riêng tư (ngày sinh được gửi tới xemngay.com khi dùng "Xem ngày theo tuổi").
- Không tự bật cửa sổ xin donate.
- Bộ cài: tên nhà phát hành, bản quyền, mô tả, giao diện cài tiếng Việt; phiên bản **1.0.0**.
- `README.md`, `LICENSE` (miễn phí sử dụng và chia sẻ nguyên vẹn, không bán lại), `PRIVACY.md`.

## 6. Icon

Chọn A, B hoặc C trong `icon-options.html`. Đề xuất **B (Huyết Nguyệt)**: ngầu nhất và vẫn rõ ở cỡ 16px. Sinh toàn bộ cỡ bằng `tauri icon`; dùng cho app, bộ cài và khay.

## 7. Khay hệ thống

Đã có: hẹn kế tiếp, hẹn hôm nay, thêm lịch hẹn, bật/tắt từng widget, hiện/ẩn tất cả, tắt bấm xuyên, khởi động cùng Windows, Cài đặt, Thoát. Đề xuất thêm: menu con **Theme**, **Giới thiệu**, **Mời tác giả ly cà phê**.

Chốt (11/12/2026): người dùng chọn các thao tác nhanh bật/tắt toàn bộ widget, thoát, đổi theme, bấm xuyên. Menu khay thêm **Theme**, công tắc **Bấm xuyên qua widget** (thay mục chỉ tắt được), **Giới thiệu**, **Mời tác giả ly cà phê**; "Hiện tất cả" và "Ẩn tất cả" giữ nguyên. Menu chuột phải của đồng hồ cũng có Theme.

## Cần bạn quyết định

1. Yêu cầu 7: "đặt một lựa chọn" là lựa chọn nào? Hay bạn chưa thấy icon (Windows 11 hay giấu trong mũi tên `^`)?
2. Icon: A, B hay C.
3. Giấy phép: miễn phí đóng mã (đề xuất) hay mã nguồn mở MIT.
4. Thông tin liên hệ hiện trong "Giới thiệu" (email, Facebook, website) hay không hiện gì.

## Rủi ro khi phát hành

- **xemngay.com:** app lấy dữ liệu bằng cách đọc trang web của họ. Phát hành rộng nên xin phép trước; nếu họ chặn hoặc đổi trang, phần Phong thủy và Xem ngày theo tuổi sẽ ngừng chạy.
- **Chữ ký số:** bộ cài chưa ký nên Windows SmartScreen sẽ cảnh báo. Chứng chỉ ký mã là chi phí riêng.
- **Mã QR:** sẽ nằm trong bộ cài và trong kho mã.

## Ngoài phạm vi

Đẩy lên GitHub hay store, mua chứng chỉ, tự động cập nhật, đa ngôn ngữ.

## Tickets

| # | Goal | Files changed | Required Tests | Expected Output | Blocked by |
|---|---|---|---|---|---|
| 1 | Báo trước nhiều mức, gồm 1 và 2 ngày | `reminders.rs`, `worker.rs`, `alarm.rs`, `src/reminder`, `src/alarm` | Mốc từng mức; qua ngày; lịch lặp âm; báo bù; dữ liệu cũ | e2e thêm và sửa được nhiều mức | — |
| 2 | Đồng hồ ẩn được thông tin | `config.rs`, `src/clock`, `src/settings` | Mặc định và lưu lựa chọn; chiều cao cửa sổ | e2e: 336×336 khi ẩn | — |
| 3 | Đồng hồ theo theme, số giờ đúng phông | `src/clock`, `config.rs` | Ánh xạ theme → mặt; tương phản | Ảnh 4 theme | 2 |
| 4 | Bộ ký hiệu theo theme trên lịch | `src/shared/themes`, `src/shared`, `src/calendar` | Mỗi theme đủ ký hiệu; khác hình; tương phản | Ảnh lịch 4 theme, chế độ Tháng và Tuần | — |
| 5 | Lịch hẹn và Tờ lịch đồng bộ theme (R3–R6) | `src/reminder`, `src/tearoff`, `src/shared` | Test theme; không tràn ở cỡ chữ 130% | Ảnh 4 theme | 4 |
| 6 | Icon mới | `src-tauri/icons`, `design-system` | Có đủ cỡ; khay dùng icon mới | Ảnh cỡ 16–256px | — |
| 7 | Giới thiệu, donate, menu khay | `src/settings`, `src-tauri/src/{tray,menu,commands}.rs`, `src/assets` | Mở đúng mục từ khay; QR hiện đủ nét | e2e mục Giới thiệu | 6 |
| 8 | Hồ sơ phát hành và bộ cài 1.0.0 | `tauri.conf.json`, `package.json`, `Cargo.toml`, `README.md`, `LICENSE`, `PRIVACY.md` | `npm run check`, `e2e`, `cargo audit`, rà Impeccable cả Cài đặt và cửa sổ báo | File setup 1.0.0 | 1–7 |
