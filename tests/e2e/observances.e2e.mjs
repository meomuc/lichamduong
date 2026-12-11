// Ngày lễ trên Tờ lịch và ba tab của Nhắc nhở, ở bề ngang nhỏ nhất và chữ lớn nhất.
import { calendarNow, check, sleep } from "./lib.mjs";

export default async function (widgets) {
  const { calendar, tearoff, reminder } = widgets;
  const set = (patch) => calendar.invoke("update_config", { patch });
  const before = (await calendar.invoke("get_config")).config;
  const size = (width, fontScale) => set({ widgets: Object.fromEntries(["tearoff", "reminder"].map((key) => [key, { width: width ?? before.widgets[key].width, fontScale }])) });
  const show = (observances) => set({ general: { observances } });
  const all = { traditional: { sheet: true, list: true }, modern: { sheet: true, list: true } };
  const over = (page) => page.evaluate(`document.querySelector('main').scrollWidth - document.querySelector('main').clientWidth`);
  const sheetText = () => tearoff.evaluate(`document.querySelector('[aria-label="Ngày lễ và kỷ niệm"]')?.innerText ?? ""`);
  const tabs = () => reminder.evaluate(`[...document.querySelectorAll('[role=tab]')].map((t) => t.textContent + (t.getAttribute('aria-selected') === 'true' ? '*' : ''))`);

  await show(all);
  await size(316, 130);
  await calendar.invoke("select_date", { date: "2026-09-02" });
  await sleep(1500);
  check("Tờ lịch ghi rõ ngày nghỉ", /nghỉ lễ/i.test(await sheetText()) && (await sheetText()).includes("Quốc khánh"), await sheetText());
  check("Tờ lịch 316, chữ 130%: không tràn ngang", (await over(tearoff)) <= 0);
  await tearoff.shot("observances-tearoff.png");

  await show({ modern: { sheet: false } });
  await sleep(800);
  check("tắt nhóm Kỷ niệm thì Tờ lịch ẩn tên ngày", (await sheetText()) === "", await sheetText());
  await show(all);

  await reminder.evaluate(`document.querySelector('#tab-personal').click()`);
  await sleep(500);
  check("Nhắc nhở có ba tab", (await tabs()).join("|") === "Cá nhân*|Truyền thống|Kỷ niệm", (await tabs()).join("|"));
  await reminder.evaluate(`document.querySelector('#tab-personal').dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }))`);
  await sleep(800);
  const rows = () => reminder.evaluate(`document.querySelectorAll('#reminder-panel li').length`);
  check("phím mũi tên sang tab Truyền thống, hiện 6 ngày", (await tabs())[1].endsWith("*") && (await rows()) === 6, `${(await tabs()).join("|")} / ${await rows()}`);
  check("Nhắc nhở 316, chữ 130%: không tràn ngang", (await over(reminder)) <= 0, String(await over(reminder)));
  const squeezed = await reminder.evaluate(`[...document.querySelectorAll('[role=tab]')].filter((t) => t.scrollWidth > t.clientWidth).map((t) => t.textContent)`);
  check("tên tab đọc đủ chữ", squeezed.length === 0, squeezed.join(", "));
  await reminder.shot("observances-traditional.png");

  await reminder.evaluate(`document.querySelector('#tab-modern').click()`);
  await sleep(800);
  await reminder.shot("observances-modern.png");
  const picked = await reminder.evaluate(`(() => { const row = document.querySelector('#reminder-panel li button'); row.click(); return row.querySelector('b').textContent; })()`);
  await sleep(800);
  const selected = (await calendar.invoke("get_selection")).info.date;
  check("bấm một ngày thì chọn ngày đó", `${selected.slice(8)}/${selected.slice(5, 7)}` === picked, `${picked} / ${selected}`);

  await show({ modern: { list: false } });
  await sleep(800);
  check("tắt trong Cài đặt thì mất tab, về Cá nhân", (await tabs()).join("|") === "Cá nhân*|Truyền thống", (await tabs()).join("|"));
  await show({ traditional: { list: false } });
  await sleep(800);
  check("chỉ còn Cá nhân thì ẩn thanh tab", (await tabs()).length === 0);

  await reminder.evaluate(`localStorage.removeItem('reminder-tab')`);
  await show(before.general.observances);
  await size(null, 100);
  await calendar.invoke("select_date", { date: calendarNow().today });
}
