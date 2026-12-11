// Mỗi theme nhớ lựa chọn riêng; mọi theme × chế độ không tràn ngang ở chữ 130%.
import { check, sleep } from "./lib.mjs";

const SKINS = ["modern", "bloc", "inkwash", "taoist", "vajrayana", "yinyang", "zen"];
const MODES = ["light", "dark"];

export default async function (widgets) {
  const { calendar } = widgets;
  // Chọn theme Đơn giản sẽ tắt Đồng hồ và Nhắc nhở; kịch bản này cần đủ bốn cửa sổ.
  const set = (appearance) => calendar.invoke("update_config", { patch: { appearance, widgets: { reminder: { visible: true }, clock: { visible: true } } } });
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
  await zen(widgets, set, scaled);
  await calendar.invoke("update_config", { patch: { clock: { face } } });
  for (const skin of SKINS.toReversed()) {
    await set({ skin });
    await set({ theme: skin === "taoist" ? "dark" : "light" });
  }
}

/** Thiền: vành Pháp luân nhích theo giây; tờ lịch, lịch và nhắc nhở ở bề ngang 316. */
async function zen(widgets, set, scaled) {
  const { calendar, clock, tearoff } = widgets;
  const before = (await calendar.invoke("get_config")).config;
  const names = ["calendar", "tearoff", "reminder"];
  const widths = (width) => calendar.invoke("update_config", { patch: { widgets: Object.fromEntries(names.map((n) => [n, { width: width ?? before.widgets[n].width }])) } });
  const second = (secondHand) => calendar.invoke("update_config", { patch: { clock: { face: "theme", secondHand }, widgets: { clock: { layer: secondHand ? "top" : before.widgets.clock.layer } } } });
  const angle = () => clock.evaluate(`document.querySelector('[data-wheel]')?.style.transform ?? ""`);

  await set({ skin: "zen" });
  await set({ theme: "light" });
  await second(true);
  await sleep(1500);
  const turned = [await angle()];
  await sleep(1300);
  turned.push(await angle());
  check("Thiền: vành Pháp luân nhích theo giây", turned[0] !== "" && turned[0] !== turned[1], turned.join(" -> "));
  await second(false);
  await sleep(1500);
  check("Thiền: tắt kim giây thì vành đứng yên", (await angle()) === "rotate(0deg)", await angle());
  await second(true);

  await widths(316);
  await scaled(100);
  for (const theme of ["light", "dark"]) {
    await set({ theme });
    await sleep(1500);
    for (const name of [...names, "clock"]) await widgets[name].shot(`zen-${theme}-${name}.png`);
    const cut = await tearoff.evaluate(`(() => { const q = document.querySelector('blockquote'); const r = q.getBoundingClientRect(); return [q.scrollWidth - q.clientWidth, Math.ceil(r.right - innerWidth)]; })()`);
    check(`Thiền/${theme} 316: câu trích dẫn không bị cắt`, cut[0] <= 0 && cut[1] < 0, cut.join("/"));
    // Đọc màu thật trên trang: lớp CSS đúng tên vẫn có thể ra màu sai.
    const trim = await tearoff.evaluate(`getComputedStyle(document.querySelector('[data-knot]')).color`);
    check(`Thiền/${theme}: nút thắt tô màu đồng`, trim === (theme === "light" ? "rgb(197, 160, 89)" : "rgb(212, 175, 55)"), trim);
    const hub = await tearoff.evaluate(`(() => { const d = [...document.querySelectorAll('details')].find((e) => e.querySelector('.fold-wheel')); if (!d) return null; const was = d.open; const read = (open) => { d.open = open; return getComputedStyle(d.querySelector('.fold-wheel circle + circle')).fill; }; const r = [read(false), read(true)]; d.open = was; return r; })()`);
    check(`Thiền/${theme}: mục mở và mục đóng khác nhau`, hub !== null && hub[0] !== hub[1], String(hub));
  }
  // Chữ lớn nhất trên bề ngang nhỏ nhất.
  await scaled(130);
  await sleep(1500);
  for (const name of names) {
    const over = await widgets[name].evaluate(`document.querySelector('main').scrollWidth - document.querySelector('main').clientWidth`);
    check(`Thiền 316, chữ 130%: ${name} không tràn ngang`, over <= 0, String(over));
  }
  await scaled(100);
  await calendar.invoke("update_config", { patch: { clock: { secondHand: before.clock.secondHand }, widgets: { clock: { layer: before.widgets.clock.layer } } } });
  await widths(null);
}
