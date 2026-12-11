// Các widget đồng bộ ngày, ngày tốt, nhắc nhở, chế độ xem.
import { calendarNow, check, isOpen, openAgain, reconnect, sleep, stillRunning, WIDGETS, waitOpen } from "./lib.mjs";

const SOURCE = "Nguồn: xemngay.com";

const state = async ({ calendar, tearoff, reminder }) => ({
  calendar: await calendar.evaluate(`document.querySelector('button[aria-pressed="true"][aria-label*="âm lịch"]')?.getAttribute('aria-label') ?? null`),
  tearoff: await tearoff.evaluate(`document.querySelector('time')?.getAttribute('datetime') ?? null`),
  reminder: await reminder.evaluate(`document.querySelector('main b')?.textContent ?? null`),
});

const click = (page, selector) => page.evaluate(`(() => { const e = document.querySelector(${JSON.stringify(selector)}); if (!e) return false; e.click(); return true; })()`);
const clickText = (page, selector, text) => page.evaluate(`[...document.querySelectorAll(${JSON.stringify(selector)})].find(b => b.textContent === ${JSON.stringify(text)}).click()`);

const type = (page, selector, value) =>
  page.evaluate(`(() => { const e = document.querySelector(${JSON.stringify(selector)});
    const proto = e.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(proto, 'value').set.call(e, ${JSON.stringify(value)});
    e.dispatchEvent(new Event('input', { bubbles: true })); })()`);

async function waitText(page, text) {
  for (let i = 0; i < 60; i++) {
    if (await page.evaluate(`document.body.innerText.includes(${JSON.stringify(text)})`)) return true;
    await sleep(250);
  }
  return false;
}

async function goodDays(w, now) {
  const { calendar, tearoff } = w;
  const fold = (open) => tearoff.evaluate(`(() => { const d = document.querySelector('details'); if (d && d.open !== ${open}) d.querySelector('summary').click(); })()`);
  await fold(false);
  await sleep(2500);
  const marks = await calendar.evaluate(`[...document.querySelectorAll('main button[aria-label*="âm lịch"]')].filter(b => /hoàn hảo|Hoàn hảo|Tuyệt vời|Rất tốt|Khá tốt/.test(b.getAttribute('aria-label'))).length`);
  check("lịch tháng đánh dấu ngày tốt", marks >= 3, String(marks));
  const best = await tearoff.evaluate(`(() => { const h = [...document.querySelectorAll('h2, h3')].find(x => x.textContent.startsWith('Ngày tốt nhất')); const d = h?.closest('details'); if (d && !d.open) d.open = true; const b = h?.closest('section').querySelectorAll('li button'); b?.[1]?.click(); return { count: b?.length ?? 0, day: Number(b?.[1]?.textContent.match(/^\\d+/)?.[0]) }; })()`);
  await sleep(900);
  const picked = await state(w);
  check("danh sách ngày tốt chọn ngày cho cả 3 widget", best.count >= 3 && picked.tearoff === now.iso(best.day) && picked.calendar?.startsWith(now.vi(best.day)), JSON.stringify({ best, picked }));
  await fold(true);
  await sleep(600);
  check("mở phong thủy thì ẩn danh sách ngày tốt", await tearoff.evaluate(`!document.body.innerText.includes('Ngày tốt nhất tháng')`));
  check("tờ lịch tải dữ liệu xemngay lúc mở", await waitText(tearoff, SOURCE));
}

async function syncing(w, now) {
  const { calendar, tearoff } = w;
  await click(calendar, `button[aria-label^="${now.vi(15)}"]`);
  await sleep(800);
  let s = await state(w);
  check("chọn ngày ở lịch -> 3 widget đổi", s.calendar?.startsWith(now.vi(15)) && s.tearoff === now.iso(15) && s.reminder?.includes(now.vi(15)), JSON.stringify(s));
  check("chi tiết ngày mới được đẩy tới tờ lịch", await waitText(tearoff, SOURCE));
  await click(tearoff, 'button[aria-label="Ngày sau"]');
  await sleep(800);
  s = await state(w);
  check("xé sang ngày sau -> đồng bộ ngược", s.calendar?.startsWith(now.vi(16)) && s.reminder?.includes(now.vi(16)), JSON.stringify(s));
  for (let i = 0; i < 5; i++) await click(tearoff, 'button[aria-label="Ngày sau"]'), await sleep(40);
  await sleep(3000);
  s = await state(w);
  check("bấm nhanh liên tiếp vẫn khớp ngày cuối", s.tearoff === now.iso(21) && s.calendar?.startsWith(now.vi(21)) && (await waitText(tearoff, SOURCE)), JSON.stringify(s));
}

