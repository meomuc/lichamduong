// Dựng bộ cài NSIS cho bản native. Dùng: node scripts/build-installer.mjs [--exe <đường dẫn>] [--out <file>] [--product <tên>] [--exename <tên>]
// Cần makensis (mặc định lấy bản NSIS-3.13 mà Tauri đã tải; đổi bằng biến MAKENSIS).
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, mkdirSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const arg = (name, fallback) => {
  const i = process.argv.indexOf(`--${name}`);
  return i > 0 ? process.argv[i + 1] : fallback;
};
const makensis = process.env.MAKENSIS ?? join(process.env.LOCALAPPDATA ?? join(homedir(), "AppData", "Local"), "tauri", "NSIS-3.13", "makensis.exe");
if (!existsSync(makensis)) throw new Error(`Không thấy makensis: ${makensis} (đặt MAKENSIS)`);
const version = /^version = "(.+)"/m.exec(readFileSync(join(root, "crates/app/Cargo.toml"), "utf8"))[1];
const exe = resolve(arg("exe", join(root, "target/release/lunar-native.exe")));
if (!existsSync(exe)) throw new Error(`Chưa có file chạy: ${exe} (chạy cargo build -p lunar-native --release)`);
const out = resolve(arg("out", join(root, "target/installer", `LichAmDuong_${version}_x64-setup.exe`)));
mkdirSync(dirname(out), { recursive: true });
const defines = [`-DVERSION=${version}`, `-DEXE=${exe}`, `-DROOT=${root}`, `-DOUTFILE=${out}`];
if (arg("product")) defines.push(`-DPRODUCT=${arg("product")}`);
if (arg("exename")) defines.push(`-DEXENAME=${arg("exename")}`);
console.log(execFileSync(makensis, ["-V2", ...defines, join(root, "scripts/installer/installer.nsi")], { encoding: "utf8" }));
console.log(`makensis: ${execFileSync(makensis, ["-VERSION"], { encoding: "utf8" }).trim()}\n${out}`);
