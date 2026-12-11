---
title: Chuyển dữ liệu và thời điểm gỡ Tauri
label: wayfinder:grilling
status: closed
assignee: claude
blocked-by: ["03", "06"]
---

## Question

Bản mới đọc `settings.json`, `reminders.json`, cache cũ ra sao (gồm theme và mặt đồng hồ chưa có), quay lại bản cũ được không, và mã Tauri, React bị gỡ vào lúc nào để app luôn chạy được trong lúc chuyển? Bộ cài làm bằng gì khi đã gỡ Tauri: bộ đóng gói của Tauri có đóng gói được file chạy không dùng Tauri không, hay giữ `installer.nsi` đã sinh làm NSIS viết tay (xem kết quả ticket 03)?

## Resolution

Chốt với người dùng ngày 11/12/2026.

- **Dữ liệu:** đọc thẳng `settings.json`, `reminders.json`, cache bằng kiểu của lõi; không đổi định dạng, không chạy chuyển đổi, nên cài lại 1.3.0 vẫn đọc được. Trạng thái mới chỉ ghi vào `ui-state.json` (ticket 06).
- **Theme, mặt chưa có:** hiện Đơn giản / Tối giản, giữ nguyên giá trị đã lưu.
- **Gỡ Tauri:** giữ `src-tauri` và React chạy được (chỉ sửa lỗi) cho tới khi bản native đạt nghiệm thu, rồi xóa một lần trước khi phát hành, và đổi tên file chạy về `lunar-widget.exe`.
- **Bộ cài:** file NSIS viết tay trong repo, dựa trên `installer.nsi` đang sinh. Giữ `productName`, `identifier`, cài theo người dùng, tên file chạy (ticket 03); không để mất mục tự khởi động khi nâng cấp; dọn file chạy cũ và để nguyên dữ liệu.
- Không thử bộ đóng gói của Tauri hay cargo-packager.
- **Cần kiểm khi triển khai:** chạy nâng cấp thật từ 1.3.0 (cả hai lựa chọn ở trang cài lại), và bản `makensis` nào dùng để build.
