# Đặc tả: Hệ thống cài đặt và cửa sổ Settings (bản nháp)

Ngày lập: 10/12/2026. Trạng thái: chờ duyệt (Stop Gate 1). Sơ đồ: `settings-architecture.html`.

## 1. Hiện trạng

| Việc | Đang làm ở đâu | Thay đổi |
|---|---|---|
| Vị trí, kích thước | plugin `window-state` (`lib.rs`, `worker.rs`) | thay bằng config; đọc `.window-state.json` một lần để chuyển đổi |
| Ghim trên cùng | `pinned.json` (`windows.rs`) | gộp vào config, chuyển đổi một lần |
| Hiện/ẩn | không lưu, mở app là hiện cả 3 | lưu theo widget |
| Kéo thả | `data-tauri-drag-region` (`WidgetFrame.tsx`) | tắt khi khóa vị trí |
| Màu | token cố định, chỉ giao diện sáng | token đổi theo theme và accent |

## 2. File cấu hình `%APPDATA%\vn.lunarwidget.desktop\settings.json`

```json
{
  "version": 1,
  "general": { "snap": true, "snapDistance": 12 },
  "appearance": { "theme": "light", "accent": "#1e3a8a" },
  "widgets": {
    "calendar": {
      "visible": true,
      "layer": "normal",
      "locked": false,
      "clickThrough": false,
      "opacity": 100,
      "hoverOpacity": null,
      "scale": 100,
      "x": 40, "y": 40,
      "width": 436, "height": 536
    },
    "tearoff": {},
    "reminder": {}
  }
}
```

- `theme`: `light` | `dark` | `glass`. `layer`: `desktop` | `normal` | `top`.
- `hoverOpacity: null` là tắt "rõ lên khi di chuột".
- `x, y` là pixel vật lý; `width, height` là pixel logic ở scale 100%.
- Khởi động cùng Windows không lưu trong file: đọc thẳng từ registry để không lệch.

Quy tắc:
1. Mỗi thay đổi = đọc file trên đĩa, vá đúng trường đổi, ghi nguyên tử. Nhờ vậy sửa tay không bị ghi đè.
2. Giá trị ngoài khoảng được kẹp lại (opacity 10-100, scale 75-150); trường thiếu lấy mặc định.
3. File sai cú pháp: giữ cấu hình đang chạy, không ghi đè, báo lỗi trong Settings.
4. Cửa sổ nằm ngoài mọi màn hình được kéo về màn hình chính.
5. "Reload" đọc lại và áp dụng ngay. Không tự theo dõi file.

Chọn JSON thay TOML: không thêm thư viện, và tự lưu sẽ làm mất chú thích của TOML.

## 3. Module mới

| File | Vai trò |
|---|---|
| `src-tauri/src/config.rs` | schema, kẹp giá trị, vá, chuyển đổi dữ liệu cũ |
| `src-tauri/src/behavior.rs` | áp cấu hình lên cửa sổ (lớp, khóa, scale, hiện/ẩn) |
| `src-tauri/src/snap.rs` | tính vị trí hít mép (hàm thuần) |
| `src-tauri/src/input.rs` | theo dõi Alt và con trỏ cho click-through, hover |
| `src-tauri/src/win32.rs` | gọi Windows API, gom mọi `unsafe` |
| `src/shared/useConfig.ts`, `theme.ts` | nhận `config-changed`, tính token màu |
| `settings.html`, `src/settings/` | cửa sổ Settings |

Luồng: UI hoặc menu gọi `update_config(patch)` -> ghi file -> áp lên cửa sổ -> phát `config-changed`.

## 4. Quyết định kỹ thuật

| Tính năng | Cách làm | Ghi chú |
|---|---|---|
| Pin to Desktop | gán cửa sổ desktop làm owner (`SetWindowLongPtrW`) | **chưa kiểm chứng trên build 26200, làm thử trước (S1)** |
| Click-through + Alt | `set_ignore_cursor_events`; thăm dò phím Alt 100ms, chỉ khi có widget bật | tray luôn tắt được click-through |
| Opacity, hover | CSS trong webview; widget click-through thì dùng vị trí con trỏ | |
| Scale | `set_zoom` + đổi kích thước cửa sổ | |
| Snap | khi thả chuột: hít mép thẻ (trừ lề 8px) vào mép màn hình và widget khác | |
| Menu chuột phải | menu gốc Windows (`popup_menu`); ô nhập giữ menu copy/paste | |
| Glass | nền mờ trong suốt, **không làm nhòe** hình nền | acrylic thật sẽ phủ cả lề và làm vuông góc |
| Accent | vài màu sẵn + ô nhập mã; tự chỉnh độ sáng để chữ đạt 4.5:1 | |
| Khởi động cùng Windows | thêm `tauri-plugin-autostart` | |
| Windows API | thêm `windows-sys` (đã có sẵn gián tiếp trong Cargo.lock) | |

