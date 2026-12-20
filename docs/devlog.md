# Devlog

### [18/12/2026 - 17:30] - Task: Công việc: widget và cửa sổ quản lý (Cấp: XL)
* **1. Thay đổi:**
  - Module/thư mục: `crates/core` (`tasks.rs`, `session/tasks.rs`), `crates/app` (`app/tasks.rs`, `ui/tasks.slint`)
  - File tạo/sửa: `tasks.rs` (mô hình, kiểm tra, lặp lại, nhắc giờ, `TaskStore` ghi `tasks.json`); `session/tasks.rs` (bộ lọc, view widget và cửa sổ quản lý, thao tác); `session/alarms.rs` (việc vào hàng đợi báo, mã `cong-viec:`); `config.rs` (khóa widget `tasks`, mặc định ẩn); `tray_menu.rs`, `menu_action.rs` (mục "Quản lý công việc…"); `settings_view.rs`; `app.rs` (trường và nối vào `apply`).
  - Dependencies: Không
* **2. Quyết định cốt lõi:** dữ liệu lưu cục bộ `tasks.json`, ghi tạm rồi đổi tên; file hỏng thì khóa ghi, không ghi đè. Việc lặp lại chỉ đánh dấu xong theo từng ngày (`doneDates`). Nhắc theo mức trước giờ hẹn (0, 10, 30, 60 phút, 1 ngày); việc không có giờ nhắc lúc 09:00. Cửa sổ quản lý là cửa sổ thường có khung hệ điều hành, dùng `TasksWindow`; form chi tiết là trạng thái giao diện, Rust chỉ đổ lại khi chọn việc khác.
  - Lệch khỏi mockup: mockup ghi "1 ngày trước, 09:00", thực tế là các mức trước giờ hẹn; việc không có giờ dùng 09:00 làm giờ nhắc.
* **3. Kiểm chứng:** `npm run check` đạt (core 330 test, app 56 test, clippy `-D warnings`, fmt). Test đỏ trước khi viết mã: 12 test `tasks` lúc đầu đều panic `unimplemented!`. Chụp bản release (`target\release\lunar-widget.exe`) có dữ liệu mẫu: widget hiện Quá hạn và Hôm nay; cửa sổ quản lý hiện sidebar, danh sách, chi tiết.
* **4. Rủi ro / cần review:** chưa có e2e cho cửa sổ Công việc; chưa thử trên Windows 10. Chưa kiểm ở 375px (cửa sổ desktop, không áp dụng). Cửa sổ quản lý chưa có chế độ đổi tên danh sách hay thẻ; chỉ lọc theo danh sách và thẻ đã có. `notified` giữ tối đa 200 mục mỗi việc.

### [15/12/2026 - 12:24] - Task: Biểu tượng khay hiện sẵn sau khi cài (Cấp: S)
* **1. Thay đổi:**
  - Module/thư mục: `crates/app`, `scripts/installer`
  - File tạo/sửa: `win.rs` (`pin_tray_icon`), `main.rs` (`pin_tray_icon_once`), `installer.nsi` (tự mở app khi cài im lặng)
  - Dependencies: Không (thêm `RegEnumKeyExW`, `RegOpenKeyExW` của `windows-sys`)
* **2. Quyết định cốt lõi:** đặt `IsPromoted=1` ở `Control Panel\NotifyIconSettings` cho mục có `ExecutablePath` là file đang chạy; chỉ bản đã cài (có `uninstall.exe`), chỉ một lần (dấu `tray-pinned`).
* **3. Kiểm chứng:** test dùng khóa thử, đỏ trước khi sửa; `npm run check` đạt (core 312, app 56).
* **4. Rủi ro / cần review:** cách này không chính thức; Windows có thể đổi. Chưa thử trên máy Windows 10.

### [15/12/2026 - 11:30] - Task: Ghép chuông ngày lễ vào nhánh theme (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `crates/core`, `tests/e2e/native`, `design-system`
  - File tạo/sửa: ghép thay đổi chưa commit của nhánh `claude/cai-dat-nhac-ngay-le-d1ad4e`; phần `session.rs` chuyển vào `session.rs`, `session/alarms.rs`, `session/tests.rs`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** ghép ba chiều với gốc `aaf7030`; không commit, không đụng worktree nguồn.
* **3. Kiểm chứng:** `npm run check` đạt (core 312, app 55); `npm run e2e` 142 đạt, 2 lỗi Hít mép ở `layout`, chạy riêng hai lượt đều đạt.
* **4. Rủi ro / cần review:** chưa thử đổ chuông thật lúc 07:00; ngày lễ đã tắt chỉ được nhớ trong phiên chạy.

### [14/12/2026 - 10:25] - Task: App sập khi chọn Ẩn widget từ menu chuột phải (Cấp: S)
* **1. Thay đổi:**
  - Module/thư mục: `crates/app`, `tests/e2e/native`
  - File tạo/sửa: `app.rs` (`choose_later`), `menu.e2e.mjs`, `uia.mjs` (`menu`), `run.mjs`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** Slint 1.19 còn mượn menu ngữ cảnh khi gọi callback; hủy cửa sổ ngay lúc đó panic `RefCell already borrowed`. Mọi lệnh từ cửa sổ widget được hoãn một lượt vòng lặp.
* **3. Kiểm chứng:** e2e mới đỏ trước khi sửa; `npm run check` đạt (core 303, app 55); `npm run e2e` 141 đạt, 0 lỗi (một lượt trước đó dừng ở bước cuộn tìm nút chọn màu, chạy lại thì đạt).
* **4. Rủi ro / cần review:** menu khay chỉ được kiểm qua `--do`, chưa bấm menu khay thật; bước cuộn trong e2e Cài đặt chưa ổn định.

### [14/12/2026 - 08:50] - Task: Tranh mặt đồng hồ theme Công Bút tràn khỏi vòng tròn (Cấp: S)
* **1. Thay đổi:**
  - Module/thư mục: `crates/app`
  - File tạo/sửa: `assets/themes/qinglu-clock.svg` (đổi id vùng cắt), `face.rs` (test)
  - Dependencies: Không
* **2. Quyết định cốt lõi:** `clipPath` và một `linearGradient` trùng id `a1c` nên resvg bỏ vùng cắt.
* **3. Kiểm chứng:** test điểm ngoài vòng tròn phải trong suốt cho bốn theme vẽ tranh, đỏ trước khi sửa; `npm run check` đạt (core 303, app 55); ảnh bản release đã cắt đúng.
* **4. Rủi ro / cần review:** Không.

### [13/12/2026 - 23:30] - Task: Sửa 5 lỗi LOW từ lượt review Rust (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `crates/core`, `crates/app`, `tests/e2e/native`
  - File tạo/sửa: `config.rs` (`import_previous`), `main.rs`, `win.rs` (`scale_at`, `autostart_result`, hộp chọn màu ở luồng riêng), `app/alarm.rs` (`open_all`), `app/settings.rs`; tách `session.rs` thành `session/`, `theme.rs` thành `theme/`, phần vẽ ra `app/paint.rs`, `layout::scaled_about`; xóa mã chết trong `layout.rs`
  - Dependencies: Không (thêm feature `Win32_UI_HiDpi` của `windows-sys`)
* **2. Quyết định cốt lõi:** `config::migrate` không phải mã chết: bản native đã bỏ mất lời gọi của bản Tauri, nay nối lại trước `Session::open`. Tách file chỉ chuyển mã.
* **3. Kiểm chứng:** 3 test đỏ trước khi sửa; `npm run check` đạt (core 303, app 54); `npm run e2e` 129 đạt, 0 lỗi, thêm bước mở hộp chọn màu.
* **4. Rủi ro / cần review:** `app.rs` (658 dòng) còn hàm `start_resize` và `push_art` dài hơn 50 dòng; chưa chạy `code-review`.

### [13/12/2026 - 23:10] - Task: Sửa 4 lỗi MEDIUM còn lại và build bản release (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `crates/core`, `crates/app`
  - File tạo/sửa: `session.rs` (`tick`, `open`, `changes_since`), `reminders.rs` (`LunarMemo`), `calendar.rs`, `lunar.rs` (bộ đếm chỉ khi test), `app/jobs.rs` (`Queue`, tối đa 2 luồng tải)
  - Dependencies: Không
* **2. Quyết định cốt lõi:** mỗi lượt dựng danh sách dùng chung một bảng nhớ ngày âm; hàng đợi tải ưu tiên đợt mới nhất; luồng tải panic vẫn trả chỗ.
* **3. Kiểm chứng:** 8 test mới hoặc sửa đỏ trước khi sửa (đổi lịch 46.536 lần, nay tối đa 700); `npm run check` đạt (core 304, app 52); `npm run e2e` 127 đạt, 0 lỗi.
* **4. Rủi ro / cần review:** còn 5 lỗi LOW từ lượt review; chưa chạy `code-review`.

### [13/12/2026 - 22:43] - Task: Sửa 5 lỗi từ lượt review Rust (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `crates/core`, `crates/app`
  - File tạo/sửa: `main.rs` (`windows_subsystem`), `reminders.rs` (`notice`, BOM), `session.rs` (`update_config`, `diff`), `settings_view.rs` (`config_warning`), `app/settings.rs` (ảnh thẻ dựng một lần)
  - Dependencies: Không
* **2. Quyết định cốt lõi:** thay đổi đã có trong bộ nhớ thì vẫn trả `Changes` để vẽ lại; lỗi file hiện ở Cài đặt, không chỉ `eprintln!`.
* **3. Kiểm chứng:** 4 test mới đỏ trước khi sửa; `npm run check` đạt (core 301, app 49); `npm run e2e` 127 đạt, 0 lỗi; PE header bản release: subsystem 2.
* **4. Rủi ro / cần review:** ảnh thẻ theme không có test riêng; còn 4 lỗi MEDIUM (4, 6, 8, 9) và 5 LOW từ lượt review chưa sửa.

### [13/12/2026 - 22:03] - Task: Đồng hồ, hộp thoại theme Thiền và Đình Làng; ảnh thẻ theme (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `crates/app`
  - File tạo/sửa: `skins.rs` (`dialog`, `card`), `assets/themes/` (tranh zen, bloc, thẻ), `face.rs`, `fonts.rs` (Palatino, Times), `theme.rs` (`dialog_paint`), `app.rs`, `app/clock.rs`, `app/settings.rs`, `ui/alarm.slint`, `ui/clock.slint`, `ui/settings.slint`, `ui/theme.slint` (`AlarmLook`)
  - Dependencies: Không