/** Đổi ô "Lặp lại" như người dùng chọn trong danh sách. */
function choose(page, value) {
  return page.evaluate(`(() => { const s = document.querySelector('select[aria-label="Lặp lại"]'); Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set.call(s, '${value}'); s.dispatchEvent(new Event('change', { bubbles: true })); })()`);
}

async function reminders(w) {
  const { reminder } = w;
  const cycles = await reminder.evaluate(`[...document.querySelectorAll('select[aria-label="Lặp lại"] option')].map(o => o.textContent).join("|")`);
  check("đủ các chu kỳ lặp", cycles === "Không lặp|Hằng ngày|Hằng tuần|Hằng tháng|Hằng năm", cycles);
  const calendars = () => reminder.evaluate(`document.querySelectorAll('input[name="calendar"]').length`);
  const warningLabels = (filter = "true") => reminder.evaluate(`[...document.querySelectorAll('form fieldset label')].filter(l => { const box = l.querySelector('input[type="checkbox"]'); return box && ${filter}; }).map(l => l.textContent).join("|")`);
  const title = `Kiểm thử tự động ${Date.now()}`;
  const edited = `${title} (đã sửa)`;
  await type(reminder, 'input[aria-label="Tiêu đề sự kiện"]', title);
  await type(reminder, 'input[aria-label="Giờ nhắc (HH:MM)"]', "23:50");
  await type(reminder, 'textarea[aria-label="Ghi chú"]', "Ghi chú có dấu: giỗ tổ");
  const choices = await warningLabels();
  check("có đủ 6 mức báo", choices === "Đúng giờ|10 phút|30 phút|1 giờ|1 ngày|2 ngày", choices);
  await choose(reminder, "daily");
  await sleep(200);
  const daily = await warningLabels();
  check("lặp hằng ngày: chỉ báo trước tối đa 1 giờ, không hỏi âm dương", daily === "Đúng giờ|10 phút|30 phút|1 giờ" && (await calendars()) === 0, daily);
  await choose(reminder, "monthly");
  await sleep(200);
  check("lặp hằng tháng: chọn được dương hoặc âm", (await calendars()) === 2);
  await click(reminder, 'input[name="calendar"][value="lunar"]');
  await choose(reminder, "weekly");
  await choose(reminder, "monthly");
  await sleep(200);
  const kept = await reminder.evaluate(`document.querySelector('input[name="calendar"]:checked')?.value`);
  check("lướt qua chu kỳ khác rồi quay lại vẫn giữ âm lịch", kept === "lunar", kept);
  await clickText(reminder, "form fieldset label", "30 phút");
  await clickText(reminder, "form fieldset label", "1 ngày");
  await sleep(300);
  await reminder.shot("reminder-warnings.png");
  await click(reminder, 'button[type="submit"]');
  check("thêm nhắc nhở", await waitText(reminder, title));
  check("danh sách ghi các mức đã chọn", await waitText(reminder, "đúng giờ, 30 phút, 1 ngày"));
  check("danh sách ghi lặp hằng tháng âm lịch", await reminder.evaluate(`!!document.querySelector('li [aria-label="Hằng tháng (âm lịch)"]')`));
  await sleep(600);
  const s = await state(w);
  check("dấu nhắc nhở hiện trên lịch", s.calendar?.includes("có nhắc nhở"), s.calendar);
  await click(reminder, `button[aria-label="Sửa: ${title}"]`);
  await sleep(200);
  const checked = await warningLabels("box.checked");
  check("sửa lại thấy đúng các mức đã lưu", checked === "Đúng giờ|30 phút|1 ngày", checked);
  const repeat = await reminder.evaluate(`[document.querySelector('select[aria-label="Lặp lại"]').value, document.querySelector('input[name="calendar"]:checked')?.value].join(" ")`);
  check("sửa lại thấy đúng kiểu lặp đã lưu", repeat === "monthly lunar", repeat);
  await type(reminder, 'input[aria-label="Tiêu đề sự kiện"]', edited);
  await click(reminder, 'button[type="submit"]');
  check("sửa nhắc nhở", await waitText(reminder, "(đã sửa)"));
  const box = `input[aria-label="Đánh dấu hoàn thành: ${edited}"]`;
  await click(reminder, box);
  await sleep(600);
  check("đánh dấu hoàn thành", await reminder.evaluate(`document.querySelector(${JSON.stringify(box)})?.checked === true`));
  await click(reminder, `button[aria-label="Xóa: ${edited}"]`);
  await sleep(200);
  await click(reminder, 'li button[aria-label="Xóa"]');
  await sleep(800);
  check("xóa nhắc nhở", await reminder.evaluate(`!document.body.innerText.includes(${JSON.stringify(title)})`));
}

