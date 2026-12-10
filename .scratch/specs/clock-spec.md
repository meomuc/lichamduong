# Đặc tả: widget "Đồng hồ" phong thủy (cấp L)

Bản mẫu giao diện: [clock-mockup.html](clock-mockup.html) · Sơ đồ: [clock-architecture.html](clock-architecture.html)

## Mục tiêu

Widget thứ 4 trên desktop: đồng hồ cơ kim trôi mượt, xem giờ trong nửa giây, kèm lớp thông tin phong thủy. Có 4 mặt đồng hồ đổi tức thì.

## Cửa sổ và hạ tầng

- Khóa widget mới `clock` (cửa sổ `widget-clock`, tên "Đồng hồ"). Dùng lại toàn bộ hạ tầng của 3 widget hiện có: kéo thả, ghim, lớp (desktop / thường / trên cùng), tỷ lệ 75–150%, độ đục, mờ khi rê chuột, bấm xuyên, hít mép, menu chuột phải, khay hệ thống, Cài đặt.
- Kích thước ở 100%: 336×448. Mặt tròn 320px, bảng thông tin 112px bên dưới, nền cửa sổ trong suốt hoàn toàn.
- Mặc định hiện. `settings.json` cũ tự nhận giá trị mặc định, không mất cài đặt.
- Vùng kéo là mặt đồng hồ (không có thanh tiêu đề).

## Cấu hình mới

`clock: { face: "elements" | "bagua" | "luopan" | "ink", secondHand: bool, bagua: "early" | "later" }`, mặc định `ink`, bật kim giây, Tiên Thiên. Rust kiểm tra trong `sanitize`; đổi qua `behavior::change`.

Mặt đồng hồ độc lập với theme chung của app (Mặc định, Lịch Bloc, Thủy Mặc, Đạo Giáo).

## Cấu trúc thư mục

```
src-tauri/src/fengshui/
  mod.rs        ClockInfo, hàm info(thời điểm)
  hour.rs       Can Chi giờ, Hoàng Đạo / Hắc Đạo
  element.rs    Ngũ Hành địa chi, nạp âm 60 hoa giáp
  hexagram.rs   lập quẻ, bảng 64 quẻ (số, tên, câu luận, 6 hào)
  sky.rs        tuổi trăng, hoàng kinh Mặt Trời, tiết khí
src/clock/
  main.tsx  App.tsx  useClockInfo.ts
  Dial.tsx  Hands.tsx  InfoPlate.tsx  QuickDrawer.tsx
  Hexagram.tsx  Moon.tsx  geometry.ts
  tokens.ts     bảng token của 4 mặt, xuất thành biến CSS
  faces/        Elements.tsx  Bagua.tsx  LuoPan.tsx  Ink.tsx
clock.html
design-system/pages/clock.md
```

Rust tính mọi dữ liệu; giao diện chỉ vẽ. Lệnh IPC `get_clock_info()` trả thêm thời điểm đổi dữ liệu kế tiếp, giao diện hẹn giờ gọi lại, không hỏi liên tục.

## Token theme

Mỗi mặt khai báo cùng một bộ trong `tokens.ts`: `dial`, `rim`, `ink`, `muted`, `accent`, `second`, `line`, `plate`. Mặt Ngũ Hành có 5 bộ con theo hành đang vượng. Màu khai báo bằng `@property` để chuyển mượt 600ms, `cubic-bezier(0.25, 1, 0.5, 1)`. Test tự kiểm mọi cặp chữ/nền đạt 4.5:1.

## Kim đồng hồ

- Kim trôi liên tục, không nhảy nấc: hoạt ảnh `transform` chạy trên bộ ghép hình (Web Animations API, vòng 60s / 60 phút / 12 giờ), đặt pha theo giờ máy; đồng bộ lại khi máy thức dậy, cửa sổ hiện lại hoặc đổi giờ.
- Dừng khi widget ẩn. Tắt kim giây thì không còn chuyển động liên tục đáng kể.
- Số giờ `HH:mm:ss`, `tabular-nums`.
- Máy bật "giảm chuyển động": kim giây nhảy từng giây, không chuyển màu.

## Quy tắc tính (cần bạn duyệt)

1. **Quẻ:** Mai Hoa Dịch Số, lập theo thời gian âm lịch. Số chi năm (Tý = 1) + tháng + ngày, chia 8 lấy dư ra quẻ trên; cộng thêm số chi giờ, chia 8 ra quẻ dưới, chia 6 ra hào động. Dư 0 tính là 8 (hoặc 6). Số quái Tiên Thiên: 1 Càn, 2 Đoài, 3 Ly, 4 Chấn, 5 Tốn, 6 Khảm, 7 Cấn, 8 Khôn. Quẻ đổi theo canh giờ.
2. **Câu luận 3–5 chữ:** do tôi soạn cho 64 quẻ, không có chuẩn chung. Bạn rà lại ở ticket 1.
3. **Ngũ Hành:** hành của **giờ** lấy theo địa chi (quyết định màu mặt Ngũ Hành); hành của **ngày** lấy theo nạp âm.
4. **Giờ Tý:** lúc 23:00–23:59, Can của giờ tính theo ngày hôm sau; ngày dương, ngày âm và quẻ vẫn theo ngày hiện tại.
5. **Bát Quái:** kim giờ chỉ vào một trong 8 quái trên vòng ngoài (chỉ dẫn theo hình học). Quẻ ở giữa là quẻ lập theo quy tắc 1, hai thứ này độc lập. Nút Tiên Thiên / Hậu Thiên chỉ đổi thứ tự vòng ngoài.
6. **La Kinh:** vòng 12 chi quay một vòng mỗi 24 giờ, vòng 24 tiết khí quay theo hoàng kinh Mặt Trời; mục hiện tại nằm dưới vạch chỉ ở đỉnh.

