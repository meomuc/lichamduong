// npm run measure:native [-- --limit MB --seconds N --no-build --face=luopan|dharma --skin=<id> --info]
// Bộ nhớ riêng và CPU lúc rảnh của lunar-native bản release. Vượt giới hạn (mặc định 30MB) là lỗi.
// Chuẩn nghiệm thu: bật cả 4 Widget, rảnh 1 phút (--seconds 60).
import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { build, launch, ROOT, sleep, TARGET } from "./lib.mjs";

const args = process.argv.slice(2);
const value = (name, fallback) => {
  const at = args.indexOf(name);
  return at < 0 ? fallback : Number(args[at + 1]);
};
const LIMIT_MB = value("--limit", 30);
const SECONDS = value("--seconds", 20);

const exe = args.includes("--no-build") ? join(TARGET, "release", "lunar-widget.exe") : build("release");
// Bật đủ bốn widget (Đồng hồ chạy kim giây 60 nhịp mỗi giây là phần tốn nhất).
const face = args.find((a) => a.startsWith("--face="))?.slice(7) ?? "theme";
const skin = args.find((a) => a.startsWith("--skin="))?.slice(7) ?? "modern";
const app = await launch(exe, { version: 1, appearance: { skin }, widgets: { tearoff: { visible: true }, calendar: { visible: true }, reminder: { visible: true }, clock: { visible: true } }, clock: { face, showInfo: args.includes("--info") } });
try {
  await sleep(3000);
  const script = `
$p = Get-Process -Id ${app.pid}
$start = $p.TotalProcessorTime.TotalMilliseconds
Start-Sleep -Seconds ${SECONDS}
$p.Refresh()
@{ cpu = ($p.TotalProcessorTime.TotalMilliseconds - $start) / ${SECONDS * 10}; memory = $p.PrivateMemorySize64 / 1MB } | ConvertTo-Json -Compress`;
  const { cpu, memory } = JSON.parse(execFileSync("powershell", ["-NoProfile", "-Command", script], { encoding: "utf8" }));
  console.log(`CPU ${cpu.toFixed(2)}% (một nhân), bộ nhớ riêng ${memory.toFixed(1)} MB sau ${SECONDS} giây rảnh`);
  const over = memory > LIMIT_MB;
  console.log(over ? `LỖI: vượt giới hạn ${LIMIT_MB} MB` : `đạt: không vượt ${LIMIT_MB} MB`);
  process.exitCode = over ? 1 : 0;
} finally {
  app.kill();
}
