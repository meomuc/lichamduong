// Đồng hồ: mở bằng cài đặt, chữ số giờ chạy mỗi giây (kể cả khi tắt kim giây), bị cửa sổ khác phủ kín thì
// ngừng vẽ và chạy lại khi hết bị che (ADR 0004). Dữ liệu riêng, không đụng app đã cài.
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { check, sleep } from "./common.mjs";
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

  // La Kinh, bảng thông tin, ngăn cài đặt nhanh.
  const app = await launch(shared.exe, { version: 1, widgets: { clock: { visible: true, x: 600, y: 300 } }, clock: { face: "luopan", showInfo: true } });
  const ui = attach(app.pid, TITLE);
  const saved = () => JSON.parse(readFileSync(join(app.data, "settings.json"), "utf8"));
  try {
    await sleep(2000);
    check("La Kinh mở được cùng bảng thông tin phong thủy", ui.windowOpen(TITLE) && ui.has("Thông tin phong thủy"));
    check("bảng nêu giờ Hoàng/Hắc Đạo và quẻ", ui.names().some((n) => /^Giờ .+ · (Hoàng|Hắc) Đạo$/.test(n)) && ui.names().some((n) => n.startsWith("Quẻ ")));
    check("mặt đồng hồ có nút Ẩn widget", ui.has("Ẩn widget"));
    check("ngăn cài đặt nhanh đóng sẵn, có nút nhãn rõ", ui.has("Cài đặt nhanh") && !ui.has("Đóng cài đặt nhanh"));

    ui.invoke("Cài đặt nhanh");
    await sleep(900);
    check("mở ngăn: đủ ba mặt, bật mặt hiện tại", ui.has("Mặt đồng hồ: La Kinh") && ui.has("Mặt đồng hồ: Pháp luân") && ui.has("Mặt đồng hồ: Theo theme") && ui.checked("Mặt đồng hồ: La Kinh"));
    check("mở ngăn thì bảng thông tin nhường chỗ", !ui.names().some((n) => /^Giờ .+ · (Hoàng|Hắc) Đạo$/.test(n)) && ui.has("Đóng cài đặt nhanh"));

    ui.invoke("Mặt đồng hồ: Pháp luân");
    await sleep(900);
    check("chọn Pháp luân: ghi vào settings.json", saved().clock.face === "dharma");
    ui.invoke("Kim giây: Tắt");
    await sleep(700);
    check("tắt kim giây: ghi vào settings.json", saved().clock.secondHand === false && ui.checked("Kim giây: Tắt"));
    const before = saved().widgets.clock.opacity;
    ui.invoke("Giảm độ đậm");
    await sleep(700);
    check("giảm độ đậm 5%: ghi vào settings.json", saved().widgets.clock.opacity === before - 5, String(saved().widgets.clock.opacity));
    ui.invoke("Thông tin phong thủy: Tắt");
    await sleep(700);
    check("tắt thông tin: ghi vào settings.json", saved().clock.showInfo === false);

    ui.press("Tăng độ đậm", "{ESC}");
    await sleep(900);
    check("Esc đóng ngăn cài đặt nhanh", ui.has("Cài đặt nhanh") && !ui.has("Đóng cài đặt nhanh"));
  } finally {
    app.kill();
  }
}