* **2. Quyết định cốt lõi:** hộp thoại không nền khai bằng dữ liệu (`skins::dialog`), một file Slint cho bốn theme; mặt Pháp luân của Thiền được thay bằng tranh đã duyệt.
* **3. Kiểm chứng:** `npm run check` đạt (core 297, app 49); ảnh app thật sáng và tối; bộ nhớ rảnh 60 giây: Thiền 13,4 MB, Đình Làng 14,3 MB; `npm run e2e` 127 đạt, 0 lỗi (test Cài đặt thêm bước cuộn vì thẻ theme xếp hai hàng).
* **4. Rủi ro / cần review:** chưa chạy `code-review`; chưa thử hộp thoại trên hình nền thật và tỉ lệ màn hình khác 125%.

### [13/12/2026 - 21:25] - Task: Theme Thủy Mặc và Công Bút (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `crates/app`, `crates/core`
  - File tạo/sửa: `skins.rs` (mới), `assets/themes/` (bảng màu, ký hiệu, icon, tranh), `theme.rs`, `app.rs`, `app/alarm.rs`, `fonts.rs`, `lunar.rs` (`han_can_chi`), `sheet.rs` (`seal`), các file `ui/*.slint`, `tests/e2e/native/measure.mjs` (`--skin=`)
  - Dependencies: `serde_json` cho crate app (đã có trong workspace); 4 phông OFL đóng kèm (Splash, Playball, Charmonman, Cormorant Upright)
* **2. Quyết định cốt lõi:** theme là dữ liệu: tranh là SVG mẫu xuất từ bản vẽ đã duyệt, dựng bằng `resvg` theo màu từng chế độ. Cửa sổ báo của hai theme chỉ rộng bằng nội dung, không lớp mờ, không mở ở màn hình phụ.
* **3. Kiểm chứng:** `npm run check` đạt (core 297, app 46); ảnh app thật bốn widget sáng và tối, hộp thoại 1 và 3 nhắc nhở; bộ nhớ rảnh 60 giây: Đơn giản 12,9 MB, Thủy Mặc 15,8 MB, Công Bút 15,4 MB.
* **4. Rủi ro / cần review:** chưa thử hộp thoại mới ở Kích thước màn hình khác 125% và trên hình nền thật; chưa chạy `code-review`.

### [13/12/2026 - 16:50] - Task: Chuông ngày lễ trong Cài đặt, chuyển Mặt đồng hồ sang Từng widget (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `crates/core`, `tests/e2e/native`, `design-system`
  - File tạo/sửa: `config.rs` (`Shown.remind`, `Observances.remind_before`, sanitize mốc 0/1440/2880), `settings_view.rs` (nhóm "Chuông ngày lễ", `clock_face_row` chuyển sang trang Đồng hồ, đầu trang), `session.rs` (`holiday_alarms`, `told_holidays`, `check_alarms`/`mark_alarm_done` dùng chung hàng đợi), `sheet.rs` (literal test), `settings.e2e.mjs`, `CHANGELOG.md`, `MASTER.md`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** chuông ngày lễ đi qua `Queue` và cửa sổ báo có sẵn, không dựng cơ chế thứ hai. Mặc định tắt; mốc "Nhắc trước" mặc định đúng ngày; giờ đổ chuông cố định 07:00 (mục ngày lễ không có giờ). Đã tắt thì nhớ trong bộ nhớ phiên, không lưu xuống đĩa nên mở lại app trong ngày có thể đổ lại.
* **3. Kiểm chứng:** `npm run check` đạt (core 305 passed, kể cả test mới viết trước và đỏ đúng lý do). `npm run e2e -- --only=settings`: 20 PASS, 0 FAIL (công tắc, mốc nhắc, mặt đồng hồ ở Từng widget > Đồng hồ). So với bản gốc `aaf7030` (worktree sạch, chạy từng file vì runner dừng ở lỗi đầu tiên): bản gốc chỉ FAIL sẵn ở `tray` ("Tờ lịch không có nút trên thanh tác vụ"). Nhánh này có 3 FAIL ở `layout` (Hít mép, chỗ mới được ghi) và `calendar` (chưa có ngày sinh) trong lần chạy đầy đủ, nhưng chạy lại riêng đều PASS, nên chập chờn; `reminder` 22/22; `tray` giữ đúng FAIL có sẵn.
* **4. Rủi ro / cần review:** chưa kiểm thử đổ chuông thật lúc 07:00 (mới có test đơn vị theo thời gian giả); FAIL `tray` có sẵn ở bản gốc, chưa sửa; các FAIL chập chờn ở `layout`/`calendar` và `clock` ("bị phủ kín") cần theo dõi; mục "Chuông ngày lễ" đứng sau "Ngày lễ và kỷ niệm" trên trang Chung để UI Automation thấy được.

### [13/12/2026 - 15:59] - Task: Ẩn, di chuyển, đổi cỡ, tỷ lệ, Đánh giá (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `crates/app`, `crates/core`, `tests/e2e/native`
  - File tạo/sửa: `layout.rs` (`dragged`, `dragged_scale`), `config.rs` (`user_width`, `user_height`, đồng hồ 50%), `session.rs` (`finish_resize`), `app.rs` (kéo cạnh, không giật về khi đổi màn hình), `win.rs`, `ui/parts.slint` (`ResizeHandles`, bỏ gạch dưới), `ui/sections.slint` (sao), bốn file widget
  - Dependencies: Không
* **2. Quyết định cốt lõi:** kéo cạnh tính theo con trỏ trong app vì cửa sổ khóa cỡ theo nội dung; cỡ kéo tay lưu ở trường mới, trường `width`, `height` cũ để nguyên.
* **3. Kiểm chứng:** `npm run check` đạt (core 296, app 37); đo cửa sổ 75%: ba widget lịch 333px, đồng hồ 50% còn 197px; mỗi nút Ẩn chỉ ẩn widget của nó. `npm run e2e` chưa sạch do phiên khác chạy test cùng lúc.
* **4. Rủi ro / cần review:** người dùng đã thử kéo cạnh, kéo qua màn hình phụ, đồng hồ và Tờ lịch trên bản release: ổn; Đồng hồ thêm nút Ẩn; `npm run e2e` chưa chạy lại sạch; chưa đo lại bộ nhớ.

### [13/12/2026 - 15:03] - Task: Sửa các lỗi review của theme (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `crates/app`, `crates/core`
  - File tạo/sửa: `theme.rs` (`customize`, `band_ink`), `app.rs`, `calendar.slint` (rê chuột chế độ Tuần, vòng hôm nay ở chế độ Năm), `config.rs` (chú thích đặt đúng chỗ)
  - Dependencies: Không
* **2. Quyết định cốt lõi:** màu riêng của widget được áp lên bảng màu của theme đang dùng thay vì bảng Đơn giản; nét dải gáy đổi sang màu sáng khi nền riêng làm nó chìm.
* **3. Kiểm chứng:** `npm run check` đạt (core 291, app 37); `npm run e2e` 125 PASS, 0 FAIL (lượt đầu mục Cài đặt trượt 2 kiểm tra, chạy lại riêng và cả bộ đều đạt); chụp app thật chế độ Năm và Tờ lịch nền riêng.
* **4. Rủi ro / cần review:** hiệu ứng rê chuột chế độ Tuần chưa thử bằng chuột thật; e2e mục Cài đặt có thể chập chờn do chờ cố định.

### [13/12/2026 - 14:28] - Task: e2e tính ngày lúc chạy (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `tests/e2e/native`
  - File tạo/sửa: `common.mjs` (hàm ngày), `calendar.e2e.mjs`, `fengshui.e2e.mjs`, `sheet.e2e.mjs`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** mọi giá trị phụ thuộc "hôm nay" được tính từ ngày lúc chạy.
* **3. Kiểm chứng:** `npm run e2e` 125 PASS, 0 FAIL (Chủ Nhật 13/12/2026).
* **4. Rủi ro / cần review:** mới chạy được ở một ngày; ranh giới tháng, năm chưa thử thật; chạy vắt qua nửa đêm có thể lệch.

### [13/12/2026 - 13:41] - Task: Cài đặt kiểu Đình Làng và chọn theme (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `crates/core`, `crates/app`
  - File tạo/sửa: `settings_view.rs` (thẻ theme, màu nhấn theo theme), `config.rs` (`look_of`), `app.rs`, `app/settings.rs`, `ui/settings.slint`, `ui/parts.slint` (`filled`, dải gáy phủ hết bề ngang), `theme.rs` (dải dài 2560), `settings.e2e.mjs`, `docs/adr/0006-theme-la-du-lieu.md`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** Cài đặt nhận bảng màu và hoa văn Đình Làng qua cùng `Theme` (ADR 0006). Slint chừa lề bằng bề rộng nét khi co `Path`, nên `Band` phải rộng và cao hơn đúng một nét.
* **3. Kiểm chứng:** `npm run check` đạt (core 291, app 35); `npm run e2e` 124 PASS, 1 FAIL do `calendar.e2e.mjs` ghi cứng ngày hôm nay là 12/12/2026; chụp Cài đặt bốn trang sáng và tối; đo 60 giây rảnh, release opt-level 1, theme Đình Làng: 14,2 MB, CPU 1,46%.
* **4. Rủi ro / cần review:** e2e còn ghi cứng ngày tháng; chưa đo trên cấu hình phát hành chuẩn (rustc crash); chưa thử Cài đặt ở cỡ tối thiểu 640×440; các lỗi review còn lại của theme Thiền (tự tắt widget, rê chuột chế độ Tuần, hôm nay ở chế độ Năm, màu riêng) chưa sửa.

### [12/12/2026 - 19:14] - Task: Triển khai theme Đình Làng · Sen Gốm (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `crates/core`, `crates/app`
  - File tạo/sửa: `config.rs` (mở id `bloc`, màu nhấn men lam), `theme.rs` (bảng màu, ký hiệu, `skin_art`), `app.rs` (`push_art`), `ui/theme.slint` (`Art`), `parts/tearoff/calendar/reminder/clock/sections.slint`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** hoa văn là dữ liệu `Theme.art`, Thiền và Đình Làng dùng chung khung; dùng lại id `bloc` nên không sửa ba file Cài đặt.
* **3. Kiểm chứng:** `cargo test` đạt (core 287, app 35), clippy sạch, `npm run e2e` 122 PASS; chụp app thật sáng và tối, bấm "Ngày sau" để kiểm hiệu ứng; đo 60 giây rảnh, bản release opt-level 1: 14,1 MB, CPU 1,22%.
* **4. Rủi ro / cần review:** e2e chạy với theme Đơn giản, chưa chạy với Đình Làng; chưa đo trên cấu hình phát hành chuẩn (rustc crash); các lỗi review của theme Thiền (Cài đặt báo sai, tự tắt widget, rê chuột chế độ Tuần, hôm nay ở chế độ Năm, màu riêng) áp cả cho Đình Làng và chưa sửa.

