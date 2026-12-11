# MASTER PLAN

## 1. Metadata & Overview
- Mã: `lunar-widget` · Sản phẩm: Lịch Âm Dương (widget desktop Windows) · Trạng thái: MVP chạy được, chờ nghiệm thu.
- Tầm nhìn: xem lịch âm dương, thông tin ngày và nhắc ngày giỗ ngay trên màn hình nền.
- Nỗi đau: phải mở web để tra ngày âm; dễ quên ngày giỗ, lễ theo âm lịch.

## 2. Tech Stack & Architecture
- Tauri v2, Rust (`chrono`, `reqwest`, `scraper`), React 19, TypeScript, Tailwind v4, Lucide, Vite.
- `src-tauri/src/`: `lunar`, `xemngay/` (trang ngày và trang ngày tốt tháng), `reminders`, `worker`, `commands`, `state`, `storage`, `windows`, `tray`, `config`, `behavior`, `input`, `snap`, `menu`, `settings`, `win32`.
- `src/`: `shared/`, `calendar/`, `tearoff/`, `reminder/`, `settings/`.
- Sơ đồ: `.scratch/specs/lunar-widget-architecture.html`, `.scratch/specs/settings-architecture.html`, `.scratch/specs/personalize-architecture.html`.

## 3. Phased Roadmap
### Phase 1 - MVP
- [x] 3 widget đồng bộ, âm lịch offline, dữ liệu xemngay có cache
- [x] Nhắc nhở, thông báo, tray, nhớ vị trí, một instance
- [ ] Người dùng nghiệm thu menu khay và thông báo hiển thị
### Phase 2 - Expansion
- [x] Hệ thống cài đặt: cửa sổ Cài đặt, `settings.json`, lớp cửa sổ, khóa, bấm xuyên, hít mép, giao diện Tối/Trong mờ
- [x] Tự khởi động cùng Windows
- [x] Cá nhân hóa: cỡ chữ, màu, chiều cao theo nội dung, đánh dấu ngày tốt, icon nhắc nhở
- [x] Báo lịch hẹn bắt buộc tắt, Hôm nay/Sắp tới, khay thao tác nhanh
- [x] Đa theme: Giai đoạn 1 (khung, Mặc định, Lịch Bloc), Giai đoạn 2 (Thủy Mặc, Đạo Giáo)
- [x] Xem ngày theo tuổi (xemngay.com)
- [ ] Sao lưu / xuất nhắc nhở
### Phase 3 - Optimization
- [ ] Test giao diện tự động trong repo, ký số bộ cài

### Phase 4 - Giao diện native (thay Tauri bằng Slint)
Quyết định đã chốt: `.scratch/wayfinder/native-ui/map.md`, ADR 0005.
- [x] Chốt mọi quyết định kỹ thuật (13 ticket wayfinder)
- [x] Đặc tả `.scratch/specs/native-ui-spec.md`, sơ đồ `.scratch/specs/native-ui-architecture.html`
- [x] Chia 21 ticket `.scratch/native-ui/issues/` (STOP GATE 1 đã duyệt 12/12/2026)
- [ ] Ghi bản chuẩn âm lịch 1900–2199, tách `lunar-core`, app Tauri dùng lõi
- [ ] Vỏ Slint: 4 Widget, Cài đặt, Cửa sổ báo, khay, thông báo; theme Đơn giản, 3 mặt đồng hồ
- [ ] Kiểm thử, bộ nhớ riêng dưới 30MB, bộ cài NSIS, nâng cấp đè từ 1.3.0
- [ ] Xóa Tauri và React, phát hành

## 4. Current Active Focus
Phase 4: đã có đặc tả và 21 ticket giao diện native; ticket làm đầu tiên là 01 (bản chuẩn âm lịch, Cargo workspace). Bản Tauri chỉ sửa lỗi, không thêm tính năng.

Bản 1.3.0 (theme Thiền) đã đóng gói, chờ người dùng nghiệm thu. Hai nhóm ngày lễ, kỷ niệm (hiện ở Tờ lịch, Nhắc nhở chia 3 tab) đã làm xong mã, chưa đóng gói; bản native đầu có tính năng này.

Đợt 1.1.0 (chế độ màu, Thủy Mặc đen trắng, theme Mật Tông và Âm Dương) đã xong mã, còn đóng gói bộ cài và nghiệm thu. Đặc tả: `.scratch/specs/themes-v2-spec.md`.

Đợt tối ưu hiệu năng đã xong (ADR 0004); bản 1.1.0 chờ người dùng nghiệm thu.

Phase 2: bản 1.0.0 đã đóng gói, chờ người dùng nghiệm thu (STOP GATE 2). Trước khi công bố: quét thử mã QR; xác nhận quyền dùng nội dung xemngay.com và thuật toán âm lịch Hồ Ngọc Đức. Đặc tả: `.scratch/specs/release-spec.md`.

## 5. Progress Log
* [12/12/2026 - 01:07] | Phase: Giao diện native | Status: xong ticket 01
  - Hoàn thành: Cargo workspace, `lunar-core` giữ âm lịch và ngày lễ, bản chuẩn 1900–2199; app Tauri chạy như cũ. Phát hiện lỗi có sẵn: ngày âm 0 ở 7/5/2054 và 9/4/2062.
  - Tiếp theo: ticket 02 (lõi nhận phong thủy, nhắc nhở, cấu hình, file).
* [12/12/2026 - 00:58] | Phase: Giao diện native | Status: chia xong ticket
  - Hoàn thành: 21 ticket triển khai, phủ đủ 72 user story; mã nguồn app chưa đổi.
  - Tiếp theo: ticket 01, rồi 03, 04, 05 song song sau 02.
