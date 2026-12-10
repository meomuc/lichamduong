# LunarWidget - Design System

Chỉ giao diện sáng (mô phỏng giấy lịch). Token khai báo tại `src/shared/styles.css`; không thêm màu, font ngoài danh sách.

## Màu

| Token | Giá trị | Dùng cho |
|---|---|---|
| `paper` | `#FFFDF8` | nền widget |
| `surface` | `#F5F1E8` | nền ô, vùng phụ |
| `line` | `#E5DFD2` | viền |
| `ink` | `#0F172A` | chữ chính |
| `muted` | `#475569` | chữ phụ (đạt AA trên `paper`, `surface`) |
| `navy` | `#1E3A8A` | ngày đang chọn, nút chính, focus |
| `gold` | `#8A5406` | Hoàng Đạo, nhấn phụ |
| `red` | `#B91C1C` | Chủ Nhật, ngày lễ, mùng 1, rằm, lỗi |
| `green` | `#166534` | việc nên làm |

## Chữ

- Heading, số ngày: `Cambria, "Times New Roman", serif`.
- Body: `"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif`.
- Cỡ: 11 (chú thích), 13 (thân), 15 (tiêu đề), số ngày tờ lịch 112.

## Bố cục

- Lưới 4/8pt. Bo góc cửa sổ 14px, ô và nút 8px. Viền 1px `line`, không đổ bóng ngoài cửa sổ.
- Thanh tiêu đề cao 36px, là vùng kéo (`data-tauri-drag-region`).

## Trạng thái và tương tác

- Đủ loading (skeleton), empty, error (kèm nút thử lại), success.
- Focus nhìn thấy được: outline 2px `navy`. Hover 150ms. Tôn trọng `prefers-reduced-motion`.
- Icon: Lucide; nút chỉ có icon phải có `aria-label` và `title`.
