# Issue tracker

Chưa có remote. Ticket triển khai của đặc tả cũ ghi trong file đặc tả (ví dụ `.scratch/specs/lunar-widget-spec.md`). Đặc tả giao diện native: mỗi ticket một file `.scratch/native-ui/issues/NN-<slug>.md`, đầu file có `Status`, `Blocked by`, `Blocks`; làm theo số thứ tự, ticket chỉ bắt đầu khi mọi ticket trong `Blocked by` đã xong.

## Wayfinding operations

Tracker là file markdown cục bộ, mỗi nỗ lực một thư mục `.scratch/wayfinder/<tên>/`.

- **Bản đồ:** `map.md`.
- **Ticket con:** `tickets/NN-<slug>.md`, đầu file có `title`, `label`, `status` (`open`/`closed`), `assignee`, `blocked-by`.
- **Nhận việc:** ghi `assignee` trước khi làm.
- **Frontier:** ticket `open`, chưa có `assignee`, mọi số trong `blocked-by` đã `closed`; lấy theo thứ tự số.
- **Đóng:** thêm mục `## Resolution` cuối ticket, đổi `status: closed`, thêm một dòng vào "Decisions so far" của bản đồ.
- **Tài sản nghiên cứu:** `research/<tên>.md` (không tạo nhánh vì chưa có remote).