async function views(w, now) {
  const { calendar, tearoff } = w;
  await clickText(calendar, '[role="tab"]', "Tuần");
  await sleep(600);
  await calendar.shot("calendar-week.png");
  await clickText(calendar, '[role="tab"]', "Năm");
  await sleep(800);
  await calendar.shot("calendar-year.png");
  await click(calendar, `button[aria-label="Xem tháng 3 năm ${now.year}"]`);
  await sleep(600);
  check("bấm tháng ở chế độ Năm -> về Tháng", await calendar.evaluate(`document.querySelector('main h2').textContent === 'Tháng 3, ${now.year}'`));
  await clickText(calendar, "button", "Hôm nay");
  await sleep(2500);
  const s = await state(w);
  check("nút Hôm nay", s.tearoff === now.today, JSON.stringify(s));
  await click(tearoff, 'button[aria-label="Tải lại dữ liệu từ xemngay.com"]');
  await sleep(3000);
  check("làm mới dữ liệu thủ công", await tearoff.evaluate(`!document.querySelector('[role="alert"]') && document.body.innerText.includes(${JSON.stringify(SOURCE)})`));
  await clockFace(w);
  await windows(w);
  for (const [name, page] of Object.entries(w)) {
    const [scroll, width] = await page.evaluate(`[document.querySelector('main').scrollWidth, innerWidth]`);
    check(`${name} không tràn ngang`, scroll <= width, `${scroll}/${width}`);
    await page.shot(`${name}.png`);
  }
  await narrowest(w);
}

/** Thu hết về bề ngang nhỏ nhất của Tờ lịch, chữ thường và chữ 130%. */
async function narrowest(w) {
  const names = ["calendar", "tearoff", "reminder"];
  const before = (await w.calendar.invoke("get_config")).config.widgets;
  const set = (change) => w.calendar.invoke("update_config", { patch: { widgets: Object.fromEntries(names.map((n) => [n, change(n)])) } });
  await choose(w.reminder, "monthly");
  for (const fontScale of [100, 130]) {
    await set(() => ({ width: 316, fontScale }));
    await sleep(1500);
    for (const name of names) {
      const [width, outside] = await w[name].evaluate(`(() => {
        const out = [...document.querySelectorAll('button, input, select, label, h1, h2, [role=gridcell]')]
          .filter((el) => { const r = el.getBoundingClientRect(); return r.width > 1 && (r.left < 7 || r.right > innerWidth - 7); })
          .map((el) => el.getAttribute('aria-label') ?? el.textContent.slice(0, 20));
        return [innerWidth, out];
      })()`);
      check(`${name} hẹp 316, chữ ${fontScale}%: không gì tràn mép`, Math.abs(width - 316) <= 1 && outside.length === 0, `${width} ${outside.slice(0, 4).join(" | ")}`);
      await w[name].shot(`narrow-${name}-${fontScale}.png`);
      if (name === "reminder") {
        // Chữ đang chọn cộng mũi tên và lề của hệ thống phải lọt trong ô.
        const [need, room] = await w[name].evaluate(`(() => { const s = document.querySelector('select'); const c = document.createElement('canvas').getContext('2d'); c.font = getComputedStyle(s).font; return [Math.ceil(c.measureText(s.selectedOptions[0].textContent).width) + 36, s.clientWidth]; })()`);
        check(`chữ ${fontScale}%: ô chọn kiểu lặp đọc đủ chữ`, need <= room, `${need}/${room}`);
      }
    }
  }
  await choose(w.reminder, "none");
  await set((n) => ({ width: before[n].width, fontScale: before[n].fontScale }));
  await sleep(900);
}