* [12/12/2026 - 00:36] | Phase: Giao diện native | Status: viết xong đặc tả
  - Hoàn thành: đặc tả và sơ đồ kiến trúc từ bản đồ wayfinder; mã nguồn app chưa đổi.
  - Tiếp theo: `/to-tickets`.
* [11/12/2026 - 23:04] | Phase: Giao diện native | Status: chốt xong quyết định chuyển sang Slint
  - Hoàn thành: 13 ticket wayfinder đã đóng, ADR 0005; mã nguồn app chưa đổi.
  - Tiếp theo: `/to-spec`, sơ đồ kiến trúc, `/to-tickets`.
* [11/12/2026 - 17:11] | Phase: Expansion | Status: bản 1.3.0
  - Hoàn thành: theme Thiền và mặt đồng hồ Pháp luân.
  - Tiếp theo: người dùng nghiệm thu; chờ lệnh mở lại yêu cầu ngày lễ.
* [11/12/2026 - 16:11] | Phase: Optimization | Status: bản 1.2.0
  - Hoàn thành: widget thu được về 316, đổi tên Nhắc nhở, lặp ngày/tuần/tháng.
  - Tiếp theo: người dùng nghiệm thu bản 1.2.0.
* [11/12/2026 - 14:37] | Phase: Optimization | Status: tối ưu hiệu năng
  - Hoàn thành: CPU lúc rảnh còn khoảng một phần ba, bộ cài và file chạy nhỏ hơn.
  - Tiếp theo: người dùng nghiệm thu bản 1.1.0.
* [11/12/2026 - 13:32] | Phase: Expansion | Status: hoàn thành 7 ticket giao diện 1.1.0
  - Hoàn thành: 6 theme, mỗi theme hai chế độ và màu nhấn riêng; sửa các lỗi review.
  - Tiếp theo: kiểm toán hiệu năng, đóng gói 1.1.0.
* [11/12/2026 - 10:55] | Phase: Expansion | Status: hoàn thành 8 ticket phát hành 1.0.0
  - Hoàn thành: nhiều mức báo hẹn, đồng hồ và ký hiệu theo theme, icon mới, trang Giới thiệu, menu khay, hồ sơ phát hành và bộ cài.
  - Tiếp theo: người dùng nghiệm thu; ký số bộ cài nếu công bố rộng.
* [11/12/2026 - 08:26] | Phase: Expansion | Status: hoàn thành widget Đồng hồ phong thủy
  - Hoàn thành: cửa sổ thứ 4, bộ tính phong thủy, 4 mặt đồng hồ, cài đặt nhanh.
  - Tiếp theo: người dùng nghiệm thu.
* [11/12/2026 - 00:46] | Phase: Expansion | Status: hoàn thành Xem ngày theo tuổi
  - Hoàn thành: nhập ngày sinh, tra xemngay.com, mục mới trên tờ lịch.
  - Tiếp theo: người dùng nghiệm thu.
* [11/12/2026 - 00:27] | Phase: Expansion | Status: hoàn thành đa theme Giai đoạn 2 và đánh dấu ngày
  - Hoàn thành: 4 theme, ô ngày tròn, dấu ngày xấu, thu gọn ngày tốt nhất.
  - Tiếp theo: Xem ngày theo tuổi.
* [11/12/2026 - 00:08] | Phase: Expansion | Status: hoàn thành H1-H4 (đa theme Giai đoạn 1)
  - Hoàn thành: Theme Engine, theme Mặc định và Lịch Bloc, audit, sửa lỗi cửa sổ báo.
  - Tiếp theo: Giai đoạn 2, theme Thủy Mặc và Đạo Giáo.
* [10/12/2026 - 23:48] | Phase: Expansion | Status: hoàn thành A1-A5
  - Hoàn thành: báo lịch hẹn bắt buộc tắt, danh sách hai mục, khay thao tác nhanh.
  - Tiếp theo: đa theme Giai đoạn 1.
* [10/12/2026 - 23:12] | Phase: Expansion | Status: hoàn thành P1-P7
  - Hoàn thành: ngày tốt trong tháng, chỉnh chữ và nền, chiều cao theo nội dung, icon nhắc nhở; đã kiểm trên bản release.
  - Tiếp theo: người dùng nghiệm thu; đặc tả báo lịch hẹn bắt buộc tắt.
* [10/12/2026 - 12:46] | Phase: Expansion | Status: hoàn thành S1-S9
  - Hoàn thành: hệ thống cài đặt và cửa sổ Cài đặt, đã kiểm trên bản release.
  - Tiếp theo: người dùng nghiệm thu.
* [10/12/2026 - 11:51] | Phase: MVP | Status: hoàn thành T1-T11
  - Hoàn thành: bản release qua 13/13 kịch bản đầu-cuối sau khi sửa lỗi khởi động và kết quả review.
  - Tiếp theo: người dùng nghiệm thu.

## 6. Out of Scope (Non-Goals)
Đồng bộ đám mây, tài khoản, nền tảng ngoài Windows, làm nhòe nền (blur) cho chế độ Trong mờ.

## 7. Global Acceptance Criteria
- Phase 1: 3 cửa sổ hiển thị và đồng bộ; ngày âm hiện không cần mạng; nhắc nhở báo đúng giờ; `cargo test`, `npm test` xanh.
- Phase 2: bật/tắt được khởi động cùng Windows; nhập lại bản sao lưu không mất dữ liệu.
- Phase 4: đủ chức năng của 1.3.0 với theme Đơn giản; bộ nhớ riêng dưới 30MB khi bật 4 Widget, rảnh một phút; âm lịch khớp bản chuẩn 1900–2199; nâng cấp đè giữ nhắc nhở, cài đặt, tự khởi động; `cargo test` và e2e xanh.