### [12/12/2026 - 16:30] - Task: Triển khai theme Thiền · Liên Hoa (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `crates/core`, `crates/app`
  - File tạo/sửa: `config.rs`, `session.rs`, `tray_menu.rs`, `menu_action.rs` (chọn theme, chế độ tối); `theme.rs`, `app.rs`, `face.rs`, `app/clock.rs` (bảng màu, ký hiệu, mặt đồng hồ); các file `ui/*.slint` của bốn Widget và menu khay; `design-system/MASTER.md`, `docs/adr/0006`, `CHANGELOG.md`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** theme là dữ liệu, Cài đặt giữ Đơn giản (ADR 0006).
* **3. Kiểm chứng:** `npm run check` đạt; `npm run e2e` 122 PASS, 0 FAIL; chụp bốn cửa sổ theme zen sáng và tối; đo 60 giây rảnh trên bản release opt-level 1: Thiền 14,2 MB / CPU 2,03%, Đơn giản 13,4 MB / CPU 1,61%.
* **4. Rủi ro / cần review:** rustc 1.99.1 crash (mã lỗi thay đổi mỗi lần) khi build release mức tối ưu chuẩn, mã gốc HEAD cũng bị nên chưa dựng được bộ cài và chưa đo trên đúng cấu hình phát hành; e2e chưa chạy với theme zen; viền ô nhập phẳng tương phản khoảng 1,1:1.

### [12/12/2026 - 15:59] - Task: Theme zen — duyệt bản phẳng cho bốn widget (Cấp: S)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/specs/themes`
  - File tạo/sửa: `zen.theme.json`, `zen.preview.html`, ghi chú, ảnh — ghi trạng thái đã duyệt, dấu hôm nay 12 chấm, ô tích ensō
  - Dependencies: Không
* **2. Quyết định cốt lõi:** thiết kế chốt, chưa triển khai.
* **3. Kiểm chứng:** JSON parse được.
* **4. Rủi ro / cần review:** như mục trước.

### [12/12/2026 - 15:57] - Task: Theme zen — bỏ viền, ô nhập phẳng (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/specs/themes`
  - File tạo/sửa: hai trang preview, `zen.theme.json`, ghi chú, ảnh chụp
  - Dependencies: Không
* **2. Quyết định cốt lõi:** kiểu phẳng theo yêu cầu người dùng; `proposed.flat-style`.
* **3. Kiểm chứng:** xem ảnh Chromium Nhắc nhở, Đồng hồ, Tờ lịch.
* **4. Rủi ro / cần review:** ô nhập không đạt 3:1 về đường biên; `parts.slint` dùng chung với Cài đặt.

### [12/12/2026 - 15:54] - Task: Theme zen — đang chọn bằng kiểu chữ, không tô nền (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/specs/themes`
  - File tạo/sửa: hai trang preview, `zen.theme.json`, ghi chú, ảnh chụp
  - Dependencies: Không
* **2. Quyết định cốt lõi:** đang chọn = accent, đậm, nghiêng, gạch chân; `proposed.selected-style`.
* **3. Kiểm chứng:** xem ảnh Chromium Lịch tổng quan và Nhắc nhở (Sáng); JSON parse được.
* **4. Rủi ro / cần review:** `TextButton` dùng chung với Cài đặt, cần làm theo dữ liệu theme.

### [12/12/2026 - 15:50] - Task: Thiết kế theme zen cho ba widget còn lại, chờ duyệt (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/specs/themes`
  - File tạo/sửa: `zen.widgets.preview.html`, `zen.widgets.notes.md`, ảnh chụp — Lịch tổng quan, Nhắc nhở, Đồng hồ
  - Dependencies: Không
* **2. Quyết định cốt lõi:** dùng lại token đã duyệt; đề xuất đổi ký hiệu hôm nay và thêm ô tích ensō.
* **3. Kiểm chứng:** chụp Chromium 1440px, 375px, Lịch tổng quan zoom 75/150%; console không lỗi ở trang Lịch tổng quan.
* **4. Rủi ro / cần review:** chưa thử trên Slint; `theme.json` chưa cập nhật hai đề xuất.

### [12/12/2026 - 15:46] - Task: Thiết kế theme zen cho Tờ lịch, chờ duyệt (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/specs/themes`
  - File tạo/sửa: `zen.theme.json`, `zen.preview.html`, `zen.notes.md`, ảnh chụp — bản thiết kế, chưa đụng mã app
  - Dependencies: Không
* **2. Quyết định cốt lõi:** dùng skin `zen` sẵn có; họa tiết là đường SVG một màu, đề xuất khóa `proposed`.
* **3. Kiểm chứng:** script tương phản WCAG (chữ đạt 4.5:1); chụp Chromium 1440px, 375px, zoom 75/150%; console không lỗi.
* **4. Rủi ro / cần review:** `proposed` cần mở rộng engine; chưa thử trên Slint.

### [12/12/2026 - 01:07] - Task: Ticket 01 — bản chuẩn âm lịch, workspace, lõi giữ âm lịch (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: gốc repo, `crates/core`, `src-tauri`
  - File tạo/sửa: `Cargo.toml` gốc — workspace và profile release; `crates/core` — `lunar`, `observances`, `holidays.json` chuyển từ `src-tauri`; `crates/core/tests/golden` — bản chuẩn 1900–2199; `src-tauri/src/lib.rs` — `pub use` từ lõi; `package.json`, `.gitignore`, `scripts/third-party-notices.mjs`, `tests/e2e/lib.mjs` — trỏ `target/` ở gốc; `AGENTS.md`
  - Dependencies: Không (lõi dùng lại serde, serde_json, chrono)
* **2. Quyết định cốt lõi:** `observances` đi cùng `lunar` vì `DayInfo` chứa ngày lễ, hai module gọi lẫn nhau. Bản chuẩn là mã băm FNV-1a theo năm (300 dòng) thay vì 109.573 dòng; ghi từ mã cũ trước khi di chuyển.
* **3. Kiểm chứng:** `npm run check` thoát 0 (vitest 234 passed; lõi 14 + 2 test, app 141 passed 3 ignored); `npm run e2e`: 0 FAIL, 0 lỗi console; `npm run notices` không đổi file.
* **4. Rủi ro / cần review:** lỗi có sẵn: `solar_to_lunar` trả ngày âm 0 cho 7/5/2054 và 9/4/2062 (`lunar_to_solar` không khứ hồi được); chưa sửa, cần ticket riêng.

### [12/12/2026 - 00:58] - Task: Chia ticket giao diện native (Cấp: XL)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/native-ui/issues`, `docs/agents`
  - File tạo/sửa: `01-…21-*.md` — 21 ticket có Goal, Files changed, Required Tests, Expected Output, Blocked by/Blocks; `docs/agents/issue-tracker.md` — ghi chỗ để ticket; `MASTER_PLAN.md`
  - Dependencies: Không (mã nguồn app chưa đổi)
* **2. Quyết định cốt lõi:** ticket 01–04 dựng khung lõi theo kiểu mở rộng rồi thu hẹp để app Tauri luôn xanh; 05 là lát cắt dọc đầu tiên; 19 (bộ cài) làm sớm được sau 07 để kiểm AUMID.
* **3. Kiểm chứng:** script sinh báo 21 ticket, không thiếu user story nào trong 1–72; thứ tự blocker đã kiểm, không vòng.
* **4. Rủi ro / cần review:** menu khay động (07), AUMID (14, 19), `ureq` (03), vùng live (10); build bộ cài ở 19, 20, 21 phải hỏi người dùng.

### [12/12/2026 - 00:36] - Task: Đặc tả giao diện native (Cấp: XL)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/specs`
  - File tạo/sửa: `native-ui-spec.md` — đặc tả; `native-ui.architecture.json`, `native-ui-architecture.html` — sơ đồ; `MASTER_PLAN.md`
  - Dependencies: Không (mã nguồn app chưa đổi)
* **2. Quyết định cốt lõi:** điểm test chính là đối tượng trạng thái của lõi. Bốn điểm ngoài bản đồ, người dùng chốt lúc 00:48 ngày 12/12/2026: tính ngày lễ vào bản đầu; bản đầu không có chỗ chọn theme; ẩn cách xếp Bát Quái; chọn màu bằng hộp thoại Windows.
* **3. Kiểm chứng:** `archify finalize` (showcase): validate, deliver, check, browser-check đều pass; chưa xem hình bằng mắt.
* **4. Rủi ro / cần review:** xem mục Further Notes của đặc tả.

### [11/12/2026 - 23:06] - Task: Ghi Phase giao diện native vào MASTER_PLAN và commit (Cấp: S)
* **1. Thay đổi:**
  - Module/thư mục: gốc repo, `.scratch/wayfinder`
  - File tạo/sửa: `MASTER_PLAN.md` — thêm Phase 4, trọng tâm hiện tại, nghiệm thu; `.gitignore` cho prototype 05, 11
  - Dependencies: Không
* **2. Quyết định cốt lõi:** commit tài liệu và mã prototype; không commit thư mục build và file phông đã cắt.
* **3. Kiểm chứng:** hook `pre-commit` (`npm run check`) chạy khi commit.
* **4. Rủi ro / cần review:** prototype 11 cần sinh lại `kai.ttf` mới build được.

### [11/12/2026 - 22:05] - Task: Đóng hết ticket của bản đồ giao diện native (Cấp: XL)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/wayfinder/native-ui`
  - File tạo/sửa: ticket 08–13 đóng, `research/11-phong-khai-thu.md`, `prototype-11/`, `prototype-07/` (thêm Bấm xuyên, Gắn desktop), `map.md`
  - Dependencies: Không (mã nguồn app chưa đổi)
* **2. Quyết định cốt lõi:** TW-Kai (OFL) cắt còn 82KB; 3 mặt đồng hồ; kiểm thử cargo + UI Automation; giữ định dạng dữ liệu, bộ cài NSIS viết tay; trợ năng ngang bản web; đặt lại Độ đậm sau mọi lần đổi cờ cửa sổ.
* **3. Kiểm chứng:** `cargo build --release` (prototype 07, 11) thành công; phông hiện đúng qua Slint và resvg; đo kiểu cửa sổ và alpha khi gắn desktop, bấm xuyên; cây UI Automation có nhãn và bấm được; người dùng thử bàn phím, Win+D: đạt.
* **4. Rủi ro / cần review:** chưa chạy nâng cấp thật từ 1.3.0, chưa thử khởi động lại Explorer, chưa thử vùng live cho trình đọc màn hình.

