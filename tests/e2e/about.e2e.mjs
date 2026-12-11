// Trang "Giới thiệu" và mã mời cà phê.
import { check, connect, sleep, targets } from "./lib.mjs";

async function settingsPage(opener) {
  await opener.invoke("open_settings");
  for (let i = 0; i < 40; i += 1) {
    if ((await targets()).some((t) => t.url.includes("/settings.html"))) break;
    await sleep(250);
  }
  await sleep(1500);
  return connect("settings");
}

export default async function ({ calendar }) {
  const settings = await settingsPage(calendar);
  // Cùng sự kiện mà mục trong menu khay gửi tới cửa sổ Cài đặt đang mở.
  const focus = async (target) => {
    await calendar.invoke("plugin:event|emit_to", { target: { kind: "AnyLabel", label: "settings" }, event: "settings-focus", payload: target });
    await sleep(500);
  };
  const look = () =>
    settings.evaluate(`({
      title: document.querySelector('h1')?.textContent,
      text: document.querySelector('main').innerText,
      qr: document.querySelector('img[alt^="Mã QR"]')?.naturalWidth ?? 0,
      over: document.querySelector('main').scrollWidth - document.querySelector('main').clientWidth,
    })`);

  await focus("about");
  let seen = await look();
  check("Giới thiệu: tên, phiên bản, tác giả", seen.title === "Giới thiệu" && /Phiên bản \d+\.\d+\.\d+/.test(seen.text) && seen.text.includes("Anh Tiên Sinh"), seen.title);
  check("Giới thiệu: không tự bật mã QR", seen.qr === 0, String(seen.qr));

  await focus("donate");
  seen = await look();
  check("Mời cà phê: mã QR tải được", seen.qr > 0, String(seen.qr));
  for (const theme of ["light", "dark"]) {
    await calendar.invoke("update_config", { patch: { appearance: { theme } } });
    await sleep(600);
    await settings.shot(`about-${theme}.png`);
  }
  // Cỡ cửa sổ nhỏ nhất của Cài đặt.
  await settings.send("Emulation.setDeviceMetricsOverride", { width: 640, height: 440, deviceScaleFactor: 1, mobile: false });
  await sleep(400);
  seen = await look();
  check("Giới thiệu: không tràn ngang ở 640px", seen.over <= 0, String(seen.over));
  await settings.shot("about-small.png");
  for (const [slug, label] of [["general", "Chung"], ["widget", "Từng widget"], ["appearance", "Giao diện"]]) {
    await settings.evaluate(`[...document.querySelectorAll('nav button')].find(b => b.textContent.trim() === ${JSON.stringify(label)}).click()`);
    await sleep(400);
    seen = await look();
    check(`Cài đặt, tab ${label}: không tràn ngang ở 640px`, seen.title === label && seen.over <= 0, String(seen.over));
    await settings.shot(`settings-${slug}-small.png`);
    if (slug === "general") check("Cài đặt có bốn công tắc ngày lễ", (seen.text.match(/Ngày (truyền thống|kỷ niệm) (trên Tờ lịch|trong Nhắc nhở)/g) ?? []).length === 4);
    if (slug === "appearance") check("Cài đặt ghi rõ hạn chế của theme Đơn giản", seen.text.includes("Theme Đơn giản chỉ mở Lịch tổng quan và Tờ lịch"));
  }
  await settings.send("Emulation.clearDeviceMetricsOverride");

  await calendar.invoke("update_config", { patch: { appearance: { theme: "light" } } });
  check("Giới thiệu: không có lỗi console", settings.errors.length === 0, settings.errors.join(" | "));
  settings.close();
}
