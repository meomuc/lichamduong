// Cài đặt: mở từ khay, đổi mục Chung và Từng widget có hiệu lực và ghi vào settings.json, đóng thì giải phóng.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { check, sleep } from "./common.mjs";
import { launch } from "./lib.mjs";
import { attach } from "./uia.mjs";

const TITLE = "Cài đặt";

export default async function settings(_ui, shared) {
  const app = await launch(shared.exe, { version: 1, widgets: { tearoff: { x: 300, y: 200 }, calendar: { visible: false } } });
  const saved = () => JSON.parse(readFileSync(join(app.data, "settings.json"), "utf8"));
  const send = (id) => execFileSync(app.exe ?? shared.exe, ["--do", id], { env: { ...process.env, LUNAR_NATIVE_DATA: app.data }, stdio: "ignore" });
  const ui = attach(app.pid, TITLE);
  try {
    send("tray:settings");
    await sleep(2500);
    check("Cài đặt mở từ khay", ui.windowOpen(TITLE));
    check("mục Chung có đủ nhóm", ["Hệ thống", "Khởi động cùng Windows", "Ngày lễ và kỷ niệm", "Ngày kỷ niệm trong Nhắc nhở"].every((n) => ui.has(n)));
    check("công tắc báo trạng thái bật", ui.checked("Ngày kỷ niệm trong Nhắc nhở"));

    ui.invoke("Ngày kỷ niệm trong Nhắc nhở");
    await sleep(900);
    check("tắt ngày kỷ niệm trong Nhắc nhở: ghi file, công tắc tắt", saved().general.observances.modern.list === false && !ui.checked("Ngày kỷ niệm trong Nhắc nhở"));

    ui.invoke("Từng widget");
    await sleep(900);
    check("tab Từng widget: chọn được bốn widget", ["Lịch tổng quan", "Tờ lịch", "Nhắc nhở", "Đồng hồ"].every((n) => ui.has(`Chọn widget: ${n}`)));
    ui.invoke("Chọn widget: Tờ lịch");
    await sleep(900);
    ui.invoke("Khóa vị trí");
    await sleep(900);
    check("khóa Tờ lịch: ghi đúng widget", saved().widgets.tearoff.locked === true && saved().widgets.calendar.locked === false);

    ui.invoke("Lớp hiển thị: Trên cùng");
    await sleep(900);
    check("đổi lớp thành Trên cùng", saved().widgets.tearoff.layer === "top");



    ui.invoke("Giao diện");
    await sleep(900);
    // Thẻ theme xếp hai hàng nên mục dưới nằm ngoài khung: cuộn tới mới có trong cây UI Automation.
    const scroll = async (notches) => {
      const box = ui.rect(TITLE);
      ui.wheel(Math.round(box.x + box.w * 0.65), Math.round(box.y + box.h / 2), notches);
      await sleep(700);
    };
    const reach = async (name) => {
      for (let i = 0; i < 12 && !ui.has(name); i++) await scroll(2);
      return ui.has(name);
    };
    check("tab Giao diện: có chế độ màu", ["Chế độ màu: Sáng", "Chế độ màu: Tối", "Chế độ màu: Trong mờ"].every((n) => ui.has(n)) && ui.checked("Chế độ màu: Sáng"));
    check("tab Giao diện: có mặt đồng hồ", await reach("Mặt đồng hồ: La Kinh"));
    await scroll(-20);
    check("có ba thẻ theme, Đơn giản đang chọn", ["Đơn giản", "Thiền · Liên Hoa", "Đình Làng · Sen Gốm"].every((n) => ui.has(`Chọn theme: ${n}`)) && ui.checked("Chọn theme: Đơn giản"));
    ui.invoke("Chế độ màu: Tối");
    await sleep(900);
    check("chọn Tối: ghi file, nút báo đang chọn", saved().appearance.theme === "dark" && ui.checked("Chế độ màu: Tối"));

    ui.invoke("Chọn theme: Đình Làng · Sen Gốm");
    await sleep(1500);
    check("chọn Đình Làng: ghi file, thẻ báo đang chọn, chế độ màu của theme đó", saved().appearance.skin === "bloc" && ui.checked("Chọn theme: Đình Làng · Sen Gốm") && ui.checked("Chế độ màu: Sáng"));
    await reach("Màu nhấn: Gỗ lim");
    ui.invoke("Màu nhấn: Gỗ lim");
    await sleep(900);
    check("đổi màu nhấn của Đình Làng", saved().appearance.accent === "#6b3e1f" && ui.checked("Màu nhấn: Gỗ lim"));
    await scroll(-20);
    ui.invoke("Chọn theme: Đơn giản");
    await sleep(1500);
    check("về Đơn giản: nhớ chế độ Tối, cất màu của Đình Làng, tắt Đồng hồ và Nhắc nhở", saved().appearance.theme === "dark" && saved().appearance.looks.bloc.accent === "#6b3e1f" && saved().widgets.clock.visible === false && saved().widgets.reminder.visible === false);

    send("tray:donate");
    await sleep(1500);
    check("mục Ủng hộ ở khay mở trang Giới thiệu", ui.has("Mời tác giả ly cà phê") && ui.has("Ủng hộ tác giả"));

        check("Tờ lịch vẫn mở sau khi đổi (thấy ngay)", _ui.windowOpen("Tờ lịch"));
  } finally {
    // Đóng cửa sổ Cài đặt: app vẫn chạy, cửa sổ biến mất.
    execFileSync("powershell", ["-NoProfile", "-Command", `Add-Type -AssemblyName UIAutomationClient; foreach ($w in [System.Windows.Automation.AutomationElement]::RootElement.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition)) { if ($w.Current.ProcessId -eq [int]$env:UIA_PID -and $w.Current.Name -eq '${TITLE}') { try { $w.GetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern).Close() } catch {} } }`], { env: { ...process.env, UIA_PID: String(app.pid) }, stdio: "ignore" });
    await sleep(1000);
    check("đóng Cài đặt: cửa sổ biến mất, app còn chạy", !ui.windowOpen(TITLE) && attach(app.pid, "Tờ lịch").windowOpen("Tờ lịch"));
    app.kill();
  }
}