### [11/12/2026 - 21:20] - Task: Thử theme Đơn giản trên Slint (Cấp: XL)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/wayfinder/native-ui`
  - File tạo/sửa: `prototype-07/` — prototype bỏ đi, Lịch tổng quan và Tờ lịch; ticket 07 đóng, thêm ticket 12, 13, `map.md`
  - Dependencies: Không (mã nguồn app chưa đổi)
* **2. Quyết định cốt lõi:** theme là dữ liệu đẩy vào `global Theme`; Độ đậm cả Widget dùng cửa sổ layered của Windows. Chi tiết trong ticket 07.
* **3. Kiểm chứng:** `cargo build --release` (prototype) thành công; ảnh chụp Sáng/Tối/Trong mờ, chữ 85/100/130%, hai cách Độ đậm; 154 lần vẽ lại không dồn độ đục; bộ nhớ riêng khoảng 14MB. Người dùng đồng ý.
* **4. Rủi ro / cần review:** chưa thử cửa sổ layered khi gắn desktop và bấm xuyên (ticket 13), bàn phím và Narrator (ticket 12).

### [11/12/2026 - 20:24] - Task: Chốt cách chia lõi và giao diện (Cấp: XL)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/wayfinder/native-ui`
  - File tạo/sửa: ticket 06 đóng, `map.md`
  - Dependencies: Không (mã nguồn app chưa đổi)
* **2. Quyết định cốt lõi:** crate `lunar-core` không phụ thuộc giao diện, rút ra trước cho app Tauri dùng; một trạng thái trên luồng giao diện thay IPC. Chi tiết trong ticket 06.
* **3. Kiểm chứng:** không chạy test (chỉ đổi tài liệu). Người dùng đồng ý cả 10 câu hỏi.
* **4. Rủi ro / cần review:** chuyển `reqwest` sang `ureq` đụng vào bản Tauri đang chỉ sửa lỗi; phải giữ được giới hạn chuyển hướng cùng trang.

### [11/12/2026 - 20:06] - Task: Chọn cách vẽ mặt đồng hồ trong Slint (Cấp: XL)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/wayfinder/native-ui`
  - File tạo/sửa: `prototype-05/` — prototype bỏ đi, ba cách vẽ mặt La Kinh; ticket 05 đóng, `map.md`
  - Dependencies: Không (mã nguồn app chưa đổi; `resvg 0.51.0` chỉ trong prototype)
* **2. Quyết định cốt lõi:** mặt đồng hồ do `resvg` dựng thành ảnh, kim là `Path` của Slint; bỏ cách đổ đường nét vào `Path` (CPU 13,4%) và cách chữ đứng thẳng (khác thiết kế).
* **3. Kiểm chứng:** `cargo build --release` (prototype): 0 lỗi. Một đồng hồ, đo 60 giây: ảnh `resvg` 6,1MB, CPU 1,6% một nhân. Người dùng xem ba cách và đồng ý.
* **4. Rủi ro / cần review:** chưa thử đổi mức phóng giữa hai màn hình; dữ liệu tiết khí trong prototype là giả; chưa đo kích thước file chạy do `resvg` thêm vào.

### [11/12/2026 - 19:31] - Task: Thử gõ tiếng Việt và chữ Hán trong Slint (Cấp: XL)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/wayfinder/native-ui`, `docs/adr`
  - File tạo/sửa: `prototype-04/` — prototype bỏ đi; ticket 04 đóng, ticket 11 mới, `map.md`; `0005-giao-dien-slint-ve-bang-phan-mem.md`
  - Dependencies: Không (mã nguồn app chưa đổi; `slint 1.19.1` chỉ trong prototype)
* **2. Quyết định cốt lõi:** giữ Slint vẽ bằng phần mềm (ADR 0005); chữ Hán dùng khải thư mở đóng kèm vì DFKai-SB là phông tùy chọn của Windows.
* **3. Kiểm chứng:** `cargo build --release` (prototype): 0 lỗi. Sau 60 giây rảnh: 4 Widget 7,2MB, thêm cửa sổ gõ 9,3MB. Người dùng tự gõ bằng UniKey: đúng ở cả 3 ô.
* **4. Rủi ro / cần review:** chưa đo với phông đóng kèm; chỉ thử UniKey, chưa thử bộ gõ Telex có sẵn của Windows.

### [11/12/2026 - 18:56] - Task: Vẽ bản đồ chuyển sang giao diện Slint (Cấp: XL)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/wayfinder/native-ui`, `docs/agents`
  - File tạo/sửa: `map.md` + 10 ticket quyết định; `issue-tracker.md` — cách thao tác tracker cục bộ
  - Dependencies: Không (mã nguồn app chưa đổi)
* **2. Quyết định cốt lõi:** đích là đặc tả, chưa code; Slint vẽ bằng phần mềm; bản đầu đủ chức năng, chỉ theme Đơn giản; bộ nhớ riêng dưới 30MB. Chi tiết ở `map.md`.
* **3. Kiểm chứng:** `cargo test --lib`: 155 passed, 3 ignored (mốc trước khi chuyển). Prototype ngoài repo: 4 cửa sổ trong suốt 9,5MB (phần mềm) so với 64–103MB (femtovg).
* **4. Rủi ro / cần review:** chưa thử gõ Unikey và chữ Hán trong Slint; bộ vẽ phần mềm không xoay được phần tử.

### [11/12/2026 - 17:11] - Task: Theme Thiền (Zen & Buddhist Heritage) — bản 1.3.0 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/shared`, `src/tearoff`, `src/clock`, `src-tauri/src`, `tests/e2e`
  - File tạo/sửa: `themes/zen.ts`, `zen/icons.tsx`, `glyphs.tsx`, `ZenSheet.tsx`, `faces/Dharma.tsx`, `config.rs`, `menu.rs`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** pháp luân nhích theo giây ở lớp riêng, không hoạt ảnh liên tục (ADR 0004); không làm nhòe nền, độ đục tối thiểu 0.9; màu đồng trang trí là token `trim` của palette. Đặc tả: `.scratch/specs/zen-spec.md`.
* **3. Kiểm chứng:** `npm run check` đạt (vitest 224, cargo 144); `npm run e2e` 183 PASS, 0 FAIL; CPU mặt Pháp luân quay 3,04% so với đứng yên 3,26% (chênh trong nhiễu đo); xem ảnh sáng và tối.
* **4. Rủi ro / cần review:** `light-dark()` trong CSS bị bộ dựng đổi dạng và mất màu khi `color-scheme` đặt bằng JS: đừng dùng. Chưa bấm tay menu khay.

### [11/12/2026 - 16:11] - Task: Cỡ nhỏ 316, đổi tên Nhắc nhở, lặp ngày/tuần/tháng — bản 1.2.0 (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src`, `src/reminder`, `tests/e2e`
  - File tạo/sửa: `reminders.rs` (kiểu lặp mới, `marks`), `behavior.rs` (`starting_size`), `alarm.rs` (lần nhắc mới thay lần cũ), `form.ts`, `RepeatPicker.tsx`, `tauri.conf.json`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** tháng và năm mới phân âm/dương; đổi kiểu lặp khi sửa thì neo lại ngày đang sửa.
* **3. Kiểm chứng:** `npm run check` đạt (vitest 189, cargo 144); `npm run e2e` trên mã cuối.
* **4. Rủi ro / cần review:** bản cũ không đọc được kiểu lặp mới. Còn tồn: khay bỏ qua chuỗi có lần kế tiếp đã tích xong; `reminders.rs` hơn 800 dòng.

### [11/12/2026 - 15:14] - Task: Ba cải thiện môi trường sau retro (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `scripts`, `tests/e2e`, `src`
  - File tạo/sửa: `scripts/vitest.mjs` (chạy test được từ đường dẫn ổ đĩa chữ thường), `tests/e2e/measure.mjs` + `npm run measure`, `lib.mjs`/`run.mjs` (dùng chung phần mở preview), `standards.test.ts` (cấm hoạt ảnh lặp ngoài danh sách), `vite.config.ts` (test đọc được CSS)
  - Dependencies: Không
* **2. Quyết định cốt lõi:** đính chính số đo của đợt hiệu năng: script tạm tính cả tiến trình đang đo. Đo lại bản `bbd1a2d` và bản hiện tại bằng cùng một lệnh: đang hiện 15,1% → 4,6% CPU, 378 → 250 MB; ẩn 15,3% → 0,3%, 376 → 232 MB. Số trong các mục cũ bên dưới không dùng nữa.
* **3. Kiểm chứng:** `npm test` từ `e:\` đạt (trước đó 20/20 file hỏng); `npm run e2e` 149 PASS, 0 FAIL; `npm run measure` chạy được.
* **4. Rủi ro / cần review:** mỗi số đo là trung bình 2 lần 20 giây, trên một máy.

### [11/12/2026 - 14:49] - Task: Sửa theo review đợt hiệu năng (Cấp: S)
* **1. Thay đổi:**
  - Module/thư mục: `src/shared`, `src-tauri/src`
  - File tạo/sửa: `input.rs` — gửi lại tín hiệu thức nếu lỗi; `Yao.tsx` + test — trả lại khe hào âm trên Tờ lịch; `windows.rs` — chú thích đúng chỗ
  - Dependencies: Không
* **2. Quyết định cốt lõi:** không kiểm tra mỗi 100 ms khi đang ngủ: đo được CPU lúc ẩn tăng 0,70% lên 1,05%, đổi lại chỉ bớt tối đa 0,4 giây trễ.
* **3. Kiểm chứng:** `npm run e2e` 0 FAIL; `npm run check` đạt (vitest 183, cargo 134).
* **4. Rủi ro / cần review:** đồng hồ hiện lại có thể trễ nửa giây; cửa sổ trong suốt kiểu DirectComposition bị tính là che.

### [11/12/2026 - 14:37] - Task: Kiểm toán và tối ưu hiệu năng (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/clock`, `src/shared`, `src-tauri/src`, `src-tauri/Cargo.toml`
  - File tạo/sửa: `Hands.tsx`, `input.rs` (đồng hồ ngủ), `win32.rs` (`foreground_cover`), `windows.rs` (`--disable-gpu`), `Dial.tsx`, `shared/polar.ts`, `shared/Yao.tsx`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** đo trước rồi mới chọn; ADR 0004. Không làm việc tạo cửa sổ theo nhu cầu (người dùng đang bật cả 4 widget).
