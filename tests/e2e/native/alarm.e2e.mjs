// Cửa sổ báo: phủ màn hình khi đến giờ, Alt+F4 không đóng được, "Nhắc lại sau 5 phút", "Tắt" ghi "đã báo",
// mở lại app thì báo lại, tắt chế độ bắt buộc thì không mở Cửa sổ báo.
import { execFileSync, spawn } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { check, sleep } from "./common.mjs";
import { launch } from "./lib.mjs";
import { attach } from "./uia.mjs";

const TITLE = "Nhắc nhở đến giờ";
const pad = (n) => String(n).padStart(2, "0");
const iso = (d) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;

/** Một nhắc nhở hẹn đúng phút hiện tại, đã lưu từ một giờ trước. */
function due(id, title) {
  const now = new Date();
  const saved = new Date(now.getTime() - 3600_000);
  return {
    id,
    title,
    date: iso(now),
    time: `${pad(now.getHours())}:${pad(now.getMinutes())}`,
    repeat: "none",
    note: "Mang theo laptop",
    doneDates: [],
    warnings: [0],
    notified: [],
    updatedAt: `${iso(saved)}T${pad(saved.getHours())}:${pad(saved.getMinutes())}:00`,
  };
}

/** Gửi WM_CLOSE (như Alt+F4) tới mọi cửa sổ báo của tiến trình. */
function closeLikeAltF4(pid) {
  execFileSync(
    "powershell",
    [
      "-NoProfile",
      "-Command",
      `Add-Type -AssemblyName UIAutomationClient; foreach ($w in [System.Windows.Automation.AutomationElement]::RootElement.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition)) { if ($w.Current.ProcessId -eq [int]$env:UIA_PID -and $w.Current.Name -eq '${TITLE}') { try { $w.GetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern).Close() } catch {} } }`,
    ],
    { env: { ...process.env, UIA_PID: String(pid) }, stdio: "ignore" },
  );
}

const notified = (app) => {
  const file = join(app.data, "reminders.json");
  return existsSync(file) ? JSON.parse(readFileSync(file, "utf8")).flatMap((r) => r.notified ?? []) : [];
};

export default async function alarm(_ui, shared) {
  const exe = shared.exe;
  const app = await launch(exe, { version: 1 }, [due("a1", "Họp thử")]);
  let ui = attach(app.pid, TITLE);
  try {
    await sleep(2500);
    check("đến giờ: Cửa sổ báo mở", ui.windowOpen(TITLE));
    check("nêu tiêu đề, ghi chú và ngày âm", ["Họp thử", "Mang theo laptop"].every((t) => ui.has(t)) && ui.names().some((n) => n.startsWith("Âm lịch")));
    check("có nút Nhắc lại sau 5 phút và Tắt", ui.has("Nhắc lại sau 5 phút") && ui.has("Tắt: Họp thử"));
    check("cửa sổ luôn trên cùng", (ui.flags(TITLE).ex & 0x8) !== 0);
    check("mở ra chưa ghi đã báo", notified(app).length === 0);

    closeLikeAltF4(app.pid);
    await sleep(800);
    check("Alt+F4 không đóng được Cửa sổ báo", ui.windowOpen(TITLE) && notified(app).length === 0);

    // Mở lại app lúc chưa tắt: báo lại.
    app.kill();
    await sleep(1200);
    const again = spawn(exe, [], { env: { ...process.env, LUNAR_NATIVE_DATA: app.data }, stdio: "ignore" });
    try {
      await sleep(3000);
      ui = attach(again.pid, TITLE);
      check("mở lại app chưa tắt: báo lại", ui.windowOpen(TITLE) && ui.has("Họp thử"));

      ui.invoke("Nhắc lại sau 5 phút");
      await sleep(1000);
      check("nhắc lại: cửa sổ đóng, chưa ghi đã báo", !ui.windowOpen(TITLE) && notified(app).length === 0);

      again.kill();
      await sleep(1200);
      const third = spawn(exe, [], { env: { ...process.env, LUNAR_NATIVE_DATA: app.data }, stdio: "ignore" });
      try {
        await sleep(3000);
        ui = attach(third.pid, TITLE);
        check("hoãn không giữ qua lần mở lại: báo lại", ui.windowOpen(TITLE));
        await sleep(1200);
        ui.invoke("Tắt: Họp thử");
        await sleep(1000);
        check("Tắt: cửa sổ đóng và ghi đã báo", !ui.windowOpen(TITLE) && notified(app).length === 1);
      } finally {
        third.kill();
      }
    } finally {
      again.kill();
    }
  } finally {
    app.kill();
  }

  // Tắt chế độ bắt buộc: không mở Cửa sổ báo, vẫn ghi đã báo để khỏi báo lại.
  const quiet = await launch(exe, { version: 1, general: { blockingAlarm: false } }, [due("b1", "Uống thuốc")]);
  try {
    await sleep(2500);
    check("tắt chế độ bắt buộc: không mở Cửa sổ báo", !attach(quiet.pid, TITLE).windowOpen(TITLE));
    check("tắt chế độ bắt buộc: gửi thông báo rồi ghi đã báo", notified(quiet).length === 1);
  } finally {
    quiet.kill();
  }
}
