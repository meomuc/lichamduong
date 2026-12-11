// npm run e2e [-- --no-build]
// Dựng bản preview (định danh riêng, dữ liệu riêng), chạy, kiểm, rồi tắt đúng tiến trình đã mở.
// Cần mạng (xemngay.com). Widget preview hiện trên màn hình trong lúc chạy.
// KHÔNG bấm "Khởi động cùng Windows": mục registry dùng chung tên với app đã cài.
import { connect, failures, launch, WIDGETS } from "./lib.mjs";

const SCENARIOS = ["./core.e2e.mjs", "./age.e2e.mjs", "./about.e2e.mjs", "./observances.e2e.mjs", "./themes.e2e.mjs"];

const app = await launch();

let consoleErrors = 0;
try {
  const widgets = Object.fromEntries(await Promise.all(WIDGETS.map(async (name) => [name, await connect(name)])));
  // Dữ liệu preview giữ lại giữa các lần chạy: đưa về cùng một điểm xuất phát.
  await widgets.calendar.invoke("update_config", { patch: { appearance: { skin: "modern" }, general: { birthDate: null }, widgets: { reminder: { visible: true }, clock: { visible: true } } } });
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