* **3. Kiểm chứng:** `npm run check` đạt (vitest 181, cargo 134); `npm run e2e` 0 FAIL, 0 lỗi console; thử cửa sổ che thật: kim dừng rồi chạy lại. CPU đang hiện 12–15% → 4,9%, ẩn 12,5% → 0,7%, bộ nhớ riêng 390–450 → 300–315 MB; file chạy 15,8 → 10,9 MB, bộ cài 3,94 → 3,17 MB.
* **4. Rủi ro / cần review:** số đo trên một máy (màn hình 164 Hz), bản preview. "Bị che" chỉ xét cửa sổ đang làm việc.

### [11/12/2026 - 13:32] - Task: Giao diện 1.1.0, ticket 7: sửa theo review, tài liệu, số phiên bản (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/clock`, `src/shared`, `src/tearoff`, `src/settings`, tài liệu
  - File tạo/sửa: kim giờ mặt Con giáp quay 24 giờ; ô tiết khí Âm Dương (Âm) đủ tương phản; dải tiêu đề giữ đúng chế độ khi tự đặt màu nền; dấu hôm nay Thủy Mặc dùng mực; Thái Cực giữ âm tối; số ngày Mật Tông co theo mandala; `MASTER.md`, `GLOSSARY.md`, `README.md`, phiên bản 1.1.0
  - Dependencies: Không
* **2. Quyết định cốt lõi:** đặc tả ghi "kim giờ chỉ canh giờ" nên mặt Con giáp đọc theo vòng 24 giờ.
* **3. Kiểm chứng:** `npm run check` đạt (vitest 179, cargo 132); `npm run e2e` 0 FAIL, 0 lỗi console. Vitest lỗi toàn bộ file nếu chạy từ đường dẫn `e:\` chữ thường (đã tái hiện), phải chạy từ `E:\`.
* **4. Rủi ro / cần review:** tên chi trong vòng con giáp rất nhỏ ở tỷ lệ tờ lịch 75%. Chưa đóng gói bộ cài 1.1.0.

### [11/12/2026 - 12:02] - Task: Giao diện 1.1.0, ticket 6: theme Âm Dương (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/shared`, `src/tearoff`, `src/clock`, `src-tauri/src`
  - File tạo/sửa: `themes/yinyang.ts`, `shared/taiji.tsx`, `art/bagua.svg`, `tearoff/YinYangSheet.tsx`, `tearoff/yinyang.ts` (chi ngày, chi xung), `clock/faces/Zodiac.tsx`, `clock/geometry.ts` (`BRANCHES_HAN`), `marks.tsx`, `config.rs`, `menu.rs`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** vòng chi đặt Tý ở đáy, Ngọ ở đỉnh, khớp Bát Quái Hậu Thiên (Ly trên, Khảm dưới). Chi xung là chi cách nửa vòng.
* **3. Kiểm chứng:** `npm run check` đạt (vitest 167, cargo 132); `npm run e2e` 0 FAIL, 0 lỗi console; đã xem ảnh hai chế độ.
* **4. Rủi ro / cần review:** chữ trong vòng con giáp nhỏ nếu thu tỷ lệ tờ lịch dưới 100%.

### [11/12/2026 - 11:58] - Task: Giao diện 1.1.0, ticket 5: theme Mật Tông (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/shared`, `src/tearoff`, `src/clock`, `src-tauri/src`
  - File tạo/sửa: `themes/vajrayana.ts`, `shared/mandala.tsx`, `art/mandala.svg`, `art/brocade-frame.svg`, `tearoff/VajraSheet.tsx`, `tearoff/SheetParts.tsx` (tách từ `TaoistSheet`), `clock/faces/Mandala.tsx`, `marks.tsx` (8 dấu mới), `config.rs`, `menu.rs`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** dải ngũ sắc là thuộc tính `strip` của theme, thành phần không rẽ nhánh theo tên theme. Chỉ dùng hình học và biểu tượng cát tường, không vẽ thần Phật hay chân ngôn. Chữ dùng Cambria vì Sylfaen đặt dấu tiếng Việt lệch.
* **3. Kiểm chứng:** `npm run check` đạt (vitest 153, cargo 132); `npm run e2e` 0 FAIL, 0 lỗi console; đã xem ảnh hai chế độ.
* **4. Rủi ro / cần review:** ngăn cài đặt nhanh của đồng hồ nay xếp mặt thành hai hàng.

### [11/12/2026 - 11:48] - Task: Giao diện 1.1.0, ticket 4: mặt đồng hồ theo chế độ và màu nhấn (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/clock`
  - File tạo/sửa: `tokens.ts` (`THEMED`: mặt "Theo theme" lấy biến màu của Theme Engine), `App.tsx`, `faces/Ink.tsx` (triện son có màu riêng)
  - Dependencies: Không
* **2. Quyết định cốt lõi:** không chép thêm bảng màu cho đồng hồ; mặt theo theme dùng biến CSS đã được test tương phản, mỗi mặt chỉ giữ một nét riêng.
* **3. Kiểm chứng:** `npm run check` đạt (vitest 143, cargo 132); `npm run e2e` 0 FAIL, 0 lỗi console; đã xem ảnh 4 theme × 2 chế độ.
* **4. Rủi ro / cần review:** Không có.

### [11/12/2026 - 11:45] - Task: Giao diện 1.1.0, ticket 3: Thủy Mặc đen trắng (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/shared/themes`
  - File tạo/sửa: `inkwash.ts` (hai bảng màu xám trung tính; sợi giấy, núi, nét cọ đổi màu theo chế độ)
  - Dependencies: Không
* **2. Quyết định cốt lõi:** `band` vẫn là son vì ấn và nút thêm lấy màu từ đó (khác bản mockup để dải đen).
* **3. Kiểm chứng:** `npm run check` đạt (vitest 137, cargo 132); `npm run e2e` 0 FAIL, 0 lỗi console; đã xem ảnh hai chế độ.
* **4. Rủi ro / cần review:** người đang dùng Thủy Mặc sẽ thấy nền đổi từ giấy ngà sang trắng (đúng yêu cầu). Mặt đồng hồ mực chờ ticket 4.

### [11/12/2026 - 11:43] - Task: Giao diện 1.1.0, ticket 2: Bloc tối, Đạo Giáo sáng (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/shared/themes`, `src/shared/theme.ts`, `src/settings/ThemePicker.tsx`
  - File tạo/sửa: `themes/recolor.ts` (đổi màu một file SVG theo chế độ), `types.ts`/`index.ts` (`variants`, `overlayOf`, `ruleOf`), `bloc.ts`, `taoist.ts`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** theme khai họa tiết riêng cho từng chế độ trong `variants`; một file SVG dùng cho nhiều màu. Chế độ đầu của Đạo Giáo vẫn là tối để người đang dùng không bị đổi màu.
* **3. Kiểm chứng:** `npm run check` đạt (vitest 135, cargo 132); `npm run e2e` các theme không tràn ngang ở chữ 130%, 0 lỗi console; đã xem ảnh Bloc tối và Đạo Giáo sáng.
* **4. Rủi ro / cần review:** mặt đồng hồ chưa theo chế độ màu (ticket 4).

### [11/12/2026 - 11:38] - Task: Mỗi theme nhớ chế độ màu và màu nhấn, 1.1.0 ticket 1 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src/config.rs`, `src/shared`, `src/settings`, `tests/e2e`
  - File tạo/sửa: `config.rs` — `appearance.looks`, đổi theme thì cất và lấy lại lựa chọn, nâng cấp file cũ; `themes/*` — `accents`, `modeNames`; `theme.ts` — `accentShade`; `ThemePicker.tsx`, `panels.tsx`; `themes.e2e.mjs`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** `theme` và `accent` vẫn là lựa chọn đang áp dụng nên widget không đổi cách đọc; giá trị lưu của màu gợi ý là sắc sáng của nó.
* **3. Kiểm chứng:** `npm run check` xanh; `npm run e2e` 0 FAIL, 0 lỗi console.
* **4. Rủi ro / cần review:** `default_look` trong Rust phải khớp theme (có test giao diện kiểm).

### [11/12/2026 - 11:33] - Task: Cửa sổ báo bị Windows từ chối "luôn trên cùng" (Cấp: S)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src`
  - File tạo/sửa: `win32.rs` — `raise_topmost` gỡ cờ rồi đặt lại khi Windows lờ yêu cầu
  - Dependencies: Không
* **2. Quyết định cốt lõi:** đo được ở một số tiến trình `SetWindowPos(HWND_TOPMOST)` trả thành công nhưng không đặt cờ (~95% lần gọi, gọi lại cũng vậy); `HWND_NOTOPMOST` rồi `HWND_TOPMOST` thành công 100%.
* **3. Kiểm chứng:** test thứ tự cửa sổ trước đỏ 3/30, sau sửa 100/100 đạt.
* **4. Rủi ro / cần review:** chưa biết điều kiện khiến Windows từ chối.

### [11/12/2026 - 11:25] - Task: Đặc tả chế độ màu và hai theme mới (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/specs`
  - File tạo/sửa: `themes-v2-spec.md` — đặc tả và 7 ticket; `themes-v2-mockup.html` — xem trước 6 theme × 2 chế độ; `themes-v2-architecture.html` — sơ đồ
  - Dependencies: Không
* **2. Quyết định cốt lõi:** mỗi theme nhớ riêng chế độ và màu nhấn, để thêm chế độ mới không đổi vẻ người dùng đang thấy.
* **3. Kiểm chứng:** 252 cặp màu đề xuất đạt WCAG; Archify `finalize` đạt 4/4 cổng; chưa sửa mã nguồn.
* **4. Rủi ro / cần review:** chờ người dùng duyệt.

### [11/12/2026 - 11:05] - Task: Sửa theo review trước khi chốt 1.0.0 (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src`, `tests/e2e`
  - File tạo/sửa: `behavior.rs` — đồng hồ sát đáy tạm dời lên (`lift`, `Lifted`) và không lưu vị trí tạm; `reminders.rs` — sửa chữ không làm mức đã báo kêu lại; `alarm.rs` — dòng "còn bao lâu" cập nhật mỗi nhịp; `tauri.conf.json` — bộ cài chỉ tiếng Việt; `PRIVACY.md`, `design-system/MASTER.md`; `core.e2e.mjs` — kịch bản sát đáy, bỏ mức báo có thể bật cửa sổ giữa lúc chạy
  - Dependencies: Không
