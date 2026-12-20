// Menu chuột phải của widget: "Ẩn widget" chỉ ẩn đúng widget đó và app vẫn chạy.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { check, sleep } from "./common.mjs";
import { launch } from "./lib.mjs";
import { attach } from "./uia.mjs";

const WIDGETS = [
  ["Lịch tổng quan", "calendar"],
  ["Tờ lịch", "tearoff"],
  ["Nhắc nhở", "reminder"],
  ["Đồng hồ", "clock"],
];

const alive = (pid) => {
  try {
    return process.kill(pid, 0);
  } catch {
    return false;
  }
};

export default async function menu(_ui, shared) {
  const at = (x, y) => ({ visible: true, layer: "top", x, y });
  const app = await launch(shared.exe, { version: 1, widgets: { calendar: at(60, 60), tearoff: at(640, 60), reminder: at(1180, 60), clock: at(1180, 620) } });
  const ui = attach(app.pid);
  try {
    await sleep(2500);
    for (const [index, [title, key]] of WIDGETS.entries()) {
      const box = ui.rect(title);
      // "Ẩn widget" là mục cuối của menu.
      ui.menu(Math.round(box.x + box.w / 2), Math.round(box.y + 30), "{UP}{ENTER}");
      await sleep(1500);
      const running = alive(app.pid);
      check(`chuột phải ${title}, chọn Ẩn widget: app vẫn chạy`, running);
      if (!running) break;
      const rest = WIDGETS.slice(index + 1).map(([name]) => name);
      check(`chỉ ${title} bị ẩn`, !ui.windowOpen(title) && rest.every((name) => ui.windowOpen(name)));
      const saved = JSON.parse(readFileSync(join(app.data, "settings.json"), "utf8"));
      check(`${title}: đã lưu trạng thái ẩn`, saved.widgets[key].visible === false);
    }
  } finally {
    app.kill();
  }
}
