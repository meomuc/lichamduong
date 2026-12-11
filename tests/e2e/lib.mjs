// Điều khiển cửa sổ của bản preview qua DevTools Protocol.
import { execSync, spawn } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

export const PORT = 9333;
export const OUT = fileURLToPath(new URL("./.out/", import.meta.url));
export const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

let failed = 0;
export const failures = () => failed;
export function check(name, ok, extra = "") {
  if (!ok) failed += 1;
  console.log(`${ok ? "PASS" : "FAIL"} ${name} ${extra}`);
}

export async function targets() {
  return (await fetch(`http://127.0.0.1:${PORT}/json`)).json();
}

/** Nối tới cửa sổ đang mở trang `<name>.html`. */
export async function connect(name) {
  const target = (await targets()).find((t) => t.type === "page" && t.url.includes(`/${name}.html`));
  if (!target) throw new Error(`không thấy cửa sổ ${name}`);
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((ok, fail) => {
    socket.onopen = ok;
    socket.onerror = fail;
  });
  let id = 0;
  const pending = new Map();
  const errors = [];
  socket.onmessage = (message) => {
    const data = JSON.parse(message.data);
    if (data.id) pending.get(data.id)?.(data);
    else if (data.method === "Runtime.exceptionThrown") errors.push(data.params.exceptionDetails.exception?.description);
    else if (data.method === "Runtime.consoleAPICalled" && data.params.type === "error") errors.push(data.params.args.map((a) => a.value ?? a.description).join(" "));
  };
  const send = (method, params = {}) =>
    new Promise((ok) => {
      pending.set(++id, ok);
      socket.send(JSON.stringify({ id, method, params }));
    });
  await send("Runtime.enable");

  const evaluate = async (expression) => {
    const reply = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (reply.result.exceptionDetails) throw new Error(reply.result.exceptionDetails.exception?.description);
    return reply.result.result.value;
  };
  const shot = async (file) => {
    const reply = await send("Page.captureScreenshot", { format: "png" });
    mkdirSync(OUT, { recursive: true });
    writeFileSync(`${OUT}${file}`, Buffer.from(reply.result.data, "base64"));
  };
  const invoke = (command, args = {}) => evaluate(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  return { evaluate, invoke, shot, send, errors, close: () => socket.close() };
}

/** Ngày hôm nay và tiện ích ngày: kịch bản không gắn cứng tháng nào. */
export function calendarNow() {
  const now = new Date();
  const two = (n) => String(n).padStart(2, "0");
  const year = now.getFullYear();
  const month = two(now.getMonth() + 1);
  return {
    year,
    month,
    today: `${year}-${month}-${two(now.getDate())}`,
    iso: (day) => `${year}-${month}-${two(day)}`,
    vi: (day) => `${two(day)}/${month}/${year}`,
  };
}

const ROOT = fileURLToPath(new URL("../../", import.meta.url));
export const WIDGETS = ["calendar", "tearoff", "reminder", "clock"];

/** Dựng (trừ khi `--no-build`) và mở bản preview, chờ đủ bốn widget. Người gọi tự `kill()`. */
export async function launch() {
  const busy = await targets().then(() => true, () => false);
  if (busy) throw new Error(`Cổng ${PORT} đang có người dùng: tắt bản preview cũ trước.`);
  if (!process.argv.includes("--no-build")) {
    execSync("npm run tauri build -- --debug --no-bundle --config tests/e2e/preview.conf.json", { cwd: ROOT, stdio: "inherit" });
  }
  const app = spawn(`${ROOT}src-tauri/target/debug/lunar-widget.exe`, [], {
    env: { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}` },
    stdio: "ignore",
  });
  for (let i = 0; i < 60; i += 1) {
    const list = await targets().catch(() => []);
    if (WIDGETS.every((name) => list.some((t) => t.url.includes(`/${name}.html`)))) {
      await sleep(3000);
      return app;
    }
    await sleep(500);
  }
  app.kill();
  throw new Error("App không mở đủ 4 widget sau 30 giây.");
}