* **2. Quyết định cốt lõi:** chỉ widget không kéo giãn được (đồng hồ) mới dời lên; các widget khác vẫn cuộn như cũ.
* **3. Kiểm chứng:** ba test mới đỏ trước khi sửa; `npm run e2e` 0 FAIL, 0 lỗi console.
* **4. Rủi ro / cần review:** trường hợp kéo đồng hồ khi ngăn đang mở chưa kiểm tự động.

### [11/12/2026 - 10:55] - Task: Hồ sơ phát hành 1.0.0, ticket 8 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: gốc repo, `src-tauri`, `scripts`, `tests/e2e`
  - File tạo/sửa: `README.md`, `LICENSE`, `PRIVACY.md` — tài liệu cho người tải; `scripts/third-party-notices.mjs` — sinh `THIRD-PARTY-NOTICES.txt` (chạy `npm run notices` khi đổi thư viện); `tauri.conf.json` — tác giả, bản quyền, bộ cài tiếng Việt, kèm ba file trên; `Cargo.toml`, `package.json` — 1.0.0; `about.e2e.mjs` — chụp mọi tab Cài đặt ở 640px
  - Dependencies: Không
* **2. Quyết định cốt lõi:** miễn phí, mã đóng; `LICENSE` là UTF-8 không BOM (Tauri tự thêm cho NSIS); giữ `productName` và `identifier` để bản mới đè lên bản đã cài.
* **3. Kiểm chứng:** `npm run check` (vitest 126, cargo 126 passed, 3 ignored); `npm run e2e` 0 FAIL, 0 lỗi console; `cargo audit` không có lỗ hổng, 5 cảnh báo crate không còn bảo trì; `npm audit --omit=dev` 0; xem cửa sổ báo hẹn (dữ liệu giả, 2 theme) và các tab Cài đặt.
* **4. Rủi ro / cần review:** bộ cài chưa ký số; nội dung xemngay.com và điều kiện dùng thuật toán Hồ Ngọc Đức cần tác giả xác nhận trước khi công bố.

### [11/12/2026 - 10:49] - Task: Giới thiệu, mời cà phê, menu khay, ticket 7 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src`, `src/settings`, `src/assets`, `tests/e2e`
  - File tạo/sửa: `menu.rs`, `tray.rs` — Theme (dùng chung `theme_menu`), công tắc bấm xuyên, Giới thiệu, mời cà phê; `settings.rs` — `focus_target` nhận widget, `about`, `donate`; `focus.ts`, `AboutPanel.tsx` — trang Giới thiệu; `donate-qr.png` — chép từ `E:\VIBE_APP\Donate\qrcode.png`; `about.e2e.mjs` — kiểm trang trên app thật
  - Dependencies: Không
* **2. Quyết định cốt lõi:** URL Cài đặt đổi từ `?widget=` sang `?focus=`; bấm xuyên đang bật ở bất kỳ widget nào thì công tắc tắt hết, để luôn lấy lại được chuột.
* **3. Kiểm chứng:** `npm run check` (vitest 126 passed; cargo 126 passed, 3 ignored); `npm run e2e` 0 FAIL, 0 lỗi console; đã xem ảnh trang Giới thiệu sáng, tối, 640px.
* **4. Rủi ro / cần review:** menu khay thật chưa bấm thử bằng tay (e2e chỉ gửi cùng sự kiện); người nhận của mã QR chưa được tác giả xác nhận bằng cách quét.

### [11/12/2026 - 10:53] - Task: Icon Huyết Nguyệt, ticket 6 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/icons`
  - File tạo/sửa: `source.svg` — bản gốc; mọi cỡ icon dựng lại bằng `tauri icon`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** giữ file SVG gốc trong repo để dựng lại được.
* **3. Kiểm chứng:** đã xem 128px và 32px
* **4. Rủi ro / cần review:** Windows có thể giữ icon cũ trong bộ nhớ đệm cho tới khi cài lại hoặc khởi động lại Explorer.

### [11/12/2026 - 10:50] - Task: Lịch hẹn và Tờ lịch theo theme, ticket 5 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/shared`, `src/reminder`, `src/tearoff`
  - File tạo/sửa: `FoldSummary.tsx` — dấu thu gọn theo theme; `marks.tsx` — `SectionShape`; `themes/*.ts` — `check`, `add`, `section`; `styles.css` — kiểu ô tích và nút thêm
  - Dependencies: Không
* **2. Quyết định cốt lõi:** ô tích và nút thêm là lớp CSS đặt theo tên hình của theme, không rẽ nhánh theo tên theme.
* **3. Kiểm chứng:** vitest 123 passed; cargo test 124 passed; `npm run e2e`: 4 theme đúng ô tích và tiêu đề, không tràn ở chữ 130%, 0 FAIL; đã xem ảnh 4 theme
* **4. Rủi ro / cần review:** khoanh mực của ô tích Thủy Mặc nhìn giống chữ "C" khi chưa tích.

### [11/12/2026 - 10:45] - Task: Bộ ký hiệu theo theme, ticket 4 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/shared`, `src/calendar`, `src/tearoff`
  - File tạo/sửa: `marks.tsx` — hình của mọi dấu; `themes/*.ts` — `marks`; `DayCell.tsx`, `WeekView.tsx`, `GoodLegend.tsx`, `GoodMark.tsx`, `AgeDays.tsx` — vẽ theo theme
  - Dependencies: Không
* **2. Quyết định cốt lõi:** theme chỉ khai tên hình, thành phần không rẽ nhánh theo tên theme. Dấu lịch hẹn ra góc để không đè dấu hôm nay.
* **3. Kiểm chứng:** vitest 119 passed; `npm run e2e`: 0 FAIL, 0 lỗi console; đã xem ảnh lịch tháng ở 4 theme
* **4. Rủi ro / cần review:** hình 10px khó phân biệt trên màn hình tỷ lệ 100% hơn trên ảnh chụp; chế độ Tuần chưa xem ảnh.

### [11/12/2026 - 10:30] - Task: Đồng hồ theo theme và phông số, ticket 3 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/clock`
  - File tạo/sửa: `tokens.ts` — `resolveFace`, `digitStyle`, bảng màu tối giản và Bloc; `faces/Minimal.tsx`, `faces/Bloc.tsx` — hai mặt mới; `config.rs` — thêm `theme` đầu danh sách mặt
  - Dependencies: Không
* **2. Quyết định cốt lõi:** `theme` là lựa chọn lưu trong cấu hình, mặt thực vẽ tính ở giao diện theo `data-skin`. Không tự đổi `ink` đã lưu của bản trước vì không phân biệt được với lựa chọn của người dùng.
* **3. Kiểm chứng:** vitest 112 passed; cargo test 124 passed; `npm run e2e`: 4 theme đúng mặt và phông, 0 FAIL, 0 lỗi console; đã xem ảnh 4 mặt
* **4. Rủi ro / cần review:** máy thiếu phông (Windows bản rút gọn) sẽ dùng phông dự phòng.

### [11/12/2026 - 10:27] - Task: Ẩn mô tả đồng hồ, ticket 2 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/clock`, `src/settings`, `src-tauri/src`
  - File tạo/sửa: `config.rs` — `clock.showInfo`, đồng hồ luôn cao theo nội dung; `behavior.rs` — cửa sổ khai `resizable: false` không bao giờ bật kéo mép; `ClockFrame.tsx` — dùng `useFitHeight`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** dùng lại cơ chế `fit_height` của 3 widget lịch thay vì đặt cỡ riêng cho đồng hồ.
* **3. Kiểm chứng:** vitest 104 passed; cargo test 124 passed (test `win32` phụ thuộc màn hình hỏng 1 lần, chạy lại pass); `npm run e2e`: 0 FAIL, 0 lỗi console
* **4. Rủi ro / cần review:** đồng hồ đặt sát đáy màn hình thì ngăn cài đặt có thể bị cắt.

### [11/12/2026 - 10:20] - Task: Báo trước nhiều mức, ticket 1 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src`, `src/reminder`, `src/alarm`
  - File tạo/sửa: `reminders.rs` — `warnings`, `notified`, chuyển đổi dữ liệu cũ; `worker.rs` — `due` xét lần hẹn từ hôm nay đến 2 ngày tới; `alarm.rs` — mức gần hơn thay mức đang chờ, dòng "còn …"; `WarningPicker.tsx` — chọn nhiều mức
  - Dependencies: Không
* **2. Quyết định cốt lõi:** mỗi lần hẹn chỉ nhớ mức gần giờ hẹn nhất đã báo, nên các mức xa hơn tự coi là xong. Bỏ quy tắc "báo trước không lùi qua 00:00" vì mức 1, 2 ngày cần qua ngày.
* **3. Kiểm chứng:** `npm run check`: vitest 104 passed, cargo test 124 passed, clippy sạch; `npm run e2e`: 0 FAIL, 0 lỗi console
* **4. Rủi ro / cần review:** cửa sổ báo chưa được xem bằng mắt (chạy thật sẽ phủ kín màn hình), để lượt rà soát ticket 8. Bản cũ đọc file mới sẽ coi mọi lịch hẹn là báo đúng giờ.

### [11/12/2026 - 09:55] - Task: Đặc tả đồng bộ theme, báo trước và phát hành 1.0.0 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/specs`
  - File tạo/sửa: `release-spec.md` — rà soát R1–R6 và 8 ticket; `icon-options.html` — 3 phương án icon; `release-architecture.html` — sơ đồ
  - Dependencies: Không
* **2. Quyết định cốt lõi:** (chờ duyệt) ký hiệu khai báo trong theme; báo trước nhiều mức; mặt đồng hồ theo theme
* **3. Kiểm chứng:** chụp 4 widget × 4 theme trên bản preview; archify finalize đạt
* **4. Rủi ro / cần review:** dữ liệu từ xemngay.com khi phát hành rộng; bộ cài chưa ký số

### [11/12/2026 - 08:26] - Task: Đồng hồ phong thủy, T8 kiểm duyệt Impeccable (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/clock`, `src-tauri/src`, `src/settings`, `docs`
  - File tạo/sửa: `Bagua.tsx` — dời câu luận khỏi vạch phút; `menu.rs` — menu đồng hồ bỏ mục Theme; `InfoPlate/QuickDrawer.tsx` — thêm viền; ADR 0003, CHANGELOG, GLOSSARY
  - Dependencies: Không
* **2. Quyết định cốt lõi:** audit: tương phản (test), nền sáng/tối, tỷ lệ 75–150%, bàn phím, giảm chuyển động; sửa 2 lỗi P1, 1 P2, 1 P3
* **3. Kiểm chứng:** e2e: 0 FAIL, 0 lỗi console; npm run check chạy ở hook commit
* **4. Rủi ro / cần review:** menu chuột phải và khay mới cần bấm thử tay; chế độ giảm chuyển động chưa thử trên máy thật

