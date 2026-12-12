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

function npmPackages() {
  const seen = new Map();
  const visit = (name) => {
    if (seen.has(name)) return;
    const dir = join(root, "node_modules", name);
    const pkg = JSON.parse(readFileSync(join(dir, "package.json"), "utf8"));
    seen.set(name, { name, version: pkg.version, license: pkg.license, source: pkg.repository?.url ?? pkg.repository, dir });
    Object.keys(pkg.dependencies ?? {}).forEach(visit);
  };
  Object.keys(JSON.parse(readFileSync(join(root, "package.json"), "utf8")).dependencies).forEach(visit);
  return [...seen.values()];
}

const texts = (dir) =>
  existsSync(dir)
    ? readdirSync(dir, { withFileTypes: true })
        .filter((entry) => entry.isFile() && LICENSE_FILE.test(entry.name))
        .map((entry) => readFileSync(join(dir, entry.name), "utf8").replace(/\r\n/g, "\n").trim())
    : [];

const packages = [...crates(), ...npmPackages()].sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));
// Cùng một văn bản giấy phép chỉ in một lần.
const byText = new Map();
for (const p of packages) {
  for (const text of texts(p.dir)) byText.set(text, [...(byText.get(text) ?? []), `${p.name} ${p.version}`]);
}

const rule = "=".repeat(72);
// Phông khải thư đóng kèm bản native: bản quyền, dòng ghi nguồn và toàn văn OFL nằm trong file riêng cạnh phông.
const FONT_NOTICE = join(root, "crates", "app", "assets", "kai-license.txt");
const fontNotice = existsSync(FONT_NOTICE) ? readFileSync(FONT_NOTICE, "utf8").replace(/\r\n/g, "\n").trim() : "";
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
].join("\n");

writeFileSync(join(root, "THIRD-PARTY-NOTICES.txt"), BOM + out);
console.log(`THIRD-PARTY-NOTICES.txt: ${packages.length} thư viện, ${byText.size} văn bản giấy phép`);
