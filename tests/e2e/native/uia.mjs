// Điều khiển file chạy native qua Windows UI Automation (PowerShell, không cần thư viện).
import { execFileSync } from "node:child_process";

const HEAD = `
Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
$ErrorActionPreference = 'Stop'
$top = [System.Windows.Automation.AutomationElement]::RootElement.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition)
$root = $null
$all = @()
# Một widget thường có một cửa sổ; Cửa sổ báo có một cửa sổ cho mỗi màn hình: gom hết.
foreach ($w in $top) { if ($w.Current.ProcessId -eq [int]$env:UIA_PID -and $w.Current.Name -eq $env:UIA_TITLE) { if (-not $root) { $root = $w }; $all += @($w.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)) } }
if (-not $root) { throw 'chưa có cửa sổ' }
function Find($name, $prefix) {
  foreach ($e in $all) { $n = $e.Current.Name; if ($n -ceq $name -or ($prefix -and $n.StartsWith($name))) { return $e } }
  return $null
}
`;

function run(pid, body, title = "Tờ lịch") {
  const script = `[Console]::OutputEncoding=[Text.Encoding]::UTF8; ${HEAD}\n${body}`;
  const out = execFileSync("powershell", ["-NoProfile", "-Command", script], {
    encoding: "utf8",
    env: { ...process.env, UIA_PID: String(pid), UIA_TITLE: title },
  });
  return out.trim();
}

function run0(pid, script) {
  return execFileSync("powershell", ["-NoProfile", "-Command", script], { encoding: "utf8", env: { ...process.env, UIA_PID: String(pid) } }).trim();
}

const quote = (text) => `'${String(text).replace(/'/g, "''")}'`;

/** Cửa sổ của tiến trình `pid`. `prefix` cho phép tìm theo phần đầu của nhãn. */
const MOUSE = `
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
Add-Type @'
using System;using System.Runtime.InteropServices;
public class Mouse{[DllImport("user32.dll")]public static extern bool SetProcessDPIAware();[DllImport("user32.dll")]public static extern void mouse_event(uint f,int x,int y,uint d,int e);}
'@
[Mouse]::SetProcessDPIAware() | Out-Null
`;

