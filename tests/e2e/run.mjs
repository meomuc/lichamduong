// npm run e2e [-- --no-build]
// Dựng bản preview (định danh riêng, dữ liệu riêng), chạy, kiểm, rồi tắt đúng tiến trình đã mở.
// Cần mạng (xemngay.com). Widget preview hiện trên màn hình trong lúc chạy.
// KHÔNG bấm "Khởi động cùng Windows": mục registry dùng chung tên với app đã cài.
import { execSync, spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import { connect, failures, PORT, sleep, targets } from "./lib.mjs";

const root = fileURLToPath(new URL("../../", import.meta.url));
const WIDGETS = ["calendar", "tearoff", "reminder", "clock"];
const SCENARIOS = ["./core.e2e.mjs", "./age.e2e.mjs", "./about.e2e.mjs", "./themes.e2e.mjs"];

const portInUse = await targets().then(() => true, () => false);
if (portInUse) throw new Error(`Cổng ${PORT} đang có người dùng: tắt bản preview cũ trước.`);

if (!process.argv.includes("--no-build")) {
  execSync("npm run tauri build -- --debug --no-bundle --config tests/e2e/preview.conf.json", { cwd: root, stdio: "inherit" });
}

const app = spawn(`${root}src-tauri/target/debug/lunar-widget.exe`, [], {
  env: { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}` },
  stdio: "ignore",
});

let consoleErrors = 0;
try {
  await ready();
  const widgets = Object.fromEntries(await Promise.all(WIDGETS.map(async (name) => [name, await connect(name)])));
  // Dữ liệu preview giữ lại giữa các lần chạy: đưa về cùng một điểm xuất phát.
  await widgets.calendar.invoke("update_config", { patch: { appearance: { skin: "modern" }, general: { birthDate: null } } });
  await widgets.calendar.invoke("select_date", { date: new Date().toLocaleDateString("sv") });
  for (const file of SCENARIOS) {
    console.log(`\n== ${file}`);
    await (await import(file)).default(widgets);
  }
  for (const [name, page] of Object.entries(widgets)) {
    if (page.errors.length) console.log(`LỖI CONSOLE ${name}:`, page.errors);
    consoleErrors += page.errors.length;
    page.close();
  }
} finally {
  app.kill();
}

console.log(`\n${failures()} mục FAIL, ${consoleErrors} lỗi console`);
process.exitCode = failures() || consoleErrors ? 1 : 0;

async function ready() {
  for (let i = 0; i < 60; i += 1) {
    const list = await targets().catch(() => []);
    if (WIDGETS.every((name) => list.some((t) => t.url.includes(`/${name}.html`)))) return sleep(3000);
    await sleep(500);
  }
  throw new Error("App không mở đủ 4 widget sau 30 giây.");
}
