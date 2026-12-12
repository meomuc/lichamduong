// Nhắc nhở: thêm, sửa, hoàn thành theo Lần xảy ra, xóa có xác nhận; lỗi biểu mẫu; chữ tiếng Việt qua ô nhập.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { check, sleep } from "../lib.mjs";
import { attach } from "./uia.mjs";

export default async function reminder(_ui, app) {
  const send = (id) => execFileSync(app.exe, ["--do", id], { env: { ...process.env, LUNAR_NATIVE_DATA: app.data }, stdio: "ignore" });
  const file = () => (existsSync(join(app.data, "reminders.json")) ? JSON.parse(readFileSync(join(app.data, "reminders.json"), "utf8")) : []);

  // Menu khay "Thêm nhắc nhở…" mở widget đang tắt.
  send("tray:new");
  await sleep(2500);
  const ui = attach(app.pid, "Nhắc nhở");
  check("Thêm nhắc nhở… ở khay mở widget Nhắc nhở", _ui.windowOpen("Nhắc nhở"));
  check("trống thì báo rõ hai danh sách", ui.has("Hôm nay không có nhắc nhở.") && ui.has("Chưa có nhắc nhở sắp tới."));

  ui.invoke("Thêm");
  await sleep(600);
  check("tiêu đề rỗng thì báo lỗi, không lưu", ui.has("Hãy nhập tiêu đề sự kiện") && file().length === 0);

  const title = "Họp nhóm đã xong — Giỗ ông";
  ui.setText("Tiêu đề sự kiện", title);
  ui.setText("Giờ nhắc (HH:MM)", "930");
  await sleep(300);
  ui.invoke("Thêm");
  await sleep(1000);
  const saved = file();
  check("thêm: ghi đúng định dạng reminders.json", saved.length === 1 && saved[0].title === title && saved[0].time === "09:30" && saved[0].repeat === "none" && Array.isArray(saved[0].warnings), JSON.stringify(saved[0] ?? {}).slice(0, 120));
  check("thêm: hiện trong danh sách, ô nhập được xóa", ui.names().some((n) => n === title) && ui.textOf("Tiêu đề sự kiện") === "");

  ui.invoke(`Đánh dấu hoàn thành: ${title}`);
  await sleep(800);
  check("hoàn thành: ghi theo ngày của lần xảy ra", (file()[0]?.doneDates ?? []).length === 1);
  check("hoàn thành: ô báo trạng thái đã chọn", ui.checked(`Đánh dấu hoàn thành: ${title}`));

  ui.invoke(`Sửa: ${title}`);
  await sleep(800);
  check("sửa: ô nhập nhận lại nội dung cũ", ui.textOf("Tiêu đề sự kiện") === title && ui.has("Hủy sửa") && ui.has("Lưu"));
  ui.setText("Tiêu đề sự kiện", "Đổi tên: ế ẩm ớ");
  ui.invoke("Lưu");
  await sleep(1000);
  check("sửa: lưu đè đúng mục, không thêm mục mới", file().length === 1 && file()[0].title === "Đổi tên: ế ẩm ớ" && (file()[0].doneDates ?? []).length === 1);

  ui.invoke("Xóa: Đổi tên: ế ẩm ớ");
  await sleep(600);
  check("xóa: hỏi xác nhận trước", ui.has("Xóa nhắc nhở này?") && file().length === 1);
  ui.invoke("Giữ lại");
  await sleep(500);
  check("giữ lại: không mất gì", file().length === 1 && !ui.has("Xóa nhắc nhở này?"));
  ui.invoke("Xóa: Đổi tên: ế ẩm ớ");
  await sleep(500);
  ui.invoke("Xóa");
  await sleep(1000);
  check("xóa: đã xóa khỏi file", file().length === 0 && ui.has("Hôm nay không có nhắc nhở."));
}
