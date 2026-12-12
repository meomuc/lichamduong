// Khay và một bản chạy: mở lần hai chỉ nhờ bản đang chạy làm việc; bật tắt Widget được lưu.
// Mã mục menu của khay gửi tới bản đang chạy bằng `--do <mã>` (cùng đường với menu khay).
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { check, sleep } from "./common.mjs";

// Chỉ đếm tiến trình chạy đúng file đang kiểm, không đếm bản khác của người dùng đang mở.
const processCount = (exe) =>
  Number(execFileSync("powershell", ["-NoProfile", "-Command", `@(Get-Process lunar-widget -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq '${exe}' }).Count`], { encoding: "utf8" }).trim());

export default async function tray(ui, app) {
  const send = (id) => execFileSync(app.exe, ["--do", id], { env: { ...process.env, LUNAR_NATIVE_DATA: app.data }, stdio: "ignore" });
  const saved = () => JSON.parse(readFileSync(join(app.data, "settings.json"), "utf8")).widgets.tearoff.visible;

  check("mở lần hai không tạo thêm tiến trình", (send("tray:show-all"), processCount(app.exe)) === 1);
  check("Tờ lịch không có nút trên thanh tác vụ", !ui.hasInTaskbar());

  send("tray:toggle:tearoff");
  await sleep(1200);
  check("tắt Tờ lịch: cửa sổ biến mất", !ui.windowOpen());
  check("tắt Tờ lịch: đã lưu vào settings.json", saved() === false);

  send("tray:show-all");
  await sleep(1200);
  check("Hiện tất cả: cửa sổ trở lại", ui.windowOpen());
  check("Hiện tất cả: đã lưu", saved() === true);

  send("tray:hide-all");
  await sleep(1200);
  check("Ẩn tất cả: không còn cửa sổ", !ui.windowOpen());
  send("tray:show-all");
  await sleep(1200);
  check("hiện lại sau khi ẩn tất cả", ui.windowOpen());
}
