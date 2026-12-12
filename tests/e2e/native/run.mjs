// npm run e2e:native [-- --no-build]
// Mở lunar-native (dữ liệu riêng, chạy được khi app đã cài đang mở), điều khiển qua UI Automation.
import { join } from "node:path";
import { failures } from "../lib.mjs";
import { build, launch, ROOT } from "./lib.mjs";
import { attach } from "./uia.mjs";

const SCENARIOS = ["./sheet.e2e.mjs", "./tray.e2e.mjs"];

const exe = process.argv.includes("--no-build") ? join(ROOT, "target", "debug", "lunar-native.exe") : build("debug");
const app = await launch(exe);
try {
  const ui = attach(app.pid);
  for (const file of SCENARIOS) {
    console.log(`\n== ${file}`);
    await (await import(file)).default(ui, app);
  }
} finally {
  app.kill();
}
console.log(`\n${failures()} mục FAIL`);
process.exitCode = failures() ? 1 : 0;