export function attach(pid, widget = "Tờ lịch") {
  return {
    /** Khung ngoài của cửa sổ widget (pixel vật lý). */
    rect: (title = "Tờ lịch") =>
      JSON.parse(
        run0(
          pid,
          `Add-Type -AssemblyName UIAutomationClient; ${MOUSE} foreach ($w in [System.Windows.Automation.AutomationElement]::RootElement.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition)) { if ($w.Current.ProcessId -eq [int]$env:UIA_PID -and $w.Current.Name -eq '${title}') { $b = $w.Current.BoundingRectangle; @{ x = [int]$b.X; y = [int]$b.Y; w = [int]$b.Width; h = [int]$b.Height } | ConvertTo-Json -Compress } }`,
        ),
      ),
    /** Cờ Win32 của cửa sổ: kiểu mở rộng, độ đậm layered (0-255) và lớp chủ sở hữu. Tìm bằng EnumWindows vì UIA không liệt kê cửa sổ do Progman làm chủ. */
    flags: (title = "Tờ lịch") =>
      JSON.parse(
        run0(
          pid,
          `Add-Type @'
using System;using System.Text;using System.Runtime.InteropServices;
public class Flags{
public delegate bool P(IntPtr h,IntPtr l);
[DllImport("user32.dll")]public static extern bool EnumWindows(P p,IntPtr l);
[DllImport("user32.dll")]public static extern uint GetWindowThreadProcessId(IntPtr h,out uint p);
[DllImport("user32.dll")]public static extern bool IsWindowVisible(IntPtr h);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern int GetWindowText(IntPtr h,StringBuilder s,int n);
[DllImport("user32.dll")]public static extern int GetWindowLong(IntPtr h,int i);
[DllImport("user32.dll")]public static extern IntPtr GetWindow(IntPtr h,uint c);
[DllImport("user32.dll")]public static extern bool GetLayeredWindowAttributes(IntPtr h,out uint k,out byte a,out uint f);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern int GetClassName(IntPtr h,StringBuilder s,int n);
}
'@
$script:found = [IntPtr]::Zero
[Flags]::EnumWindows({param($h,$l) $p=0; [Flags]::GetWindowThreadProcessId($h,[ref]$p)|Out-Null; if ($p -eq [uint32]$env:UIA_PID -and [Flags]::IsWindowVisible($h)) { $s=New-Object Text.StringBuilder 100; [Flags]::GetWindowText($h,$s,100)|Out-Null; if ($s.ToString() -eq '${title}') { $script:found = $h } }; $true},[IntPtr]::Zero)|Out-Null
$h = $script:found
$k = 0; $a = 255; $f = 0; [Flags]::GetLayeredWindowAttributes($h, [ref]$k, [ref]$a, [ref]$f) | Out-Null
$o = [Flags]::GetWindow($h, 4); $sb = New-Object Text.StringBuilder 256
if ($o -ne [IntPtr]::Zero) { [Flags]::GetClassName($o, $sb, 256) | Out-Null }
@{ ex = [Flags]::GetWindowLong($h, -20); alpha = [int]$a; owner = $sb.ToString() } | ConvertTo-Json -Compress`,
        ),
      ),
    /** Lăn chuột tại (x, y): `notches` dương là cuộn xuống. */
    wheel: (x, y, notches) =>
      run0(
        pid,
        `${MOUSE} [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point(${x}, ${y}); Start-Sleep -Milliseconds 300; for ($i = 0; $i -lt ${Math.abs(notches)}; $i++) { [Mouse]::mouse_event(0x800,0,0,[uint32]${notches > 0 ? 4294967176 : 120},0); Start-Sleep -Milliseconds 30 }`,
      ),
    /** Kéo chuột trái từ (x, y) một đoạn (dx, dy), như người dùng kéo thanh tiêu đề. */
    drag: (x, y, dx, dy) =>
      run0(
        pid,
        `${MOUSE} [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point(${x}, ${y}); Start-Sleep -Milliseconds 300; [Mouse]::mouse_event(0x2,0,0,0,0); for ($i = 1; $i -le 20; $i++) { [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point((${x} + [int](${dx} * $i / 20)), (${y} + [int](${dy} * $i / 20))); Start-Sleep -Milliseconds 30 }; [Mouse]::mouse_event(0x4,0,0,0,0)`,
      ),
    /** Bấm chuột phải tại (x, y) rồi gõ `keys` vào menu vừa mở (cú pháp SendKeys). */
    menu: (x, y, keys) =>
      run0(
        pid,
        `${MOUSE} [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point(${x}, ${y}); Start-Sleep -Milliseconds 300; [Mouse]::mouse_event(0x8,0,0,0,0); Start-Sleep -Milliseconds 60; [Mouse]::mouse_event(0x10,0,0,0,0); Start-Sleep -Milliseconds 900; [System.Windows.Forms.SendKeys]::SendWait('${keys}')`,
      ),
    /** Tiến trình còn cửa sổ chính không. */
    windowOpen: (title = "Tờ lịch") =>
      run0(
        pid,
        `Add-Type -AssemblyName UIAutomationClient; $n = 0; foreach ($w in [System.Windows.Automation.AutomationElement]::RootElement.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition)) { if ($w.Current.ProcessId -eq [int]$env:UIA_PID -and $w.Current.Name -eq '${title}') { $n++ } }; if ($n -gt 0) { 'yes' } else { 'no' }`,
      ) === "yes",
    /** Có nút của tiến trình này trên thanh tác vụ không (tìm theo tên file chạy). */
    hasInTaskbar: () =>
      run0(
        pid,
        "Add-Type -AssemblyName UIAutomationClient; $a = [System.Windows.Automation.AutomationElement]::RootElement.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition); if (@($a | Where-Object { $_.Current.Name -like '*lunar-native*' -and $_.Current.ControlType.ProgrammaticName -eq 'ControlType.Button' }).Count -gt 0) { 'yes' } else { 'no' }",
      ) === "yes",
    names: () => JSON.parse(run(pid, `@($all | ForEach-Object { $_.Current.Name } | Where-Object { $_ }) | ConvertTo-Json -Compress`, widget) || "[]"),
    has: (name, prefix = false) => run(pid, `if (Find ${quote(name)} $${prefix}) { 'yes' } else { 'no' }`, widget) === "yes",
    /** Hình chữ nhật {x, y, w, h} (điểm ảnh màn hình) của phần tử tìm theo nhãn, hoặc null. */
    bounds: (name, prefix = false) => {
      const text = run(pid, `$e = Find ${quote(name)} ${prefix}; if ($e) { $b = $e.Current.BoundingRectangle; @{ x = [int]$b.X; y = [int]$b.Y; w = [int]$b.Width; h = [int]$b.Height } | ConvertTo-Json -Compress }`, widget);
      return text ? JSON.parse(text) : null;
    },
    /** Nhãn đầy đủ của phần tử tìm theo phần đầu của nhãn, hoặc null. */
    label: (start) => run(pid, `$e = Find ${quote(start)} $true; if ($e) { $e.Current.Name }`, widget) || null,
    /** Đặt chữ cho ô nhập (ValuePattern), như khi người dùng gõ hay dán cả chuỗi. */
    setText: (name, text) =>
      run(pid, `$e = Find ${quote(name)} $false; if (-not $e) { throw 'không thấy ô nhập' }; $e.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).SetValue(${quote(text)}); 'ok'`, widget) === "ok",
    /** Chữ hiện trong ô nhập. */
    textOf: (name) =>
      run(pid, `$e = Find ${quote(name)} $false; if ($e) { $e.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current.Value }`, widget),
    /** Trạng thái chọn của nút chọn được (tab, ô ngày), theo nhãn. */
    checked: (name, prefix = false) =>
      run(pid, `$e = Find ${quote(name)} $${prefix}; if ($e) { $e.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern).Current.ToggleState }`, widget) === "On",
    /** Đưa focus bàn phím vào phần tử `name` rồi gửi phím (cú pháp SendKeys, ví dụ `{ESC}`). */
    press: (name, keys) => run(pid, `$e = Find ${quote(name)} $false; if (-not $e) { throw 'không thấy phần tử' }; $e.SetFocus(); Start-Sleep -Milliseconds 400; Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('${keys}'); 'ok'`, widget) === "ok",
    invoke: (name, prefix = false) =>
      run(
        pid,
        `$e = Find ${quote(name)} $${prefix}; if (-not $e) { throw 'không thấy phần tử' }; try { $e.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke() } catch { $e.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern).Toggle() }; 'ok'`,
        widget,
      ) === "ok",
  };
}