### [11/12/2026 - 08:23] - Task: Đồng hồ phong thủy, T5-T7 ba mặt còn lại (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/clock`
  - File tạo/sửa: `faces/{Elements,Bagua,LuoPan}.tsx` — ba mặt; `geometry.ts`, `tokens.ts` — thứ tự quái, góc vòng, sắc ngũ hành
  - Dependencies: Không
* **2. Quyết định cốt lõi:** ba ticket gộp một commit vì cùng đăng ký trong `App.tsx`
* **3. Kiểm chứng:** npm test: 101 passed; e2e: 0 FAIL, 0 lỗi console; đã xem ảnh từng mặt
* **4. Rủi ro / cần review:** mặt Ngũ Hành mới xem được hành đang có lúc chụp (Thổ); 4 hành còn lại chỉ qua test tương phản

### [11/12/2026 - 08:20] - Task: Đồng hồ phong thủy, T4 cài đặt nhanh (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/clock`
  - File tạo/sửa: `QuickDrawer.tsx` — chọn mặt, kim giây, hệ Bát Quái, độ đậm; `App.tsx` — nút bánh răng
  - Dependencies: Không
* **2. Quyết định cốt lõi:** ngăn thay chỗ bảng thông tin; ghi qua `update_config` như Cài đặt
* **3. Kiểm chứng:** e2e đỏ trước khi viết; sau đó 0 FAIL, 0 lỗi console
* **4. Rủi ro / cần review:** kéo thanh trượt gửi mỗi nấc một lần ghi file

### [11/12/2026 - 08:13] - Task: Đồng hồ phong thủy, T3 mặt Thủy Mặc và kim trôi (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/clock`, `design-system/pages`
  - File tạo/sửa: `Dial/Hands/InfoPlate/Glyphs.tsx`, `faces/Ink.tsx` — giao diện; `geometry.ts`, `tokens.ts` — hình học, màu; `useClockInfo.ts` — làm mới theo mốc; cửa sổ đổi thành 336×480
  - Dependencies: Không
* **2. Quyết định cốt lõi:** mỗi kim một lớp SVG xoay bằng Web Animations API, đặt lại pha mỗi phút
* **3. Kiểm chứng:** npm test: 97 passed; npm run e2e: 0 FAIL, 0 lỗi console; CPU: đồng hồ hiện/ẩn chênh ~1% một lõi (bản debug, 32 lõi)
* **4. Rủi ro / cần review:** chưa đo GPU và chưa thử trên máy yếu

### [11/12/2026 - 08:04] - Task: Đồng hồ phong thủy, T2 cửa sổ widget (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri`, `src/clock`, `src/settings`
  - File tạo/sửa: `config.rs` — widget `clock` và cài đặt mặt đồng hồ; `tray.rs`, `tauri.conf.json`, `capabilities` — cửa sổ thứ 4; `clock.html`, `src/clock/*` — khung trong suốt; `panels.tsx` — ẩn tùy chọn không dùng cho đồng hồ
  - Dependencies: Không
* **2. Quyết định cốt lõi:** dùng lại toàn bộ hạ tầng widget; cửa sổ cố định tỷ lệ (`resizable: false`)
* **3. Kiểm chứng:** cargo test --lib: 117 passed; clippy sạch; npm run e2e: 0 FAIL, 0 lỗi console
* **4. Rủi ro / cần review:** menu khay thêm mục Đồng hồ chưa bấm thử tay

### [11/12/2026 - 08:01] - Task: Đồng hồ phong thủy, T1 bộ tính (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src/fengshui`
  - File tạo/sửa: `fengshui/{mod,hexagram,tests}.rs` — giờ, hành, nạp âm, trăng, 64 quẻ; `lunar.rs` — mở hàm dùng chung; `commands.rs`, `lib.rs` — lệnh `get_clock_info`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** quẻ theo Mai Hoa Dịch Số; từ 23h, Can giờ và Hoàng Đạo theo ngày hôm sau; người dùng duyệt đặc tả
* **3. Kiểm chứng:** cargo test --lib: 115 passed, 3 ignored (3 lần); clippy sạch
* **4. Rủi ro / cần review:** 64 câu luận chờ người dùng rà (`.scratch/specs/clock-hexagrams.md`); `win32::tests::an_alarm_window_can_step_below_another_window` hỏng 1 lần rồi đạt 3 lần (phụ thuộc màn hình)

### [11/12/2026 - 02:04] - Task: Đặc tả widget Đồng hồ phong thủy (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `.scratch/specs`
  - File tạo/sửa: `clock-spec.md` — đặc tả và 8 ticket; `clock-mockup.html` — mẫu 4 mặt; `clock-architecture.html` — sơ đồ; `MASTER_PLAN.md` — trọng tâm hiện tại
  - Dependencies: Không
* **2. Quyết định cốt lõi:** (đề xuất, chờ duyệt) widget khóa `clock` dùng lại hạ tầng sẵn có; Rust tính phong thủy; quẻ theo Mai Hoa Dịch Số
* **3. Kiểm chứng:** archify finalize: 4/4 cổng đạt; chụp mẫu ở 1440px trên nền sáng và tối
* **4. Rủi ro / cần review:** CPU khi kim giây trôi trên cửa sổ trong suốt; 64 câu luận cần người dùng rà

### [11/12/2026 - 01:46] - Task: Sửa kết quả rà soát bảo mật (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri`
  - File tạo/sửa: `storage.rs` (xóa file tạm khi ghi lỗi), `xemngay/age.rs` (xóa mọi file `age-*`), `tauri.conf.json` (CSP thêm `object-src`, `base-uri`, `form-action`)
  - Dependencies: Không đổi trong dự án; cài `cargo-audit` 0.23.0 trên máy
* **2. Quyết định cốt lõi:** không siết quyền lệnh theo từng cửa sổ vì app chỉ nạp nội dung của chính nó.
* **3. Kiểm chứng:** hai test mới đỏ rồi xanh; `npm run e2e`: 0 FAIL, 0 lỗi console; `cargo audit`: 520 thư viện, 0 lỗ hổng; `npm audit`: 0.
* **4. Rủi ro / cần review:** `chrono` được RustSec ghi là không còn bảo trì (RUSTSEC-2026-0543, 14/09/2026); `fxhash` qua `scraper` cũng vậy.

### [11/12/2026 - 01:25] - Task: Rào chắn commit, e2e trong repo, chuẩn review (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `.githooks`, `tests/e2e`, `src`
  - File tạo/sửa: `package.json` (`check`, `e2e`), `pre-commit`, `.gitattributes`, `standards.test.ts`, `tests/e2e/*`, `CODING_STANDARDS.md`, `AGENTS.md`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** hook chạy toàn bộ `check`; e2e dùng định danh preview và chỉ tắt tiến trình tự mở; kịch bản tính theo ngày hiện tại.
* **3. Kiểm chứng:** hook trả mã 1 khi có test hỏng, 0 khi gỡ; `npm run e2e`: 0 FAIL, 0 lỗi console.
* **4. Rủi ro / cần review:** mục khởi động cùng Windows trên máy đang trỏ vào `target/release` (nhiều khả năng do kịch bản `ui.mjs` cũ bật tắt công tắc); các kịch bản `ui`, `features`, `phase2` chưa đưa vào repo.

### [11/12/2026 - 00:46] - Task: Xem ngày theo tuổi, T1-T5 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src/xemngay`, `src-tauri/src`, `src/tearoff`, `src/settings`
  - File tạo/sửa: `age.rs` (bóc tách, cache), `mod.rs` (`fetch_age_page`), `commands.rs` (`get_age_days`), `config.rs` (`birthDate`), `AgeDays.tsx`, `useAgeDays.ts`, `ageStore.ts`, `GoodDayList.tsx`, `BirthDateRow.tsx`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** một lệnh GET `blog=bestDa&c=0&o=DDMMYYYY`, không cần đăng nhập. Webview không truyền ngày sinh; lỗi mạng bỏ URL; cache theo tháng, tên file không chứa ngày sinh, đổi ngày sinh thì xóa. Ô nhập là chữ vì ô ngày của WebView hiện tháng trước ngày. Đặc tả: `.scratch/specs/age-days-spec.md`.
* **3. Kiểm chứng:** `cargo test --lib`: 102 passed; clippy sạch; `npm test`: 69 passed; build đạt; `cargo test live_age -- --ignored` đạt; bản preview: mục theo tuổi 17/17, `e2e` 17/17.
* **4. Rủi ro / cần review:** trang đổi cấu trúc thì mục báo lỗi; chỉ xem "tốt nói chung", chưa chọn theo việc; không có nút tải lại riêng cho mục này; review là tự rà soát, chưa có người hoặc agent độc lập.

### [11/12/2026 - 00:27] - Task: Bỏ nền ô chọn, ô ngày tròn, ngày xấu, thu gọn ngày tốt (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `src/calendar`, `src/tearoff`, `src/reminder`, `src/shared`
  - File tạo/sửa: `badDays.ts` (Tam Nương, Nguyệt Kỵ), `DayCell.tsx`/`dayStyle.ts` (vòng tròn, dấu ✕), `WeekView.tsx`, `YearView.tsx`, `GoodLegend.tsx`, `BestDays.tsx`, `openState.ts`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** ngày xấu tính offline từ ngày âm (3, 7, 13, 18, 22, 27 và 5, 14, 23), vì trang tháng của xemngay chỉ liệt kê ngày tốt. Ngày vừa tốt vừa xấu hiện cả hai dấu.
* **3. Kiểm chứng:** `npm test`: 62 passed; `npm run build` đạt; bản preview (định danh riêng): kiểm nền/vòng tròn/thu gọn 10/10, `e2e` 17/17.
* **4. Rủi ro / cần review:** định nghĩa "ngày xấu" cần người dùng xác nhận; chế độ Năm vòng hôm nay sát số hàng trên.

### [11/12/2026 - 00:27] - Task: Đa theme Giai đoạn 2: Thủy Mặc và Đạo Giáo (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/shared/themes`, `src/shared`, `src/tearoff`, `src/settings`, `src-tauri/src`
  - File tạo/sửa: `inkwash.ts`, `taoist.ts`, `art/*.svg`, `occasion.ts`, `OccasionSeal.tsx`, `TaoistSheet.tsx`, `lunar.rs`/`commands.rs` (`termStart`), `config.rs`, `menu.rs`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** dùng lại Theme Engine; thêm slot `seal`, `rule.image`, `overlay.frame`, `sheet: "taoist"`. Đỏ `#c0392b` và ngọc `#2e6f65` của Đạo Giáo chỉ làm nền, chữ dùng bản sáng hơn để đạt 4.5:1.
