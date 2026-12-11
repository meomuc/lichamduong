// npm run measure [-- --no-build]
// CPU (% một nhân) và bộ nhớ riêng của bản preview lúc rảnh. Chỉ tính tiến trình của preview,
// không lẫn app đã cài. Số đo phụ thuộc máy: chỉ so trước/sau trên cùng một máy.
import { execFileSync } from "node:child_process";
import { connect, launch, sleep, WIDGETS } from "./lib.mjs";

const SECONDS = 20;
const SAMPLES = 2;

const app = await launch();
try {
  const calendar = await connect("calendar");
  const set = (patch) => calendar.invoke("update_config", { patch });
  const widgets = (change) => set({ widgets: Object.fromEntries(WIDGETS.map((key) => [key, change])) });
  const before = (await calendar.invoke("get_config")).config;

  await set({ appearance: { skin: "modern" }, clock: { face: "luopan", secondHand: true, showInfo: true } });
  await widgets({ visible: true });
  // Đồng hồ ghim trên cùng để cửa sổ đang làm việc không làm nó ngủ giữa lúc đo.
  await set({ widgets: { clock: { layer: "top" } } });
  await report("Đồng hồ đang hiện");

  await set({ widgets: { clock: { layer: "normal" } } });
  // Lịch tổng quan ở lại: kịch bản cần một trang để ra lệnh, và widget tắt thì không còn trang.
  await set({ widgets: Object.fromEntries(WIDGETS.map((key) => [key, { visible: key === "calendar" }])) });
  await report("Chỉ còn Lịch tổng quan");

  await set({
    appearance: { skin: before.appearance.skin },
    clock: before.clock,
    widgets: Object.fromEntries(WIDGETS.map((key) => [key, { visible: before.widgets[key].visible, layer: before.widgets[key].layer }])),
  });
  calendar.close();
} finally {
  app.kill();
}

async function report(name) {
  await sleep(5000);
  const samples = Array.from({ length: SAMPLES }, sample);
  const mean = (key) => samples.reduce((sum, one) => sum + one[key], 0) / SAMPLES;
  console.log(`${name}: CPU ${mean("cpu").toFixed(2)}%, bộ nhớ riêng ${mean("memory").toFixed(0)} MB`);
}

// Lọc theo tên tiến trình: lọc theo dòng lệnh thôi sẽ tính cả PowerShell đang đo.
function sample() {
  const script = `
$ids = @(${app.pid}) + (Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object { $_.CommandLine -like "*vn.lunarwidget.preview*" }).ProcessId
$start = @{}; Get-Process -Id $ids -ErrorAction SilentlyContinue | ForEach-Object { $start[$_.Id] = $_.TotalProcessorTime.TotalMilliseconds }
Start-Sleep -Seconds ${SECONDS}
$cpu = 0; $memory = 0
Get-Process -Id @($start.Keys) -ErrorAction SilentlyContinue | ForEach-Object {
  $cpu += ($_.TotalProcessorTime.TotalMilliseconds - $start[$_.Id]) / ${SECONDS * 10}
  $memory += $_.PrivateMemorySize64 / 1MB
}
@{ cpu = $cpu; memory = $memory } | ConvertTo-Json -Compress
`;
  return JSON.parse(execFileSync("powershell", ["-NoProfile", "-Command", script], { encoding: "utf8" }));
}
