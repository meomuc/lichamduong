// npm run e2e:native [-- --no-build]
// Mở lunar-native (dữ liệu riêng, chạy được khi app đã cài đang mở), điều khiển qua UI Automation.
import { join } from "node:path";
import { failures } from "./common.mjs";
import { build, launch, ROOT, TARGET } from "./lib.mjs";
import { attach } from "./uia.mjs";

const SCENARIOS = ["./sheet.e2e.mjs", "./calendar.e2e.mjs", "./layout.e2e.mjs", "./fengshui.e2e.mjs", "./reminder.e2e.mjs", "./alarm.e2e.mjs", "./clock.e2e.mjs", "./settings.e2e.mjs", "./flags.e2e.mjs", "./menu.e2e.mjs", "./tray.e2e.mjs"];

// --only=layout chỉ chạy các kịch bản có tên chứa chuỗi này.
const only = process.argv.find((a) => a.startsWith("--only="))?.slice(7);
const exe = process.argv.includes("--no-build") ? join(TARGET, "debug", "lunar-widget.exe") : build("debug");
// Chỗ đặt sẵn để kiểm khôi phục vị trí và Hít mép.
const app = await launch(exe, { version: 1, widgets: { tearoff: { x: 300, y: 200, opacity: 50 }, calendar: { x: 800, y: 100 } } });
try {
  const ui = attach(app.pid);
  for (const file of SCENARIOS.filter((f) => !only || f.includes(only))) {
    console.log(`\n== ${file}`);
    await (await import(file)).default(ui, app);
  }
} finally {
  app.kill();
}
console.log(`\n${failures()} mục FAIL`);
process.exitCode = failures() ? 1 : 0;
