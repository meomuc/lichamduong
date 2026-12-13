// npm run notices: gom thông báo bản quyền của thư viện đóng gói cùng ứng dụng.
// Chạy lại khi đổi thư viện.
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const LICENSE_FILE = /^(licen[sc]e|copying|notice|unlicense)/i;
const BOM = String.fromCharCode(0xfeff);

function crates() {
  const args = ["metadata", "--manifest-path", join(root, "Cargo.toml"), "--format-version", "1", "--filter-platform", "x86_64-pc-windows-msvc"];
  const meta = JSON.parse(execFileSync("cargo", args, { maxBuffer: 1 << 28, encoding: "utf8" }));
  const used = new Set(meta.resolve.nodes.map((node) => node.id));
  return meta.packages
    .filter((p) => used.has(p.id) && !meta.workspace_members.includes(p.id))
    .map((p) => ({ name: p.name, version: p.version, license: p.license, source: p.repository, dir: dirname(p.manifest_path) }));
}

const texts = (dir) =>
  existsSync(dir)
    ? readdirSync(dir, { withFileTypes: true })
        .filter((entry) => entry.isFile() && LICENSE_FILE.test(entry.name))
        .map((entry) => readFileSync(join(dir, entry.name), "utf8").replace(/\r\n/g, "\n").trim())
    : [];

const packages = crates().sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));
// Cùng một văn bản giấy phép chỉ in một lần.
const byText = new Map();
for (const p of packages) {
  for (const text of texts(p.dir)) byText.set(text, [...(byText.get(text) ?? []), `${p.name} ${p.version}`]);
}

const rule = "=".repeat(72);
// Phông khải thư đóng kèm bản native: bản quyền, dòng ghi nguồn và toàn văn OFL nằm trong file riêng cạnh phông.
const FONT_NOTICE = join(root, "crates", "app", "assets", "kai-license.txt");
const readNotice = (file) => (existsSync(file) ? readFileSync(file, "utf8").replace(/\r\n/g, "\n").trim() : "");
const fontNotice = readNotice(FONT_NOTICE);
// Phông chữ Việt của hai theme vẽ từ file, đều theo OFL 1.1.
const themeFonts = ["Splash", "Playball", "Charmonman", "Cormorant Upright"].map((name) => ({
  name,
  text: readNotice(join(root, "crates", "app", "assets", `${name.toLowerCase().replace(" ", "-")}-license.txt`)),
}));
const out = [
  "Lịch Âm Dương: thông báo bản quyền của bên thứ ba",
  "",
  "Âm lịch tính theo thuật toán của Hồ Ngọc Đức.",
  "",
  `Phần mềm dùng ${packages.length} thư viện mã nguồn mở dưới đây. Mã nguồn của từng thư viện,`,
  "kể cả các thư viện theo giấy phép MPL-2.0, lấy được tại địa chỉ ghi kèm.",
  "",
  ...packages.map((p) => `- ${p.name} ${p.version} (${p.license ?? "xem văn bản bên dưới"}) ${p.source ?? ""}`.trim()),
  "",
  ...[...byText].flatMap(([text, names]) => [rule, names.join(", "), rule, "", text, ""]),
  ...(fontNotice ? [rule, "Phông TW-Kai (đóng kèm bản native)", rule, "", fontNotice, ""] : []),
  ...themeFonts.flatMap(({ name, text }) => (text ? [rule, `Phông ${name} (đóng kèm bản native)`, rule, "", text, ""] : [])),
].join("\n");

writeFileSync(join(root, "THIRD-PARTY-NOTICES.txt"), BOM + out);
console.log(`THIRD-PARTY-NOTICES.txt: ${packages.length} thư viện, ${byText.size} văn bản giấy phép`);
