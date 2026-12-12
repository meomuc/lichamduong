// Cờ cửa sổ: Độ đậm, Ghim trên cùng, Khóa vị trí, Bấm xuyên, lớp Desktop (chủ sở hữu Progman).
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { check, sleep } from "./common.mjs";
import { launch } from "./lib.mjs";
import { attach } from "./uia.mjs";

const WS_EX_TOPMOST = 0x8;
const WS_EX_TRANSPARENT = 0x20;
const WS_EX_LAYERED = 0x80000;

export default async function flags(ui, app) {
  const send = (id) => execFileSync(app.exe, ["--do", id], { env: { ...process.env, LUNAR_NATIVE_DATA: app.data }, stdio: "ignore" });
  const saved = () => JSON.parse(readFileSync(join(app.data, "settings.json"), "utf8")).widgets.tearoff;

  const start = ui.flags();
  check("Độ đậm 50% đặt đúng lên cửa sổ", start.alpha === 127 && (start.ex & WS_EX_LAYERED) !== 0, JSON.stringify(start));
  check("lớp Thường: không TOPMOST", (start.ex & WS_EX_TOPMOST) === 0);

  ui.invoke("Ghim trên cùng");
  await sleep(1200);
  check("Ghim: nhãn thành Bỏ ghim", ui.has("Bỏ ghim"));
  check("Ghim: cửa sổ TOPMOST", (ui.flags().ex & WS_EX_TOPMOST) !== 0);
  check("Ghim: lưu layer top", saved().layer === "top", String(saved().layer));
  ui.invoke("Bỏ ghim");
  await sleep(1200);
  check("Bỏ ghim: hết TOPMOST", (ui.flags().ex & WS_EX_TOPMOST) === 0);

  send("ctx:tearoff:lock");
  await sleep(800);
  const locked = ui.rect();
  const grab = { x: Math.round(locked.x + locked.w / 2), y: Math.round(locked.y + 28 * (locked.w / 356)) };
  ui.drag(grab.x, grab.y, 120, 90);
  await sleep(1200);
  const after = ui.rect();
  check("Khóa vị trí: kéo không dịch chuyển", after.x === locked.x && after.y === locked.y, `${locked.x},${locked.y} -> ${after.x},${after.y}`);
  send("ctx:tearoff:lock");
  await sleep(800);

  send("tray:click-through");
  await sleep(1200);
  const through = ui.flags();
  check("Bấm xuyên: WS_EX_TRANSPARENT", (through.ex & WS_EX_TRANSPARENT) !== 0, JSON.stringify(through));
  check("Bấm xuyên: Độ đậm vẫn giữ", through.alpha === 127, String(through.alpha));
  send("tray:click-through");
  await sleep(1200);
  check("Tắt Bấm xuyên: hết WS_EX_TRANSPARENT", (ui.flags().ex & WS_EX_TRANSPARENT) === 0);

  // Lớp Desktop ở một bản chạy riêng (thư mục dữ liệu khác nên chạy song song được).
  const second = await launch(app.exe, { version: 1, widgets: { tearoff: { x: 900, y: 300, layer: "desktop", opacity: 70 } } });
  try {
    const desk = attach(second.pid).flags();
    check("Desktop: có chủ sở hữu Progman", desk.owner === "Progman", desk.owner);
    check("Desktop: Độ đậm 70%", desk.alpha === 178, String(desk.alpha));
  } finally {
    second.kill();
  }
}
