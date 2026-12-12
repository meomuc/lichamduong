// Lịch tổng quan: đổi chế độ Tuần, Tháng, Năm; lùi, tiến; bấm ngày thì Tờ lịch đổi theo; Ngày tốt có trạng thái.
import { check, sleep } from "./common.mjs";
import { attach } from "./uia.mjs";

export default async function calendar(_ui, app) {
  const cal = attach(app.pid, "Lịch tổng quan");
  const sheet = attach(app.pid, "Tờ lịch");
  const title = () => cal.names().find((n) => /^(Tháng \d+, \d+|Năm \d+|\d\d\/\d\d – )/.test(n)) ?? "";

  const box = _ui.rect("Lịch tổng quan");
  check("cửa sổ đủ cao cho lưới 6 hàng và phần tóm tắt", box.h > 500 && box.w > 300, `${box.w}x${box.h}`);
  check("mở ở chế độ Tháng của hôm nay", title() === "Tháng 12, 2026", title());
  check("có đủ ba tab Tuần, Tháng, Năm", ["Tuần", "Tháng", "Năm"].every((t) => cal.has(t)));
  check("ô hôm nay có nhãn đầy đủ", cal.has("Thứ Bảy, 12/12/2026", true));

  cal.invoke("Tiến");
  await sleep(500);
  check("Tiến sang tháng sau", title() === "Tháng 1, 2027", title());
  cal.invoke("Lùi");
  await sleep(500);
  check("Lùi về tháng trước", title() === "Tháng 12, 2026", title());

  // Bấm một ngày: Tờ lịch (widget khác) đổi theo.
  cal.invoke("Chủ Nhật, 13/12/2026", true);
  await sleep(800);
  check("bấm 13/12 thì Tờ lịch đổi theo", sheet.has("Chủ Nhật, 13/12/2026", true));
  check("ô đang chọn báo trạng thái chọn", cal.checked("Chủ Nhật, 13/12/2026", true) && !cal.checked("Thứ Bảy, 12/12/2026", true));
  check("tab Tháng báo đang chọn", cal.checked("Tháng") && !cal.checked("Năm"));

  cal.invoke("Hôm nay");
  await sleep(800);
  check("Hôm nay chọn lại ngày hôm nay", sheet.has("Thứ Bảy, 12/12/2026", true));

  cal.invoke("Tuần");
  await sleep(500);
  check("chế độ Tuần: tiêu đề là khoảng ngày", title() === "07/12 – 13/12/2026", title());
  cal.invoke("Tiến");
  await sleep(500);
  check("Tiến một tuần", title() === "14/12 – 20/12/2026", title());

  cal.invoke("Năm");
  await sleep(500);
  check("chế độ Năm: tiêu đề là năm", title() === "Năm 2026", title());
  check("chế độ Năm: có 12 tháng bấm được", cal.has("Xem tháng 3 năm 2026"));
  cal.invoke("Xem tháng 3 năm 2026");
  await sleep(500);
  check("bấm một tháng thì sang chế độ Tháng", title() === "Tháng 3, 2026", title());

  // Ngày tốt cần mạng: chấp nhận cả "đã tải" lẫn "lỗi có nút thử lại", không chấp nhận kẹt ở "đang tải".
  cal.invoke("Hôm nay");
  await sleep(9000);
  const names = cal.names();
  const loading = names.includes("Đang tải ngày tốt…");
  const failed = names.some((n) => n.startsWith("Chưa tải được ngày tốt"));
  check("Ngày tốt không kẹt ở trạng thái đang tải", !loading);
  check("Ngày tốt: đã tải có chú giải, hoặc lỗi có nút thử lại", failed ? cal.has("Thử tải lại ngày tốt") : names.includes("Rất đẹp"), failed ? "lỗi" : "đã tải");
}
