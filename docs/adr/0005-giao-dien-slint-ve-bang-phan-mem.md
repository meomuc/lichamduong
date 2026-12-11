# 0005: Giao diện native bằng Slint, vẽ bằng phần mềm

Ngày: 11/12/2026. Trạng thái: chấp nhận.

## Bối cảnh
Chuyển khỏi Tauri/WebView2/React sang Rust thuần. Bắt buộc: bộ nhớ riêng dưới 30MB khi bật cả 4 Widget, rảnh một phút. Chỉ nhắm Windows.

## Quyết định
- Slint 1.19, backend winit, bộ vẽ phần mềm.
- Dùng giấy phép Royalty-free của Slint, ghi công bằng `AboutSlint`.
- Chữ giao diện dùng phông hệ thống. Chữ Hán dùng một phông khải thư giấy phép mở đóng kèm.

## Bằng chứng
- 4 cửa sổ trong suốt: bộ vẽ phần mềm 9,5MB, femtovg 64–103MB.
- 4 Widget có chữ Việt và chữ Hán: 7,2MB sau 60 giây rảnh.
- Gõ tiếng Việt bằng UniKey trong ô nhập đúng (người dùng tự thử).

## Hệ quả
Bộ vẽ phần mềm 1.19.1 không xoay, co giãn phần tử và bỏ qua bóng đổ trong, nên vài hiệu ứng khác bản web. Slint không có chữ dọc: xếp từng chữ. Nâng phiên bản Slint phải đo lại.