* **3. Kiểm chứng:** `cargo test --lib`: 92 passed; clippy sạch; bản release: kiểm chéo 4 theme x 3 widget 36/36, `e2e` 17/17, `ui` 15/15.
* **4. Rủi ro / cần review:** `features`, `auto`, `widen` không chạy lại ở Giai đoạn 2; menu chuột phải chỉ hiện tên theme.

### [11/12/2026 - 00:08] - Task: Đa theme Giai đoạn 1 (H1-H4) và sửa lỗi sau review (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src/shared/themes`, `src/shared`, `src/tearoff`, `src/settings`, `src/alarm`, `src-tauri/src`
  - File tạo/sửa: `themes/*` (định nghĩa theme, họa tiết SVG), `theme.ts` (Theme Engine), `BlocSheet.tsx`, `bloc.ts`, `ThemePicker.tsx`, `config.rs` (`skin`), `menu.rs`, `alarm.rs`, `worker.rs`, `win32.rs`, `tray.rs`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** `appearance.skin` (theme) tách khỏi `appearance.theme` (chế độ màu); mỗi theme là một file dữ liệu. Lịch hẹn chỉ ghi "đã báo" khi người dùng tắt. Con giáp thể hiện bằng ấn chữ Hán thay cho hình con vật.
* **3. Kiểm chứng:** `cargo test --lib`: 91 passed; clippy sạch; `npm test`: 47 passed. Bản release: đổi theme giữ nguyên tọa độ; `e2e` 17/17, `ui` 15/15, `features` 27/30 (kéo-hít, rê chuột, lệch 1px khi scale 150%; mã liên quan không đổi từ lần đạt 29/29), `auto` và `widen` không FAIL; cửa sổ báo 6/6 (gồm khởi động lại). Audit Impeccable: Mặc định 17/20, Bloc 16/20.
* **4. Rủi ro / cần review:** thao tác nhường Task Manager mới kiểm bằng test Win32 trên cửa sổ ẩn, chưa thử với Task Manager thật; phần sửa sau review chưa được review lại; lịch đang hoãn qua nửa đêm rồi thoát ứng dụng thì mất; chế độ Trong mờ phụ thuộc hình nền.

### [10/12/2026 - 23:48] - Task: Báo lịch hẹn bắt buộc tắt, Hôm nay/Sắp tới, khay thao tác nhanh, A1-A5 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src`, `src/reminder`, `src/alarm`, `src/settings`
  - File tạo/sửa: `alarm.rs` (hàng đợi, cửa sổ phủ, lối thoát), `reminders.rs` (agenda, báo trước), `tray.rs`, `menu.rs`, `win32.rs`, `alarm.html`
  - Dependencies: Không (thêm feature `Win32_System_Diagnostics_Debug` của windows-sys)
* **2. Quyết định cốt lõi:** luồng riêng tạo và canh cửa sổ báo; không sẵn sàng sau 5 giây thì lùi về thông báo Windows; không che Task Manager, không hook bàn phím.
* **3. Kiểm chứng:** `cargo test --lib`: 82 passed; clippy sạch; `npm test`: 39 passed; bản release: cửa sổ báo 15/15 (hai màn hình), lối thoát 2/2 (đóng sau 5,2s). Test hàng đợi báo viết cùng lúc với mã, không có bước đỏ riêng.
* **4. Rủi ro / cần review:** menu khay chưa kiểm bằng tay; lịch đang hoãn mất nếu thoát ứng dụng; chưa review mã độc lập.

### [10/12/2026 - 23:30] - Task: Cá nhân hóa widget và ngày tốt trong tháng, P1-P7 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src`, `src/shared`, `src/calendar`, `src/tearoff`, `src/reminder`, `src/settings`, tài liệu
  - File tạo/sửa: `xemngay/month.rs` (trang ngày tốt tháng), `config.rs` (fontScale, textColor, background, autoHeight), `behavior.rs` (chiều cao theo nội dung), `theme.ts` (suy bảng màu từ nền), `useFitHeight.ts`, `useGoodDays.ts`, `settings/colors.tsx`
  - Dependencies: Không
* **2. Quyết định cốt lõi:** đo phần thân nằm trong vùng cuộn nên đổi cỡ cửa sổ không làm số đo đổi (tránh vòng lặp); khóa chiều cao bằng min=max; mọi màu chữ suy ra đạt 4.5:1.
* **3. Kiểm chứng:** `cargo test --lib`: 68 passed (+2 test trang thật); clippy sạch; `npm test`: 37 passed; bản release: chiều cao 38/38, đầu-cuối 17/17, cài đặt 29/29, cửa sổ Cài đặt 15/15, đổi bề ngang 6/6. Review: 1 MEDIUM + 2 LOW, đã sửa.
* **4. Rủi ro / cần review:** xemngay.com đổi HTML thì mất đánh dấu ngày tốt; chưa thử đổi độ phân giải hay rút màn hình khi chiều cao tự động.

### [10/12/2026 - 13:46] - Task: Thu gọn mục Phong thủy trên tờ lịch (Cấp: S)
* **1. Thay đổi:**
  - Module/thư mục: `src/tearoff`
  - File tạo/sửa: `src/tearoff/App.tsx` (mục Phong thủy nằm trong `<details open>`; nút làm mới nằm ngoài `summary`)
  - Dependencies: Không
* **2. Quyết định cốt lõi:** dùng cùng kiểu `<details>` như hai mục con; mặc định mở.
* **3. Kiểm chứng:** `npm test`: 25 passed; `npm run tauri build`: có bộ cài; trên bản release 5/5 kiểm tra thu gọn.
* **4. Rủi ro / cần review:** trạng thái gập không được lưu, mở lại app thì mục mở.

### [10/12/2026 - 12:46] - Task: Hệ thống cài đặt và cửa sổ Cài đặt, S1-S9 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src`, `src/settings`, `src/shared`, tài liệu
  - File tạo/sửa: `config.rs` (settings.json), `behavior.rs` (áp lên cửa sổ, lưu vị trí), `input.rs` (bấm xuyên, hover), `snap.rs`, `menu.rs`, `settings.rs` (lệnh IPC), `win32.rs` (toàn bộ unsafe); `src/settings/`, `shared/theme.ts`, `useWidgetConfig.ts`; token `navy` đổi thành `accent`
  - Dependencies: thêm tauri-plugin-autostart, windows-sys; bỏ tauri-plugin-window-state
* **2. Quyết định cốt lõi:** `docs/adr/0002-cau-hinh-tap-trung-va-gan-desktop.md`.
* **3. Kiểm chứng:** `cargo test --lib`: 61 passed; `--ignored`: 1 passed; clippy `-D warnings` và fmt sạch; `npm test`: 25 passed; `npm audit`: 0; `npm run tauri build`: có bộ cài. Trên bản release: đầu-cuối 13/13, tính năng 30/30, cửa sổ Cài đặt 15/15, menu chuột phải và file hỏng 5/5, nhớ trạng thái sau khởi động lại. Review bằng agent: 1 MEDIUM + 4 LOW, đã sửa cả 5.
  - Lỗi phát hiện khi chạy thật và đã sửa: chuyển đổi kích thước sai trên màn hình khác DPI; gõ Alt làm app đứng; `always_on_bottom` làm Win+D không che được cửa sổ nào.
* **4. Rủi ro / cần review:** chưa thử tay menu khay, nút "Mở file cấu hình", hít giữa hai widget; gắn desktop phụ thuộc hành vi Windows không tài liệu hóa, chưa thử khi explorer.exe khởi động lại (bấm Nạp lại sẽ áp lại); `cargo audit` chưa cài.

### [10/12/2026 - 12:04] - Task: Tinh chỉnh giao diện 3 widget theo Impeccable (Cấp: M)
* **1. Thay đổi:**
  - Module/thư mục: `src/`, `design-system/`
  - File tạo/sửa: `src/shared/styles.css` (token chữ, bo góc, bóng); `WidgetFrame.tsx` (thanh tiêu đề mang nội dung); `calendar/` (tab lên tiêu đề, Tuần dạng 7 hàng, `dayStyle.ts`); `tearoff/` (đảo thứ tự thông tin); `reminder/App.tsx` (form gọn); `tauri.conf.json` (+16px cho lề bóng)
  - Dependencies: Không
* **2. Quyết định cốt lõi:** bóng và viền vẽ bằng CSS trong lề trong suốt 8px, không dùng `shadow` của cửa sổ. Quy tắc ở `design-system/MASTER.md`.
* **3. Kiểm chứng:** `npm run build` sạch; `npm test`: 15 passed; kịch bản đầu-cuối: 13/13; chụp trên nền sáng/tối/sặc sỡ và cỡ nhỏ nhất, không tràn ngang.
* **4. Rủi ro / cần review:** lề 8px vẫn nhận chuột; mép kéo đổi kích thước nằm ngoài thẻ 8px (cần thử tay). Nền được giả lập trong WebView, chưa chụp trên desktop thật.

### [10/12/2026 - 11:51] - Task: Xây widget Lịch Âm Dương T1-T11 (Cấp: L)
* **1. Thay đổi:**
  - Module/thư mục: `src-tauri/src`, `src/`, tài liệu dự án
  - File tạo/sửa: xem `git log` nhánh `feat/lunar-widget`; T4-T7 gộp một commit vì mã nối chéo
  - Dependencies: Tauri v2 + plugin notification, window-state, single-instance; chrono, reqwest, scraper; React, Tailwind, lucide-react
* **2. Quyết định cốt lõi:** `docs/adr/0001-am-lich-offline-va-du-lieu-web.md`. Cửa sổ tạo trong `setup` (`create: false`) sau khi đăng ký state: nếu để Tauri tự tạo, bản release gọi lệnh trước khi state sẵn sàng (bản dev không lộ).
* **3. Kiểm chứng:** `cargo test --lib`: 35 passed; `--ignored` (trang thật): 1 passed; `cargo clippy -D warnings`: sạch; `npm test`: 15 passed; `npm run tauri build`: có bộ cài NSIS; kịch bản đầu-cuối trên bản release: 13/13; `npm audit`: 0 lỗ hổng.
* **4. Rủi ro / cần review:** chưa kiểm tra bằng mắt menu khay và hộp thông báo; `cargo audit` chưa chạy (chưa cài); kịch bản đầu-cuối chưa đưa vào repo; parser phụ thuộc HTML của xemngay.com.
