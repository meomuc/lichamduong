// Điều khiển file chạy native qua Windows UI Automation (PowerShell, không cần thư viện).
import { execFileSync } from "node:child_process";

const HEAD = `
Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
$ErrorActionPreference = 'Stop'
$handle = (Get-Process -Id $env:UIA_PID).MainWindowHandle
if ($handle -eq 0) { throw 'chưa có cửa sổ' }
$root = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
$all = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
function Find($name, $prefix) {
  foreach ($e in $all) { $n = $e.Current.Name; if ($n -ceq $name -or ($prefix -and $n.StartsWith($name))) { return $e } }
  return $null
}
`;

function run(pid, body) {
  const script = `[Console]::OutputEncoding=[Text.Encoding]::UTF8; ${HEAD}\n${body}`;
  const out = execFileSync("powershell", ["-NoProfile", "-Command", script], {
    encoding: "utf8",
    env: { ...process.env, UIA_PID: String(pid) },
  });
  return out.trim();
}

const quote = (text) => `'${String(text).replace(/'/g, "''")}'`;

/** Cửa sổ của tiến trình `pid`. `prefix` cho phép tìm theo phần đầu của nhãn. */
export function attach(pid) {
  return {
    names: () => JSON.parse(run(pid, `@($all | ForEach-Object { $_.Current.Name } | Where-Object { $_ }) | ConvertTo-Json -Compress`) || "[]"),
    has: (name, prefix = false) => run(pid, `if (Find ${quote(name)} $${prefix}) { 'yes' } else { 'no' }`) === "yes",
    /** Nhãn đầy đủ của phần tử tìm theo phần đầu của nhãn, hoặc null. */
    label: (start) => run(pid, `$e = Find ${quote(start)} $true; if ($e) { $e.Current.Name }`) || null,
    invoke: (name) =>
      run(
        pid,
        `$e = Find ${quote(name)} $false; if (-not $e) { throw 'không thấy phần tử' }; $e.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke(); 'ok'`,
      ) === "ok",
  };
}