async function hiddenInfo(clock) {
  await clock.invoke("update_config", { patch: { clock: { showInfo: false } } });
  await sleep(900);
  const size = () => clock.evaluate(`[innerWidth, innerHeight, document.querySelectorAll('section').length]`);
  let [width, height, plates] = await size();
  check("ẩn mô tả: cửa sổ chỉ còn mặt tròn", Math.abs(width - 316) <= 1 && Math.abs(height - 316) <= 2 && plates === 0, `${width}×${height}`);
  await clock.shot("clock-bare.png");
  await click(clock, 'button[aria-label="Cài đặt nhanh"]');
  await sleep(900);
  const drawer = await clock.evaluate(`(() => { const r = document.querySelector('section').getBoundingClientRect(); return [Math.ceil(r.bottom), innerHeight]; })()`);
  check("mở cài đặt nhanh thì cửa sổ cao thêm, không cắt", drawer[0] <= drawer[1], drawer.join("/"));
  await click(clock, 'button[aria-label="Đóng cài đặt nhanh"]');
  await sleep(900);
  [, height] = await size();
  check("đóng ngăn thì co lại", Math.abs(height - 316) <= 2, String(height));
}

/** Đồng hồ đặt sát đáy: mở ngăn thì dời lên, đóng thì về chỗ cũ, chỗ đã lưu không đổi. */
async function nearBottom(clock) {
  const saved = async () => (await clock.invoke("get_config")).config.widgets.clock.y;
  const before = await saved();
  const home = await clock.evaluate(`Math.round((screen.availTop + screen.availHeight - 340) * devicePixelRatio)`);
  await clock.invoke("update_config", { patch: { widgets: { clock: { y: home } } } });
  await sleep(900);
  await click(clock, 'button[aria-label="Cài đặt nhanh"]');
  await sleep(1200);
  const open = await clock.evaluate(`(() => { const r = document.querySelector('section').getBoundingClientRect(); return [Math.ceil(r.bottom), innerHeight, Math.round(screenY + r.bottom), screen.availTop + screen.availHeight]; })()`);
  check("sát đáy: ngăn cài đặt nằm trọn trên màn hình", open[0] <= open[1] && open[2] <= open[3] + 1, open.join("/"));
  check("sát đáy: chỗ đã lưu không đổi", (await saved()) === home, `${await saved()} / ${home}`);
  await click(clock, 'button[aria-label="Đóng cài đặt nhanh"]');
  await sleep(1200);
  const top = await clock.evaluate(`Math.round(screenY * devicePixelRatio)`);
  check("sát đáy: đóng ngăn thì về chỗ cũ", Math.abs(top - home) <= 2, `${top} / ${home}`);
  await clock.invoke("update_config", { patch: { widgets: { clock: { y: before } } } });
  await sleep(600);
}

