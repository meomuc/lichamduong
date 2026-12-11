# Issue tracker

Chưa có remote. Ticket ghi tại `.scratch/specs/lunar-widget-spec.md`.

## Wayfinding operations

Tracker là file markdown cục bộ, mỗi nỗ lực một thư mục `.scratch/wayfinder/<tên>/`.

- **Bản đồ:** `map.md`.
- **Ticket con:** `tickets/NN-<slug>.md`, đầu file có `title`, `label`, `status` (`open`/`closed`), `assignee`, `blocked-by`.
- **Nhận việc:** ghi `assignee` trước khi làm.
- **Frontier:** ticket `open`, chưa có `assignee`, mọi số trong `blocked-by` đã `closed`; lấy theo thứ tự số.
- **Đóng:** thêm mục `## Resolution` cuối ticket, đổi `status: closed`, thêm một dòng vào "Decisions so far" của bản đồ.
- **Tài sản nghiên cứu:** `research/<tên>.md` (không tạo nhánh vì chưa có remote).
