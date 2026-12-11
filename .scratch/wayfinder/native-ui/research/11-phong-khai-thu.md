# Phông khải thư đóng kèm (11/12/2026)

## Chọn: TW-Kai (全字庫正楷體), phiên bản 11508.01
- Nguồn chính thức: <https://www.cns11643.gov.tw/opendata/Fonts_Kai.zip> (57,8MB), file `TW-Kai-98_1.ttf` (36,9MB, mặt BMP).
- Giấy phép: chọn một trong Open Government Data License 1.0 hoặc SIL OFL 1.1 ([trang ủy quyền](https://www.cns11643.gov.tw/pageView.jsp?ID=59&la=1), và ghi ngay trong bảng `name` của phông). Chọn **OFL 1.1**: cho sửa, nhúng, phân phối; phải kèm bản quyền và toàn văn OFL.
- Ghi nguồn bắt buộc theo trang ủy quyền: "Ministry of Digital Affairs, the full repertoire, https://www.cns11643.gov.tw".
- Không thấy khai Reserved Font Name (trang ủy quyền và bảng `name`), nên giữ tên `TW-Kai` sau khi cắt.
- Cờ `fsType` của file là "preview & print"; OFL cấp quyền nhúng rộng hơn.
- Kiểu chữ chuẩn Đài Loan, cùng họ nét với DFKai-SB người dùng đã chọn ở ticket 04.

## Bỏ: LXGW WenKai TC
OFL 1.1 nhưng có tên dành riêng ("LXGW", 霞鶩): bản cắt gọn là bản sửa, phải đổi tên.

## Cắt gọn
- Công cụ: HarfBuzz qua gói npm `subset-font` (máy không có Python nên không dùng `pyftsubset`). `preserveNameIds` 0–14 để giữ dòng bản quyền.
- Tập chữ: quét mọi ký tự Hán trong `src/`, `src-tauri/src`, `src-tauri/data`: 85 chữ, phông đủ cả 85. Kết quả 82KB.
- Bản thật: commit file đã cắt vào repo kèm script sinh lại, và test báo lỗi khi mã có chữ Hán mà phông thiếu.

## Nhúng
- Slint 1.19: dòng `import "kai.ttf";` trong `.slint`, dùng `font-family: "TW-Kai"`.
- `resvg` 0.51 (mặt đồng hồ): `usvg::FontdbResolver` nạp cùng file bằng `load_font_data`.
- Đã thử (`../prototype-11/`): đổi tên file phông trên đĩa rồi chạy, chữ vẫn hiện đủ ở cả hai đường.
- Ký hiệu quẻ (☰ …) không phải chữ Hán, không nằm trong phông này.
