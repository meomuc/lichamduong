// Đồng hồ: mở bằng cài đặt, chữ số giờ chạy mỗi giây (kể cả khi tắt kim giây), bị cửa sổ khác phủ kín thì
// ngừng vẽ và chạy lại khi hết bị che (ADR 0004). Dữ liệu riêng, không đụng app đã cài.
import { spawn } from "node:child_process";
import { check, sleep } from "../lib.mjs";
import { launch } from "./lib.mjs";
import { attach } from "./uia.mjs";

const TITLE = "Đồng hồ";
const shown = (ui) => ui.names().find((n) => /^\d\d:\d\d:\d\d$/.test(n)) ?? "";

/** Một cửa sổ thường (không trong suốt) phủ kín mọi màn hình, đang được làm việc. */
function cover() {
  const script = `Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.Form; $f.FormBorderStyle = 'None'; $f.StartPosition = 'Manual'; $b = [System.Windows.Forms.SystemInformation]::VirtualScreen; $f.Bounds = $b; $f.Show(); $f.TopMost = $true; $f.TopMost = $false; $n = 0; while ($true) { if ($n % 5 -eq 0) { $f.Activate() }; $n++; [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 100 }`;
  return spawn("powershell", ["-NoProfile", "-Command", script], { stdio: "ignore" });
}

export default async function clock(_ui, shared) {
  for (const secondHand of [true, false]) {
    const app = await launch(shared.exe, { version: 1, widgets: { clock: { visible: true, x: 600, y: 300 } }, clock: { secondHand } });
    const ui = attach(app.pid, TITLE);
    try {
      await sleep(1500);
      check(`đồng hồ mở (kim giây ${secondHand ? "bật" : "tắt"})`, ui.windowOpen(TITLE));
      const a = shown(ui);
      check("có chữ số giờ HH:MM:SS", a !== "", a);
      await sleep(2200);
      const b = shown(ui);
      check("chữ số giờ chạy tiếp", b !== "" && b !== a, `${a} -> ${b}`);
      if (secondHand) {
        const veil = cover();
        try {
          await sleep(3500);
          const frozenAt = shown(ui);
          await sleep(3000);
          check("bị phủ kín: ngừng vẽ", shown(ui) === frozenAt && frozenAt !== "", `${frozenAt} / ${shown(ui)}`);
        } finally {
          veil.kill();
        }
        await sleep(2500);
        const c = shown(ui);
        await sleep(1500);
        check("hết bị che: chạy lại", shown(ui) !== c, `${c} -> ${shown(ui)}`);
      }
    } finally {
      app.kill();
    }
  }
}
