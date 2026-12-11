---
label: wayfinder:map
---

# Bản đồ: giao diện native thay Tauri

## Destination

Một đặc tả đã chốt mọi quyết định để chuyển Widget Lịch Âm Dương từ Tauri/WebView2/React sang Rust thuần với Slint, sẵn cho `/to-spec` và `/to-tickets`. Bản đồ chỉ quyết định, không viết app mới; prototype bỏ đi thì được.

## Notes

Đã chốt khi đặt đích (11/12/2026):
- Bản native đầu đủ chức năng hiện có: 4 Widget, cửa sổ Cài đặt, Cửa sổ báo, khay, thông báo.
- Bản đầu chỉ có theme Đơn giản và một số Mặt đồng hồ; ai đang dùng theme khác tạm về Đơn giản.
- Giữ bố cục, màu, chữ theo `design-system/MASTER.md`; chấp nhận khác ở bóng đổ trong, hiệu ứng xoay, làm mượt.
- Bộ nhớ riêng dưới 30MB là bắt buộc: bật cả 4 Widget, rảnh một phút, không mở Cài đặt hay Cửa sổ báo.
- Slint 1.19, vẽ bằng phần mềm, giấy phép miễn phí kèm ghi công Slint. Viết ADR sau khi ticket 04 đạt.
- Nâng cấp đè lên 1.3.0, giữ nhắc nhở, cài đặt, tự khởi động.
- Bản Tauri chỉ sửa lỗi, không thêm tính năng.

Số đo prototype 4 cửa sổ trong suốt: phần mềm 9,5MB, CPU 1,8% (kim 60 nhịp); femtovg 64–103MB. Bộ vẽ phần mềm 1.19.1 không xoay, co giãn phần tử (`rotate`, `scale` còn TODO), bỏ qua bóng đổ trong; `Path` vẽ được.

Kỹ năng cho mỗi phiên: `grilling` + `domain-modeling`; `prototype` cho ticket prototype; thay đổi giao diện dùng Impeccable. Giao tiếp tiếng Việt.

Ticket: thư mục `tickets/`. Cách thao tác: `docs/agents/issue-tracker.md`.

## Decisions so far

<!-- một dòng cho mỗi ticket đã đóng -->

- [Mặt đồng hồ nào có trong bản đầu](tickets/08-mat-dong-ho-ban-dau.md): Tối giản, La Kinh, Pháp luân; mặt khác hiện Tối giản và vẫn giữ lựa chọn.
- [Kiểm thử thay cho test web](tickets/09-kiem-thu.md): `cargo test`, bản chuẩn âm lịch 1900–2199, smoke e2e qua UI Automation, đo dưới 30MB.
- [Chuyển dữ liệu và thời điểm gỡ Tauri](tickets/10-cat-chuyen.md): giữ nguyên định dạng dữ liệu; gỡ Tauri sau nghiệm thu; bộ cài NSIS viết tay.
- [Bàn phím và trình đọc màn hình đạt tới đâu](tickets/12-ban-phim-va-trinh-doc-man-hinh.md): đạt; bắt buộc ngang bản web.
- [Độ đậm layered khi gắn desktop và bấm xuyên](tickets/13-do-dam-khi-gan-desktop.md): đạt, miễn là đặt lại Độ đậm sau mọi lần đổi cờ cửa sổ.
- [Phông khải thư nào đóng kèm, cắt gọn ra sao](tickets/11-phong-khai-thu.md): TW-Kai (OFL), cắt còn 85 chữ, 82KB; hiện đúng qua Slint và `resvg`.
- [Theme Đơn giản trên Slint đạt đến đâu](tickets/07-theme-don-gian-tren-slint.md): giao diện được chấp nhận; theme là dữ liệu đẩy vào `global Theme`; Độ đậm làm bằng cửa sổ layered, vì `opacity` của Slint làm chữ nhạt.
- [Chia mã giữa lõi và giao diện](tickets/06-chia-ma-loi-va-giao-dien.md): `lunar-core` giữ mọi thứ không vẽ, không gọi Windows, và được rút ra trước cho app Tauri dùng; một trạng thái trên luồng giao diện thay IPC.
- [Vẽ mặt đồng hồ khi không xoay được phần tử](tickets/05-ve-mat-dong-ho.md): `resvg` dựng mặt thành ảnh, kim là `Path` của Slint; đo 6,1MB, CPU 1,6% một nhân.
- [Gõ tiếng Việt và hiện chữ Hán trong Slint](tickets/04-tieng-viet-va-chu-han.md): UniKey và chữ đạt, 4 Widget 7,2MB; chữ giao diện dùng phông hệ thống, chữ Hán dùng khải thư mở đóng kèm; đã viết [ADR 0005](../../../docs/adr/0005-giao-dien-slint-ve-bang-phan-mem.md).
- [Nâng cấp đè lên bản 1.3.0](tickets/03-nang-cap-de-len-1-3-0.md): giữ tên sản phẩm, identifier, tên file chạy thì đè sạch và giữ dữ liệu; phải xử lý việc mất mục tự khởi động.
- [Thay các plugin Tauri bằng gì](tickets/02-thay-plugin-tauri.md): khay của Slint, toast qua `tauri-winrt-notification`, `ureq` thay `reqwest`, một bản chạy và tự khởi động viết bằng Win32; ghi công bằng `AboutSlint`.
- [Cửa sổ Slint trên Windows làm được những gì app đang cần](tickets/01-cua-so-slint-tren-windows.md): làm được đủ qua Slint, winit và Win32; tự viết hít mép; bán trong suốt chạy đúng trên máy này.

## Not yet specified

Không còn: mọi ticket đã đóng ngày 11/12/2026, sẵn cho `/to-spec`.

## Out of scope

- Sáu theme còn lại (Lịch Bloc, Thủy Mặc, Đạo Giáo, Mật Tông, Âm Dương, Thiền): làm sau bản native đầu.
- Tính năng mới, gồm sao lưu nhắc nhở. (Sửa 12/12/2026: ngày lễ, kỷ niệm đã có trong app hiện tại nên thuộc bản đầu.)
- Nền tảng ngoài Windows.
- Viết mã app mới: thuộc bước sau đặc tả.
