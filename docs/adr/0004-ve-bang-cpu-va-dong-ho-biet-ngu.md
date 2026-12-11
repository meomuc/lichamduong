# 0004. Vẽ bằng CPU, đồng hồ biết ngủ

Ngày: 11/12/2026. Trạng thái: chấp nhận.

## Bối cảnh
Lúc rảnh app tốn khoảng 12–15% một nhân CPU, gần hết do đồng hồ: ba kim là ba hoạt ảnh chạy liên tục, bắt trình duyệt vẽ theo tần số quét màn hình (đo trên máy 164 Hz). Ẩn widget cũng không giảm vì WebView2 vẫn coi trang là đang hiện. Người dùng muốn giữ kim giây chạy mượt.

## Quyết định
1. Kim giờ và phút chỉ đặt góc (làm tròn nửa độ), không chạy hoạt ảnh.
2. Kim giây chạy 60 nhịp mỗi giây trên một lớp chỉ rộng bằng cây kim.
3. Rust báo đồng hồ "ngủ" khi widget bị tắt hoặc cửa sổ đang làm việc phủ kín nó; lúc đó dừng kim giây và đồng hồ đếm.
4. Mọi cửa sổ dùng `--disable-gpu` (qua `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`).

## Số đo (bản preview, 4 widget, % một nhân)

| Cách | CPU |
|---|---|
| Trước (trôi mượt, có GPU) | 14,7% |
| 60 nhịp, lớp nhỏ, có GPU | 6,0% |
| 60 nhịp, lớp nhỏ, không GPU | 5,0% |

Không GPU còn bớt khoảng 85 MB bộ nhớ riêng.

## Hệ quả
- `--disable-gpu` chỉ có lợi khi lớp chuyển động nhỏ. Thêm hoạt ảnh phủ rộng (cả mặt đồng hồ, cả widget) sẽ đắt hơn so với có GPU: đo lại trước khi thêm.
- "Bị che" chỉ xét cửa sổ đang làm việc. Bị che bởi cửa sổ khác thì đồng hồ vẫn chạy. Desktop và cửa sổ phủ kiểu layered hoặc bấm xuyên không tính là che. Cửa sổ trong suốt kiểu khác (DirectComposition) vẫn bị tính là che, nên đồng hồ có thể đứng khi còn nhìn thấy.
- Đo lại khi đổi cách vẽ đồng hồ.

## Ghi chú về số đo

Các số ở trên đo bằng script tạm có tính cả tiến trình đang đo (thừa khoảng 64 MB), chỉ dùng để so các phương án với nhau. Số đúng, đo bằng `npm run measure` trên cùng máy: đang hiện 15,1% → 4,6% CPU, 378 → 250 MB; ẩn cả bốn widget 15,3% → 0,3%, 376 → 232 MB.
