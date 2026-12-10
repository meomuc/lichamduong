# LunarWidget - Design System

Widget nhỏ đặt trên desktop, người dùng liếc nhanh: súc tích, yên tĩnh, đọc được trên mọi hình nền. Chỉ giao diện sáng (mô phỏng giấy lịch). Token khai báo tại `src/shared/styles.css`; không dùng giá trị ngoài danh sách.

## Màu

| Token | Giá trị | Dùng cho |
|---|---|---|
| `paper` | `#FFFDF8` | nền widget |
| `surface` | `#F5F1E8` | thanh tiêu đề, vùng phụ |
| `line` | `#E5DFD2` | đường chia trang trí |
| `edge` | `#857D6D` | viền ô nhập, nút (≥ 3:1), thanh cuộn |
| `ink` | `#0F172A` | chữ chính |
| `muted` | `#475569` | chữ phụ (đạt AA trên `paper`, `surface`) |
| `navy` | `#1E3A8A` | ngày đang chọn, nút chính, focus, trạng thái bật |
| `gold` | `#8A5406` | Hoàng Đạo, giờ tốt, nhắc nhở |
| `red` | `#B91C1C` | Chủ Nhật, ngày lễ, mùng 1, rằm, lỗi |
| `green` | `#166534` | việc nên làm |

## Chữ

- Heading, số ngày: `Cambria, "Times New Roman", serif`.
- Body: `"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif`.
- Thang: `meta` 11, `body` 13, `title` 15, `day` 17, `display` 96. Không dùng chữ dưới 11px.

## Bố cục

- Spacing bội số 4px.
- Bo góc: widget `lg` 12px, nút và ô `md` 8px, dấu nhỏ `sm` 4px.
- Cửa sổ chừa lề trong suốt 8px; thẻ widget dùng `shadow-widget` (viền tối 1px + bóng) để tách khỏi hình nền.
- Thanh tiêu đề 40px, là vùng kéo, mang nội dung thật (tab, tháng, ngày) thay vì tên widget.
- Chia nhóm bằng đường kẻ `line` và khoảng cách; không lồng thẻ trong thẻ.

## Trạng thái và tương tác

- Đủ loading (skeleton tĩnh), empty, error (kèm nút thử lại), success.
- Hover, active đổi màu tức thì; không transition, không hiệu ứng lặp khi chạy nền. Ngoại lệ duy nhất: icon làm mới quay trong lúc đang tải.
- Focus: outline 2px `navy`. Nút bấm tối thiểu 24×24px.
- Icon: Lucide; nút chỉ có icon phải có `aria-label` và `title`.
