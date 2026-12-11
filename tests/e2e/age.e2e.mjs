// "Xem ngày theo tuổi" với ngày sinh GIẢ 15/06/1985: không dùng ngày sinh thật ở đây.
import { existsSync, readdirSync } from "node:fs";
import { calendarNow, check, connect, sleep } from "./lib.mjs";

const DATA = `${process.env.APPDATA}/vn.lunarwidget.preview`;
const SECTION = `document.querySelector('section[aria-label="Xem ngày theo tuổi"]')`;

const walk = (dir) =>
  existsSync(dir) ? readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? (e.name === "EBWebView" ? [] : walk(`${dir}/${e.name}`)) : [e.name])) : [];
const ageFiles = () => walk(DATA).filter((name) => name.startsWith("age-"));

export default async function ({ calendar, tearoff }) {
  const now = calendarNow();
  const update = async (patch) => {
    await calendar.invoke("update_config", { patch });
    await sleep(900);
  };
  const text = () => tearoff.evaluate(`${SECTION}.innerText`);
  const waitFor = async (needle, tries = 40) => {
    for (let i = 0; i < tries; i++) {
      if ((await text()).includes(needle)) return true;
      await sleep(500);
    }
    return false;
  };
  const fold = (open) => tearoff.evaluate(`(() => { const d = ${SECTION}.querySelector('details'); if (d.open !== ${open}) d.querySelector('summary').click(); })()`);
  const fits = () => tearoff.evaluate(`(() => { const s = ${SECTION}; return s.scrollWidth <= s.clientWidth; })()`);

  await fold(true);
  await sleep(600);
  check("mục nằm ngay dưới Phong thủy", await tearoff.evaluate(`(() => { const t = [...document.querySelectorAll('summary h2, summary h3')].map(h => h.textContent); return t.indexOf('Xem ngày theo tuổi') === t.indexOf('Phong thủy') + 1; })()`));
  check("chưa nhập ngày sinh thì hướng dẫn nhập", await waitFor("Mở Cài đặt", 4));

  await tearoff.evaluate(`[...${SECTION}.querySelectorAll('button')].find(b => b.textContent.includes('Mở Cài đặt')).click()`);
  await sleep(2500);
  const settings = await connect("settings");
  await settings.evaluate(`[...document.querySelectorAll('button')].find(b => b.textContent.trim() === 'Chung')?.click()`);
  await sleep(500);
  const type = (value) =>
    settings.evaluate(`(() => { const i = document.querySelector('input[inputmode="numeric"]'); i.focus(); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, ${JSON.stringify(value)}); i.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  const saved = async () => (await calendar.invoke("get_config")).config.general.birthDate;
  await type("15/06/198");
  await sleep(700);
  check("đang gõ dở năm thì chưa lưu", (await saved()) === null);
  await type("15/06/1985");
  await sleep(900);
  check("lưu ngày sinh từ Cài đặt", (await saved()) === "1985-06-15");
  await settings.shot("settings-birth.png");

  check("tự tra ngày theo tuổi", await waitFor("Sinh 27/04/1985 âm lịch"));
  const body = await text();
  check("có ngày xung, ngày tốt, tháng và năm xung", ["Ngày xung tuổi", "Ngày tốt hợp tuổi", "Tháng âm xung tuổi:", "Năm không hợp tuổi:"].every((part) => body.includes(part)));
  check("tên file cache không chứa ngày sinh", ageFiles().join() === `age-${now.year}-${now.month}.json`, ageFiles().join());

  const clicked = await tearoff.evaluate(`(() => { const b = ${SECTION}.querySelector('li button'); b.click(); return Number(b.textContent.match(/^\\d+/)?.[0]); })()`);
  await sleep(1200);
  const selected = await calendar.evaluate(`document.querySelector('main button[aria-pressed="true"][aria-label*="âm lịch"]')?.getAttribute('aria-label') ?? ''`);
  check("bấm một ngày trong mục thì lịch chọn ngày đó", selected.startsWith(now.vi(clicked)), `${clicked} | ${selected.slice(0, 10)}`);

  for (const skin of ["modern", "bloc", "inkwash", "taoist"]) {
    await update({ appearance: { skin } });
    check(`${skin}: không tràn ngang`, await fits());
    await tearoff.shot(`age-${skin}.png`);
  }
  await update({ widgets: { tearoff: { fontScale: 130 } } });
  check("chữ 130% không tràn ngang", await fits());
  await update({ widgets: { tearoff: { fontScale: 100 }, reminder: { visible: true }, clock: { visible: true } }, appearance: { skin: "modern" } });

  const tall = await tearoff.evaluate(`${SECTION}.offsetHeight`);
  await fold(false);
  await sleep(900);
  const short = await tearoff.evaluate(`${SECTION}.offsetHeight`);
  check("thu gọn được và nhớ trạng thái", short < tall && (await tearoff.evaluate(`localStorage.getItem('tearoff.ageOpen')`)) === "0", `${tall} -> ${short}`);
  await fold(true);

  await settings.evaluate(`[...document.querySelectorAll('button')].find(b => b.textContent === 'Xóa').click()`);
  await sleep(1500);
  check("xóa ngày sinh: mục về lời hướng dẫn", await waitFor("Mở Cài đặt", 4));
  check("xóa ngày sinh: cache theo tuổi cũng mất", ageFiles().length === 0, ageFiles().join());
  settings.close();
}