## Bốn mặt

| Mặt | Nội dung riêng |
|---|---|
| Ngũ Hành | 5 cung theo thứ tự tương sinh, cung đang vượng sáng, quầng màu nhẹ |
| Bát Quái | Nền gỗ mun, nét vàng đồng, 8 quái vẽ SVG, quạt chỉ theo kim giờ, quẻ ở giữa |
| La Kinh | 2 vòng đồng tâm quay, mờ phần nền, sáng trục hiện tại |
| Thủy Mặc | Sứ trắng, vòng mực, triện son ghi chi giờ, pha trăng, rất nhiều khoảng trống |

Bảng thông tin chung: Can Chi giờ + Hoàng/Hắc Đạo + hành; hình quẻ + tên + câu luận; thứ, ngày dương, ngày âm, ngày Can Chi, tiết khí, pha trăng.

## Cài đặt nhanh

Nút bánh răng (Lucide `Settings2`, có nhãn) hiện khi rê chuột hoặc focus bàn phím. Mở ngăn **thay chỗ bảng thông tin**, không che đồng hồ: chọn mặt, kim giây, Tiên/Hậu Thiên, độ đục. `Esc` để đóng.

## Ngoại lệ so với design system (ghi vào `design-system/pages/clock.md`)

| Quy tắc chung | Ngoại lệ của Đồng hồ | Lý do |
|---|---|---|
| Không đặt nút cài đặt trên mặt widget | Có nút bánh răng khi rê chuột | Bạn yêu cầu ngăn cài đặt nhanh |
| Không transition, không hiệu ứng lặp | Kim trôi, vòng quay, chuyển màu | Bạn yêu cầu đồng hồ cơ mượt |
| Không chữ dưới 11px | Tên tiết khí chưa tới trên mặt La Kinh dùng 8.5px, mờ | 24 tên phải vừa vòng; mục hiện tại và bảng thông tin vẫn ≥ 11px |

## Ngoài phạm vi

Chuông / báo giờ, âm thanh tích tắc, chọn hướng theo la bàn thật, xem quẻ theo câu hỏi của người dùng, thêm font hoặc thư viện mới.

## Tickets

| # | Goal | Files changed | Required Tests | Expected Output | Blocked by |
|---|---|---|---|---|---|
| 1 | Dữ liệu phong thủy đúng | `src-tauri/src/fengshui/*`, `commands.rs`, `lib.rs` | Can Chi giờ; mốc 23:00; 12 giờ Hoàng/Hắc Đạo; nạp âm 60; 64 quẻ không trùng, hào khớp quái trên dưới; ví dụ 10:10 11/12/2026 ra Phong Hỏa Gia Nhân; ranh giới tiết khí | `cargo test` xanh; bảng 64 câu luận để bạn rà | — |
| 2 | Cửa sổ Đồng hồ xuất hiện, kéo, ghim, ẩn hiện như widget khác | `config.rs`, `tray.rs`, `menu.rs`, `tauri.conf.json`, `capabilities/default.json`, `vite.config.ts`, `clock.html`, `src/clock/main.tsx`, `shared/types.ts`, `settings/panels.tsx`, `tests/e2e/*` | Cấu hình cũ nạp được; `sanitize` chặn giá trị lạ; e2e đủ 4 widget | `npm run check`, `npm run e2e` xanh | — |
| 3 | Đồng hồ mặt Thủy Mặc chạy mượt, có bảng thông tin | `src/clock/{App,Dial,Hands,InfoPlate,Hexagram,Moon,useClockInfo,geometry,tokens}`, `faces/Ink.tsx`, `design-system/pages/clock.md` | Góc kim theo giờ; hẹn gọi lại đúng mốc; tương phản token | Ảnh chụp app thật; kim không nhảy nấc | 1, 2 |
| 4 | Ngăn cài đặt nhanh đổi mặt, kim giây, hệ Bát Quái, độ đục | `QuickDrawer.tsx`, `config.rs` | Đổi áp ngay và còn sau khi mở lại; Esc, bàn phím | e2e xanh | 3 |
| 5 | Mặt Ngũ Hành | `faces/Elements.tsx`, `tokens.ts` | Cung sáng và màu đúng theo hành; 5 bộ đạt tương phản | Ảnh 5 hành | 3 |
| 6 | Mặt Bát Quái | `faces/Bagua.tsx` | Thứ tự Tiên/Hậu Thiên; quái được chỉ theo kim giờ | Ảnh 2 hệ | 3 |
| 7 | Mặt La Kinh | `faces/LuoPan.tsx` | Góc 2 vòng theo giờ và hoàng kinh | Ảnh; mục hiện tại ở đỉnh | 3 |
| 8 | Kiểm duyệt Impeccable, tài liệu, bộ cài | toàn bộ `src/clock`, `CHANGELOG.md`, `GLOSSARY.md`, `docs/`, `MASTER_PLAN.md` | Nền desktop sáng/tối; tỷ lệ 75% và 150%; đo CPU khi kim giây bật | Báo cáo audit có điểm; đã sửa lỗi P0/P1; có file setup | 4–7 |

## Rủi ro

- **CPU/GPU:** cửa sổ trong suốt vẽ lại liên tục khi kim giây trôi. Sẽ đo ở ticket 3; nếu tốn quá, phương án lùi là kim trôi ở 20–30 khung/giây.
- **Màn hình hẹp:** vị trí mặc định thứ 4 có thể ra ngoài màn 1366px; cần kẹp vào vùng làm việc.
- **Tính đúng:** quẻ và câu luận phụ thuộc trường phái; app ghi rõ phương pháp.
