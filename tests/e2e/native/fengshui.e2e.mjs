// Mục dưới Tờ lịch: Phong thủy (Chi tiết ngày), Ngày tốt nhất khi Phong thủy gập, Xem ngày theo tuổi.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { check, sleep, two } from "./common.mjs";
import { launch } from "./lib.mjs";
import { attach } from "./uia.mjs";

// Tờ lịch cao tối đa gấp đôi cỡ thu gọn: phần dưới phải cuộn mới thấy (và UIA mới liệt kê).
function scroll(ui, notches) {
  const box = ui.rect();
  ui.wheel(Math.round(box.x + box.w / 2), Math.round(box.y + box.h / 2), notches);
}

export default async function fengshui(ui, app) {
  const today = new Date();
  const month = today.getMonth() + 1;
  const year = today.getFullYear();
  const bestRow = new RegExp(`^\\d\\d/${two(month)}/${year}, `);
  const state = () => JSON.parse(readFileSync(join(app.data, "ui-state.json"), "utf8"));

  check("có mục Phong thủy và nút làm mới", ui.has("Phong thủy") && ui.has("Tải lại dữ liệu từ xemngay.com"));
  // Cần mạng: chấp nhận "đã tải" hoặc "mất mạng có nút thử lại", không chấp nhận kẹt ở đang tải.
  await sleep(9000);
  const names = ui.names();
  check("Chi tiết ngày không kẹt ở trạng thái đang tải", !names.includes("Đang tải dữ liệu phong thủy"));
  const loaded = names.includes("Nguồn: xemngay.com") || names.includes("Xung ngày");
  check("Chi tiết ngày: đã tải, hoặc lịch âm vẫn đúng kèm nút thử lại", loaded || (names.includes("Thử lại") && names.some((n) => n.startsWith("Tiết khí:"))), loaded ? "đã tải" : "mất mạng");

  scroll(ui, 30);
  await sleep(800);
  check("chưa có ngày sinh thì mời nhập", ui.has("Nhập ngày sinh để xem ngày tốt, xấu hợp với tuổi bạn.") && ui.has("Mở Cài đặt"));
  scroll(ui, -30);
  await sleep(800);

  ui.invoke("Phong thủy");
  await sleep(1500);
  check("gập Phong thủy: được nhớ trong ui-state.json", state().fengshuiOpen === false);
  check("gập Phong thủy: hiện Ngày tốt nhất của tháng", ui.has(`Ngày tốt nhất tháng ${month}/${year}`));
  check("gập Phong thủy: chi tiết biến mất", !ui.names().includes("Nguồn: xemngay.com") && !ui.names().some((n) => n.startsWith("Tiết khí:")));

  await sleep(8000);
  const rows = ui.names().filter((n) => bestRow.test(n));
  check("Ngày tốt nhất: có danh sách, hoặc lỗi kèm nút thử lại", rows.length > 0 || ui.has("Thử lại"), `${rows.length} ngày`);
  if (rows.length > 0) {
    const date = rows[0].slice(0, 10);
    ui.invoke(rows[0].slice(0, 12), true);
    await sleep(1000);
    check("bấm một Ngày tốt nhất thì Tờ lịch chọn ngày đó", ui.names().some((n) => n.includes(date)) && ui.checked(`${date}, `, true), date);
  }

  ui.invoke("Phong thủy");
  await sleep(1000);
  check("mở lại Phong thủy: có lại nội dung", ui.names().some((n) => n === "Nguồn: xemngay.com" || n === "Nên làm" || n.startsWith("Tiết khí:") || n === "Đang tải dữ liệu phong thủy"));
  check("mở lại Phong thủy: ẩn Ngày tốt nhất", !ui.names().some((n) => n.startsWith("Ngày tốt nhất tháng")) && state().fengshuiOpen === true);

  // Xem ngày theo tuổi: một bản chạy riêng đã có ngày sinh.
  const second = await launch(app.exe, { version: 1, general: { birthDate: "1985-06-15" }, widgets: { tearoff: { x: 100, y: 100 }, calendar: { visible: false } } });
  try {
    const other = attach(second.pid);
    await sleep(9000);
    scroll(other, 30);
    await sleep(800);
    const seen = other.names();
    const age = seen.some((n) => n.startsWith("Sinh ") && n.endsWith("âm lịch"));
    check("Xem ngày theo tuổi: có kết quả, hoặc lỗi kèm nút thử lại", age || seen.includes("Thử lại"), age ? "đã tải" : "lỗi");
    check("Có ngày sinh thì không còn lời mời nhập", !seen.includes("Nhập ngày sinh để xem ngày tốt, xấu hợp với tuổi bạn."));
  } finally {
    second.kill();
  }
}
