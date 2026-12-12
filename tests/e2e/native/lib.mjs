// Dựng và mở lunar-native với dữ liệu riêng; không đụng app đã cài hay mục khởi động cùng Windows.
import { execSync, spawn } from "node:child_process";
import { existsSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

export const ROOT = fileURLToPath(new URL("../../../", import.meta.url));
// Thư mục build: đặt CARGO_TARGET_DIR để dựng nơi khác khi file chạy trong target/ đang được dùng.
export const TARGET = process.env.CARGO_TARGET_DIR ?? join(ROOT, "target");
export const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

export function build(profile) {
  const flag = profile === "release" ? "--release" : "";
  execSync(`cargo build -p lunar-native ${flag}`, { cwd: ROOT, stdio: "inherit" });
  return join(TARGET, profile, "lunar-widget.exe");
}

/** Mở file chạy với thư mục dữ liệu tạm; trả về tiến trình và đường dẫn dữ liệu. */
export async function launch(exe, settings = null, reminders = null) {
  if (!existsSync(exe)) throw new Error(`không thấy ${exe}`);
  const data = mkdtempSync(join(tmpdir(), "lunar-native-"));
  if (settings) writeFileSync(join(data, "settings.json"), JSON.stringify(settings));
  if (reminders) writeFileSync(join(data, "reminders.json"), JSON.stringify(reminders));
  const child = spawn(exe, [], { env: { ...process.env, LUNAR_NATIVE_DATA: data }, stdio: "ignore" });
  await sleep(2500);
  return { pid: child.pid, data, exe, kill: () => child.kill() };
}