async function clockFace(w) {
  let clock = w.clock;
  await hiddenInfo(clock);
  await nearBottom(clock);
  await clock.invoke("update_config", { patch: { clock: { showInfo: true } } });
  await sleep(900);
  check("đồng hồ hiện giờ có giây",await clock.evaluate(`/^\\d{2}:\\d{2}:\\d{2}$/.test(document.querySelector('time')?.textContent ?? '')`));
  check("đồng hồ hiện quẻ và canh giờ", await waitText(clock, "Giờ ") && (await clock.evaluate(`document.querySelectorAll('[data-yao]').length === 6`)));
  // Cửa sổ người dùng đang mở có thể che bản preview, khi đó đồng hồ ngủ: ghim lên khi đo kim.
  const pin = (layer) => clock.invoke("update_config", { patch: { widgets: { clock: { layer } } } });
  await pin("top");
  await sleep(800);
  const angle = `getComputedStyle(document.querySelector('[data-hand="second"]')).transform`;
  const first = await clock.evaluate(angle);
  await sleep(120);
  const second = await clock.evaluate(angle);
  check("kim giây trôi liên tục, không đợi đủ giây", first !== second, `${first} -> ${second}`);
  const moving = await clock.evaluate(`document.getAnimations().map((a) => a.effect.target.dataset.hand).filter(Boolean)`);
  check("chỉ kim giây chạy hoạt ảnh; kim giờ, phút đặt góc trực tiếp", moving.join() === "second", moving.join());
  const running = () => clock.evaluate(`document.getAnimations().filter((a) => a.effect.target.dataset.hand).length`);
  const show = (visible) => w.calendar.invoke("update_config", { patch: { widgets: { clock: { visible } } } });
  await show(false);
  check("tắt đồng hồ thì không còn trang web nào chạy", await waitOpen("clock", false));
  await show(true);
  clock = await reconnect(w, "clock");
  check("bật lại đồng hồ thì kim giây chạy", (await running()) === 1, String(await running()));
  await pin("top");
  await pin("normal");
  const fits = await clock.evaluate(`(() => { const s = document.querySelector('section'); return [s.scrollHeight, s.clientHeight]; })()`);
  check("bảng thông tin không bị cắt", fits[0] <= fits[1], fits.join("/"));
}

