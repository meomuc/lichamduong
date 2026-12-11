// Mỗi theme nhớ lựa chọn riêng; mọi theme × chế độ không tràn ngang ở chữ 130%.
import { check, sleep } from "./lib.mjs";

const SKINS = ["modern", "bloc", "inkwash", "taoist", "vajrayana", "yinyang", "zen"];
const MODES = ["light", "dark"];

export default async function (widgets) {
  const { calendar } = widgets;
  const set = (appearance) => calendar.invoke("update_config", { patch: { appearance } });
  const accent = async () => (await calendar.invoke("get_config")).config.appearance.accent;
  const scaled = (fontScale) => calendar.invoke("update_config", { patch: { widgets: { calendar: { fontScale }, tearoff: { fontScale }, reminder: { fontScale } } } });

  await set({ skin: "modern" });
  await set({ theme: "light", accent: "#b91c1c" });
  await set({ skin: "taoist" });
  await set({ accent: "#9c2416" });
  await set({ skin: "modern" });
  const modern = await accent();
  await set({ skin: "taoist" });
  const taoist = await accent();
  check("mỗi theme nhớ màu nhấn riêng", modern === "#b91c1c" && taoist === "#9c2416", `${modern} / ${taoist}`);
  await set({ accent: "#644806" });
  await set({ skin: "modern" });
  await set({ accent: "#1e3a8a" });

  const { face } = (await calendar.invoke("get_config")).config.clock;
  await calendar.invoke("update_config", { patch: { clock: { face: "theme" } } });
  await scaled(130);
  for (const skin of SKINS) {
    const papers = new Set();
    const dials = new Set();
    for (const theme of MODES) {
      await set({ skin });
      await set({ theme });
      await sleep(1200);
      papers.add(await calendar.evaluate(`getComputedStyle(document.documentElement).getPropertyValue('--color-paper')`));
      dials.add(await widgets.clock.evaluate(`getComputedStyle(document.querySelector('.clock-root')).getPropertyValue('--clock-dial')`));
      for (const [name, page] of Object.entries(widgets)) {
        const over = await page.evaluate(`document.querySelector('main').scrollWidth - document.querySelector('main').clientWidth`);
        check(`${skin}/${theme}: ${name} không tràn ngang`, over <= 0, String(over));
        await page.shot(`theme-${skin}-${theme}-${name}.png`);
      }
    }
    check(`${skin}: mặt đồng hồ đổi theo chế độ`, dials.size === MODES.length, [...dials].join(" / "));
    check(`${skin}: hai chế độ có nền khác nhau`, papers.size === MODES.length, [...papers].join(" / "));
  }
  // Số ngày hai chữ số phải nằm lọt đĩa giữa mandala (45% bề ngang) ở chữ 130%.
  await set({ skin: "vajrayana" });
  await sleep(1200);
  const day = await widgets.tearoff.evaluate(`(() => { const t = document.querySelector('main time'); t.textContent = '28'; const r = document.createRange(); r.selectNodeContents(t); return [r.getBoundingClientRect().width, t.parentElement.getBoundingClientRect().width * 0.45]; })()`);
  check("Mật Tông: số ngày nằm trong đĩa mandala", day[0] > 0 && day[0] <= day[1], day.map(Math.round).join("/"));
  // Vòng con giáp nhỏ nhất: tỷ lệ 75%.
  const zoom = (scale) => calendar.invoke("update_config", { patch: { widgets: { tearoff: { scale } } } });
  await set({ skin: "yinyang" });
  await scaled(100);
  await zoom(75);
  await sleep(1500);
  await widgets.tearoff.shot("yinyang-tearoff-75.png");
  await zoom(100);
  await calendar.invoke("update_config", { patch: { clock: { face } } });
  for (const skin of SKINS.toReversed()) {
    await set({ skin });
    await set({ theme: skin === "taoist" ? "dark" : "light" });
  }
}