## 5. Giao diện Settings (Impeccable)

Cửa sổ riêng 720x540 có thanh tiêu đề Windows, mở từ tray hoặc menu chuột phải; widget không thêm nút nào.

- Cột trái: **Chung**, **Widget**, **Giao diện**.
- Chung: khởi động cùng Windows, hít mép, Mở file cấu hình, Reload.
- Widget: chọn 1 trong 3; hiện, lớp, khóa, click-through, opacity, rõ khi di chuột, scale.
- Giao diện: chế độ màu, màu nhấn.
- Toggle switch, slider kèm số %, mỗi dòng "nhãn + mô tả ngắn / điều khiển"; thao tác bàn phím được.

## 6. Giả định (sửa nếu sai)

1. Theme và màu nhấn dùng chung; opacity, hover, scale riêng từng widget.
2. Giữ nút ghim và ẩn hiện có trên widget; nút ghim chuyển giữa `normal` và `top`.
3. Cửa sổ Settings theo cùng theme với widget.

## 7. Ticket

| # | Goal | Files | Required tests | Expected output | Blocked by |
|---|---|---|---|---|---|
| S1 | Biết chắc cách Pin to Desktop có sống sau Win+D | `win32.rs` (thử) | thử thật trên máy | kết luận dùng được hay phải đổi cách | không |
| S2 | Cấu hình lưu một chỗ, giữ dữ liệu cũ | `config.rs`, `lib.rs`, `windows.rs`, `worker.rs` | mặc định, kẹp, vá giữ sửa tay, file hỏng, chuyển đổi | `settings.json`; bỏ `window-state` | không |
| S3 | Lớp, khóa, scale, hiện/ẩn theo widget | `behavior.rs`, `win32.rs` | ánh xạ config sang thao tác; kéo về màn hình | áp ngay, nhớ sau khi mở lại | S1, S2 |
| S4 | Click-through, Alt, hover | `input.rs` | máy trạng thái Alt/con trỏ | giữ Alt bấm được | S3 |
| S5 | Hít mép | `snap.rs` | mép màn hình, giữa widget, ngoài ngưỡng, nhiều màn hình | thả chuột là hít | S2 |
| S6 | Theme, accent, opacity | `styles.css`, `theme.ts`, `WidgetFrame.tsx` | tương phản accent >= 4.5 ở cả 3 theme | đổi tức thì | S2 |
| S7 | Cửa sổ Settings | `settings.html`, `src/settings/` | điều khiển gửi đúng patch; không tràn chữ | đủ mục 5 | S3, S6 |
| S8 | Menu chuột phải, tray, khởi động cùng Windows | `tray.rs`, `menu.rs` | kiểm tra tay | mở Settings, khóa, ẩn | S3 |
| S9 | Kiểm chứng toàn bộ, bộ cài mới | tài liệu | kịch bản đầu-cuối, chụp màn hình | báo cáo kèm số liệu | S4-S8 |

## 8. Rủi ro

- Pin to Desktop dựa vào hành vi không có tài liệu chính thức của Windows; bản cập nhật sau có thể làm hỏng.
- Thử Win+D sẽ thu nhỏ mọi cửa sổ trên máy trong chốc lát.
- `MASTER_PLAN.md` đang ghi "giao diện tối" là ngoài phạm vi; duyệt đặc tả này là bỏ mục đó.

## Điều chỉnh khi triển khai
- Gắn desktop không dùng `set_always_on_bottom` mà đẩy xuống đáy một lần (ADR 0002).
- Chặn menu Alt của Windows trên cửa sổ app.
- Chuyển đổi vị trí cũ theo tỉ lệ của màn hình chứa widget, không theo màn hình chính.
