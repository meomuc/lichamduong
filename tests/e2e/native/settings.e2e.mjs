// Cài đặt: mở từ khay, đổi mục Chung và Từng widget có hiệu lực và ghi vào settings.json, đóng thì giải phóng.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { check, sleep } from "./common.mjs";
import { launch } from "./lib.mjs";
import { attach } from "./uia.mjs";

const TITLE = "Cài đặt";

// Hộp chọn màu của Windows (lớp #32770) thuộc tiến trình app: báo lớp của cửa sổ chủ, rồi bấm OK.
const picker = (pid) =>
  execFileSync("powershell", ["-NoProfile", "-Command", `Add-Type @'
using System;using System.Text;using System.Runtime.InteropServices;
public class Dlg{
public delegate bool P(IntPtr h,IntPtr l);
[DllImport("user32.dll")]static extern bool EnumWindows(P p,IntPtr l);
[DllImport("user32.dll")]static extern uint GetWindowThreadProcessId(IntPtr h,out uint p);
[DllImport("user32.dll")]static extern bool IsWindowVisible(IntPtr h);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetClassName(IntPtr h,StringBuilder s,int n);
[DllImport("user32.dll")]static extern IntPtr GetWindow(IntPtr h,uint c);
[DllImport("user32.dll")]static extern bool PostMessage(IntPtr h,uint m,IntPtr w,IntPtr l);
static string ClassOf(IntPtr h){var s=new StringBuilder(100);GetClassName(h,s,100);return s.ToString();}
public static string Accept(uint pid){
  string owner="";
  EnumWindows((h,l)=>{uint p;GetWindowThreadProcessId(h,out p);
    if(p==pid&&IsWindowVisible(h)&&ClassOf(h)=="#32770"){var o=GetWindow(h,4);owner=o==IntPtr.Zero?"(không)":ClassOf(o);PostMessage(h,0x111,(IntPtr)1,IntPtr.Zero);}
    return true;},IntPtr.Zero);
  return owner;
}}
'@
[Dlg]::Accept(${pid})`], { encoding: "utf8" }).trim();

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

    check("chuông ngày lễ: tắt mặc định, nhắc đúng ngày", ["Nhắc ngày truyền thống", "Nhắc ngày kỷ niệm", "Nhắc trước: Đúng ngày"].every((n) => ui.has(n)) && !ui.checked("Nhắc ngày truyền thống") && ui.checked("Nhắc trước: Đúng ngày"));
    ui.invoke("Nhắc ngày truyền thống");
    await sleep(900);
    check("bật nhắc ngày truyền thống: ghi file, công tắc bật", saved().general.observances.traditional.remind === true && ui.checked("Nhắc ngày truyền thống"));
    ui.invoke("Nhắc trước: 1 ngày trước");
    await sleep(900);
    check("nhắc trước 1 ngày: ghi file, nút đang chọn", saved().general.observances.remindBefore === 1440 && ui.checked("Nhắc trước: 1 ngày trước"));

    ui.invoke("Từng widget");
    await sleep(900);
    check("tab Từng widget: chọn được bốn widget", ["Lịch tổng quan", "Tờ lịch", "Nhắc nhở", "Đồng hồ"].every((n) => ui.has(`Chọn widget: ${n}`)));
    ui.invoke("Chọn widget: Đồng hồ");
    await sleep(900);
    check("Đồng hồ: có mặt đồng hồ và thông tin phong thủy", ui.has("Mặt đồng hồ: La Kinh") && ui.has("Thông tin phong thủy"));
    ui.invoke("Chọn widget: Tờ lịch");
    await sleep(900);
    ui.invoke("Khóa vị trí");
    await sleep(900);
    check("khóa Tờ lịch: ghi đúng widget", saved().widgets.tearoff.locked === true && saved().widgets.calendar.locked === false);

    ui.invoke("Lớp hiển thị: Trên cùng");
    await sleep(900);
    check("đổi lớp thành Trên cùng", saved().widgets.tearoff.layer === "top");

    const button = "Màu chữ: mở bảng chọn màu";
    for (let i = 0; i < 12 && !ui.has(button); i++) {
      const box = ui.rect(TITLE);
      ui.wheel(Math.round(box.x + box.w * 0.65), Math.round(box.y + box.h / 2), 2);
      await sleep(700);
    }
    ui.invoke(button);
    await sleep(2000);
    const owner = picker(app.pid);
    check("hộp chọn màu mở, có cửa sổ Cài đặt làm chủ", owner !== "" && owner !== "(không)", owner);
    await sleep(900);
    check("bấm OK: màu được ghi qua luồng chờ", /^#[0-9a-f]{6}$/.test(saved().widgets.tearoff.textColor ?? ""));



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
    check("tab Giao diện: có chế độ màu, mặt đồng hồ đã chuyển đi", ["Chế độ màu: Sáng", "Chế độ màu: Tối", "Chế độ màu: Trong mờ"].every((n) => ui.has(n)) && ui.checked("Chế độ màu: Sáng") && !ui.has("Mặt đồng hồ: La Kinh"));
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
