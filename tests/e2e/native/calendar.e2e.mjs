// Lịch tổng quan: đổi chế độ Tuần, Tháng, Năm; lùi, tiến; bấm ngày thì Tờ lịch đổi theo; Ngày tốt có trạng thái.
import { addDays, check, dayLabel, dayMonth, sleep } from "./common.mjs";
import { attach } from "./uia.mjs";

export default async function calendar(_ui, app) {
  const cal = attach(app.pid, "Lịch tổng quan");
  const sheet = attach(app.pid, "Tờ lịch");
  const title = () => cal.names().find((n) => /^(Tháng \d+, \d+|Năm \d+|\d\d\/\d\d – )/.test(n)) ?? "";

  const today = new Date();
  const year = today.getFullYear();
  const monthTitle = (date) => `Tháng ${date.getMonth() + 1}, ${date.getFullYear()}`;
  const weekTitle = (date) => {
    // Tuần bắt đầu từ Thứ Hai.
    const monday = addDays(date, -((date.getDay() + 6) % 7));
    const sunday = addDays(monday, 6);
    return `${dayMonth(monday)} – ${dayMonth(sunday)}/${sunday.getFullYear()}`;
  };
  // Một ngày khác hôm nay nhưng cùng tháng, để bấm thử.
  const tomorrow = addDays(today, 1);
  const other = tomorrow.getMonth() === today.getMonth() ? tomorrow : addDays(today, -1);

  const box = _ui.rect("Lịch tổng quan");
  check("cửa sổ đủ cao cho lưới 6 hàng và phần tóm tắt", box.h > 500 && box.w > 300, `${box.w}x${box.h}`);
  check("mở ở chế độ Tháng của hôm nay", title() === monthTitle(today), title());
  check("có đủ ba tab Tuần, Tháng, Năm", ["Tuần", "Tháng", "Năm"].every((t) => cal.has(t)));
  check("ô hôm nay có nhãn đầy đủ", cal.has(dayLabel(today), true));

  cal.invoke("Tiến");
  await sleep(500);
  check("Tiến sang tháng sau", title() === monthTitle(new Date(year, today.getMonth() + 1, 1)), title());
  cal.invoke("Lùi");
  await sleep(500);
  check("Lùi về tháng trước", title() === monthTitle(today), title());

  // Bấm một ngày: Tờ lịch (widget khác) đổi theo.
  cal.invoke(dayLabel(other), true);
  await sleep(800);
  check("bấm một ngày thì Tờ lịch đổi theo", sheet.has(dayLabel(other), true), dayLabel(other));
  check("ô đang chọn báo trạng thái chọn", cal.checked(dayLabel(other), true) && !cal.checked(dayLabel(today), true));
  check("tab Tháng báo đang chọn", cal.checked("Tháng") && !cal.checked("Năm"));

  cal.invoke("Hôm nay");
  await sleep(800);
  check("Hôm nay chọn lại ngày hôm nay", sheet.has(dayLabel(today), true));

  cal.invoke("Tuần");
  await sleep(500);
  check("chế độ Tuần: tiêu đề là khoảng ngày", title() === weekTitle(today), title());
  cal.invoke("Tiến");
  await sleep(500);
  check("Tiến một tuần", title() === weekTitle(addDays(today, 7)), title());

  cal.invoke("Năm");
  await sleep(500);
  check("chế độ Năm: tiêu đề là năm", title() === `Năm ${year}`, title());
  check("chế độ Năm: có 12 tháng bấm được", cal.has(`Xem tháng 3 năm ${year}`));
  cal.invoke(`Xem tháng 3 năm ${year}`);
  await sleep(500);
  check("bấm một tháng thì sang chế độ Tháng", title() === `Tháng 3, ${year}`, title());

  // Ngày tốt cần mạng: chấp nhận cả "đã tải" lẫn "lỗi có nút thử lại", không chấp nhận kẹt ở "đang tải".
  cal.invoke("Hôm nay");
  await sleep(9000);
  const names = cal.names();
  const loading = names.includes("Đang tải ngày tốt…");
  const failed = names.some((n) => n.startsWith("Chưa tải được ngày tốt"));
  check("Ngày tốt không kẹt ở trạng thái đang tải", !loading);
  check("Ngày tốt: đã tải có chú giải, hoặc lỗi có nút thử lại", failed ? cal.has("Thử tải lại ngày tốt") : names.includes("Rất đẹp"), failed ? "lỗi" : "đã tải");
}