async function quickSettings(clock) {
  const patch = (value) => clock.invoke("update_config", { patch: value });
  await patch({ clock: { face: "ink", secondHand: true, bagua: "early" }, widgets: { clock: { opacity: 100 } } });
  await sleep(300);
  await click(clock, 'button[aria-label="Cài đặt nhanh"]');
  await sleep(200);
  const radio = (group, value) => click(clock, `input[name="${group}"][value="${value}"]`);
  await radio("face", "bagua");
  await radio("second", "off");
  await radio("bagua", "later");
  await type(clock, 'input[type="range"]', "80");
  await sleep(800);
  const saved = (await clock.invoke("get_config")).config;
  check("cài đặt nhanh lưu lựa chọn", saved.clock.face === "bagua" && saved.clock.secondHand === false && saved.clock.bagua === "later" && saved.widgets.clock.opacity === 80, JSON.stringify([saved.clock, saved.widgets.clock.opacity]));
  check("đổi áp ngay lên đồng hồ", await clock.evaluate(`document.querySelector('[data-face]').dataset.face === 'bagua' && !document.querySelector('[data-hand="second"]')`));
  const fits = await clock.evaluate(`(() => { const s = document.querySelector('section'); return [s.scrollHeight, s.clientHeight, s.scrollWidth, s.clientWidth]; })()`);
  check("ngăn cài đặt không bị cắt", fits[0] <= fits[1] && fits[2] <= fits[3], fits.join("/"));
  await clock.shot("clock-drawer.png");
  await clock.evaluate(`document.querySelector('section').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
  await sleep(300);
  check("Esc đóng ngăn, trở lại thông tin", await clock.evaluate(`!document.querySelector('input[type="range"]') && document.activeElement?.getAttribute('aria-label') === 'Cài đặt nhanh'`));
  await patch({ clock: { face: "ink", secondHand: true, bagua: "early" }, widgets: { clock: { opacity: 100 } } });
}

async function faces(clock) {
  const info = await clock.invoke("get_clock_info");
  const terms = ["Xuân Phân", "Thanh Minh", "Cốc Vũ", "Lập Hạ", "Tiểu Mãn", "Mang Chủng", "Hạ Chí", "Tiểu Thử", "Đại Thử", "Lập Thu", "Xử Thử", "Bạch Lộ", "Thu Phân", "Hàn Lộ", "Sương Giáng", "Lập Đông", "Tiểu Tuyết", "Đại Tuyết", "Đông Chí", "Tiểu Hàn", "Đại Hàn", "Lập Xuân", "Vũ Thủy", "Kinh Trập"];
  const show = async (patch) => {
    await clock.invoke("update_config", { patch: { clock: patch } });
    await sleep(900);
  };
  const active = (attribute) => clock.evaluate(`document.querySelector('[data-${attribute}][data-active]')?.getAttribute('data-${attribute}') ?? null`);
  await show({ face: "elements" });
  check("mặt Ngũ Hành sáng cung của giờ", (await active("element")) === info.hour.element);
  await clock.shot("clock-elements.png");
  await show({ face: "bagua", bagua: "early" });
  const top = () => clock.evaluate(`document.querySelector('[data-trigram]').dataset.trigram`);
  check("mặt Bát Quái: Tiên Thiên có Càn ở đỉnh, một quái được chỉ", (await top()) === "Càn" && (await active("trigram")) !== null);
  await clock.shot("clock-bagua.png");
  await show({ face: "bagua", bagua: "later" });
  check("Hậu Thiên có Ly ở đỉnh", (await top()) === "Ly");
  await show({ face: "luopan", bagua: "early" });
  check("mặt La Kinh sáng đúng tiết khí và canh giờ", (await active("term")) === terms[info.termIndex] && terms[info.termIndex] === info.solarTerm && (await active("branch")) !== null);
  await clock.shot("clock-luopan.png");
  await followsTheme(clock);
  await show({ face: "ink" });
}

async function followsTheme(clock) {
  const expected = { modern: ["minimal", "Segoe UI"], bloc: ["bloc", "Bahnschrift"], inkwash: ["ink", "Palatino"], taoist: ["bagua", "Cambria"] };
  await clock.invoke("update_config", { patch: { clock: { face: "theme", showInfo: false } } });
  for (const [skin, [face, font]] of Object.entries(expected)) {
    await clock.invoke("update_config", { patch: { appearance: { skin } } });
    await sleep(900);
    const [shown, family, over] = await clock.evaluate(`(() => { const t = document.querySelector('time'); return [document.querySelector('[data-face]').dataset.face, getComputedStyle(t).fontFamily, t.scrollWidth - t.clientWidth]; })()`);
    check(`theme ${skin}: mặt và phông số đi theo`, shown === face && family.includes(font) && over <= 0, `${shown} | ${family}`);
    await clock.shot(`clock-theme-${skin}.png`);
  }
  await clock.invoke("update_config", { patch: { appearance: { skin: "modern" }, clock: { showInfo: true }, widgets: { reminder: { visible: true }, clock: { visible: true } } } });
  await sleep(600);
}

async function sizes(clock) {
  const patch = (value) => clock.invoke("update_config", { patch: value });
  for (const scale of [75, 150, 100]) {
    await patch({ widgets: { clock: { scale } } });
    await sleep(900);
    // Bề ngang lẻ (316 × 75%) thì innerWidth làm tròn xuống: so với bề ngang thật của trang.
    // Đo mép dưới thật của bảng: scrollHeight của khung lệch 1px do làm tròn khi phóng to.
    const fits = await clock.evaluate(`(() => { const s = document.querySelector('section'); const m = document.querySelector('main'); return [s.scrollHeight - s.clientHeight, m.scrollWidth - Math.ceil(document.documentElement.getBoundingClientRect().width), Math.floor(s.getBoundingClientRect().bottom - innerHeight)]; })()`);
    check(`tỷ lệ ${scale}%: đồng hồ không bị cắt`, fits.every((over) => over <= 0), fits.join("/"));
  }
  await clock.evaluate(`document.documentElement.style.background = '#101010'`);
  for (const face of ["bagua", "ink"]) {
    await patch({ clock: { face } });
    await sleep(900);
    await clock.shot(`clock-dark-${face}.png`);
  }
  await clock.evaluate(`document.documentElement.style.background = ''`);
}

/** Nhắc nhở và Tờ lịch ở bốn theme, chữ 130%. */
async function themedSections({ reminder, tearoff }, now) {
  const marks = { modern: ["square", "chevron"], bloc: ["tick", "tab"], inkwash: ["brush", "seal"], taoist: ["diamond", "trigram"] };
  const title = `Giỗ ông nội ${Date.now()}`;
  await reminder.invoke("add_reminder", { input: { title, date: now.today, time: "23:55", repeat: "lunarYearly", note: "Mua hoa", warnings: [0] } });
  await reminder.invoke("update_config", { patch: { widgets: { reminder: { fontScale: 130 }, tearoff: { fontScale: 130 } } } });
  await tearoff.evaluate(`[...document.querySelectorAll('summary')].slice(0, 1).forEach(s => s.parentElement.open || s.click())`);
  for (const [skin, [box, section]] of Object.entries(marks)) {
    await reminder.invoke("update_config", { patch: { appearance: { skin } } });
    await sleep(1200);
    const look = await reminder.evaluate(`[document.querySelector('input[type="checkbox"].check')?.className ?? '', document.querySelectorAll('h2 .fold-${section}').length]`);
    // Theme mặc định không đặt dấu trước tiêu đề tĩnh.
    check(`theme ${skin}: ô tích và tiêu đề theo theme`, look[0].includes(`check-${box}`) && (section === "chevron" ? look[1] === 0 : look[1] >= 1), JSON.stringify(look));
    for (const [name, page] of [["reminder", reminder], ["tearoff", tearoff]]) {
      const over = await page.evaluate(`document.querySelector('main').scrollWidth - document.querySelector('main').clientWidth`);
      check(`theme ${skin}: ${name} chữ 130% không tràn ngang`, over <= 0, String(over));
      await page.shot(`themed-${name}-${skin}.png`);
    }
  }
  const agenda = await reminder.invoke("get_agenda");
  for (const item of agenda.today) if (item.title === title) await reminder.invoke("delete_reminder", { id: item.id });
  await reminder.invoke("update_config", { patch: { appearance: { skin: "modern" }, widgets: { reminder: { fontScale: 100, visible: true }, tearoff: { fontScale: 100 }, clock: { visible: true } } } });
}

export default async function (w) {
  const now = calendarNow();
  await goodDays(w, now);
  await syncing(w, now);
  await reminders(w);
  await views(w, now);
  await quickSettings(w.clock);
  await faces(w.clock);
  await sizes(w.clock);
  await themedSections(w, now);
}

/** Bật tắt liên tục và ẩn từ chính widget: app không treo, mỗi widget đúng một cửa sổ. */
async function windows(w) {
  const show = (visible) => w.calendar.invoke("update_config", { patch: { widgets: { reminder: { visible } } } });
  for (let i = 0; i < 5; i += 1) {
    await show(false);
    await show(true);
  }
  let reminder = await reconnect(w, "reminder");
  const count = async () => (await (await fetch("http://127.0.0.1:9333/json")).json()).filter((t) => t.url.includes("/reminder.html")).length;
  check("bật tắt liên tục: đúng một cửa sổ Nhắc nhở", (await count()) === 1, String(await count()));
  check("app vẫn trả lời", (await reminder.invoke("get_config")).config.widgets.reminder.visible === true);
  check("khay không để lại lời nhắn thừa", (await reminder.invoke("take_new_reminder")) === false);
  // Không đợi trả lời: cửa sổ gọi lệnh bị hủy ngay.
  void reminder.invoke("hide_widget");
  check("nút ẩn trên widget hủy cửa sổ", (await waitOpen("reminder", false)) && !(await isOpen("reminder")));
  await show(true);
  reminder = await reconnect(w, "reminder");
  check("bật lại thì danh sách hiện đủ", await reminder.evaluate(`!!document.querySelector('main form')`));

  // Không còn cửa sổ nào thì app vẫn phải ở lại khay (còn chuông báo).
  void w.calendar.invoke("update_config", { patch: { widgets: Object.fromEntries(WIDGETS.map((key) => [key, { visible: false }])) } });
  await sleep(4000);
  check("tắt hết widget thì app vẫn chạy ở khay", stillRunning());
  openAgain();
  const back = [];
  for (const name of WIDGETS) back.push(await waitOpen(name));
  check("tắt hết widget, mở app lần nữa thì hiện lại đủ", back.every(Boolean), back.join());
  for (const name of WIDGETS) await reconnect(w, name);

  const skin = (id) => w.calendar.invoke("update_config", { patch: { appearance: { skin: id } } });
  await skin("bloc");
  await skin("modern");
  check("chọn theme Đơn giản thì Đồng hồ và Nhắc nhở đóng", (await waitOpen("clock", false)) && (await waitOpen("reminder", false)));
  await w.calendar.invoke("update_config", { patch: { widgets: { reminder: { visible: true }, clock: { visible: true } } } });
  await reconnect(w, "reminder");
  await reconnect(w, "clock");
}
