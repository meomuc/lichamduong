/** Theme Engine: biến định nghĩa theme và màu riêng của widget thành biến CSS. */
import { THEMES, getTheme, overlayOf, ruleOf, type Mode, type Palette, type SkinId, type ThemeDefinition } from "./themes";

export type Theme = Mode;

type Rgba = [number, number, number, number];

function parse(color: string): Rgba {
  if (color.startsWith("#")) {
    const n = parseInt(color.slice(1), 16);
    return [n >> 16, (n >> 8) & 255, n & 255, 1];
  }
  const [r, g, b, a = 1] = color.match(/[\d.]+/g)!.map(Number);
  return [r, g, b, a];
}

const hex = ([r, g, b]: Rgba): string => `#${[r, g, b].map((v) => Math.round(v).toString(16).padStart(2, "0")).join("")}`;

const over = ([r, g, b, a]: Rgba, under: Rgba): Rgba => [r * a + under[0] * (1 - a), g * a + under[1] * (1 - a), b * a + under[2] * (1 - a), 1];

function luminance([r, g, b]: Rgba): number {
  const [lr, lg, lb] = [r, g, b].map((v) => {
    const s = v / 255;
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * lr + 0.7152 * lg + 0.0722 * lb;
}

export function contrast(foreground: string, background: string, wallpaper = "#ffffff"): number {
  const bg = over(parse(background), parse(wallpaper));
  const [high, low] = [luminance(over(parse(foreground), bg)), luminance(bg)].sort((a, b) => b - a);
  return (high + 0.05) / (low + 0.05);
}

/** Màu riêng của một widget; `null` là theo theme. */
export type Custom = { background: string | null; textColor: string | null };

const NO_CUSTOM: Custom = { background: null, textColor: null };

const BLACK = "#000000";
const WHITE = "#ffffff";
const WALLPAPERS = [BLACK, WHITE];

function mix(from: string, to: string, amount: number): string {
  const a = parse(from);
  const b = parse(to);
  return hex([0, 1, 2, 3].map((i) => a[i] + (b[i] - a[i]) * amount) as Rgba);
}

const passes = (color: string, backgrounds: string[], min: number): boolean =>
  backgrounds.every((bg) => WALLPAPERS.every((wall) => contrast(color, bg, wall) >= min));

/** Kéo màu về `pole` (đen trên nền sáng, trắng trên nền tối) cho tới khi đọc được. */
function readable(color: string, backgrounds: string[], pole: string, min = 4.5): string {
  for (let step = 0; step <= 20; step++) {
    const candidate = mix(color, pole, step / 20);
    if (passes(candidate, backgrounds, min)) return candidate;
  }
  return pole;
}

/** Màu giấy tại chỗ có hình chìm đè lên. */
export const tint = (color: string, ink: string, amount: number): string => mix(color, ink, amount);

function resolve(mode: Mode, skinId: string): { skin: ThemeDefinition; mode: Mode; palette: Palette } {
  const skin = getTheme(skinId);
  const active = skin.modes.includes(mode) ? mode : skin.modes[0];
  return { skin, mode: active, palette: skin.palettes[active]! };
}

/** Nền tối khi chữ trắng nổi hơn chữ đen trên màu đó. */
export function isDark(theme: Theme, background: string | null = null, skin: string = "modern"): boolean {
  return background ? contrast(WHITE, background) > contrast(BLACK, background) : resolve(theme, skin).mode === "dark";
}

/** Màu gợi ý của theme thì lấy sắc hợp nền; màu người dùng tự nhập giữ nguyên. */
export function accentShade(skin: string, mode: Mode, accent: string): string {
  const preset = getTheme(skin).accents.find((a) => a.light === accent || a.dark === accent);
  return preset ? preset[mode === "dark" ? "dark" : "light"] : accent;
}

const translucent = (color: string, alpha: number): string => {
  const [r, g, b] = parse(color);
  return `rgb(${r} ${g} ${b} / ${alpha})`;
};

/** Những nền mà chữ có thể nằm lên, kể cả phần giấy có hình chìm. */
function panelsOf(skin: ThemeDefinition, mode: Mode, paper: string, surface: string): string[] {
  const mark = overlayOf(skin, mode).watermark;
  return mark ? [paper, surface, tint(paper, mark.ink, mark.opacity)] : [paper, surface];
}

/** Suy cả bảng màu từ màu nền người dùng chọn. */
function fromBackground(skin: ThemeDefinition, mode: Mode, background: string): Palette {
  const dark = isDark(mode, background);
  // Theme chỉ có chế độ tối (hoặc sáng) mượn bảng màu Mặc định cho phía còn lại.
  const own = skin.palettes[mode] ?? skin.palettes[skin.modes[0]]!;
  const tone = dark ? "dark" : "light";
  const base = skin.palettes[tone] ?? THEMES.modern.palettes[tone]!;
  const pole = dark ? WHITE : BLACK;
  const away = dark ? BLACK : WHITE;
  // Vùng phụ ngả về phía chữ; nếu thế làm chữ khó đọc thì ngả ngược lại.
  const toward = mix(background, pole, 0.05);
  const surface = contrast(pole, toward) >= 4.5 ? toward : mix(background, away, 0.05);
  const solid = { paper: background, surface, field: mix(background, away, 0.5) };
  const glass = { paper: translucent(solid.paper, 0.9), surface: translucent(solid.surface, 0.94), field: translucent(solid.field, 0.94) };
  // Nền lưng chừng không chịu được độ trong mờ thì để đục.
  const panels = mode === "glass" && passes(pole, [glass.paper, glass.surface], 4.5) ? glass : solid;
  // Dải màu là nét riêng của theme nên giữ nguyên trên mọi nền.
  const identity = skin.header === "band" ? { header: own.header, "on-header": own["on-header"], band: own.band, "on-band": own["on-band"] } : {};
  const edge = readable(mix(background, pole, 0.5), [panels.paper, panels.surface], pole, 3);
  return { ...base, ...panels, ...identity, line: mix(background, pole, 0.14), edge };
}

export function tokens(theme: Theme, accent: string, custom: Custom = NO_CUSTOM, skinId: string = "modern"): Record<string, string> {
  const { background, textColor } = custom;
  const { skin, mode, palette } = resolve(theme, skinId);
  const dark = isDark(mode, background, skin.id);
  const pole = dark ? WHITE : BLACK;
  const base = background ? fromBackground(skin, mode, background) : palette;
  const panels = panelsOf(skin, mode, base.paper, base.surface);
  const fit = (color: string) => readable(color, panels, pole);
  const ink = textColor ? fit(textColor) : background ? fit(base.ink) : base.ink;
  const adjusted = background
    ? { gold: fit(base.gold), red: fit(base.red), green: fit(base.green), muted: fit(base.muted) }
    : {};
  // Chữ phụ đi theo màu chữ đã chọn, nhạt hơn một bậc.
  const muted = textColor ? { muted: fit(mix(ink, base.paper, 0.25)) } : {};
  const wanted = accentShade(skin.id, dark ? "dark" : "light", accent);
  const fitted = fit(wanted);
  const onAccent = background
    ? contrast(WHITE, fitted) >= contrast(BLACK, fitted) ? WHITE : BLACK
    : dark ? base.paper : WHITE;
  const header = skin.header === "band" ? {} : { header: base.surface, "on-header": ink };
  const colors = { ...base, ...adjusted, ...muted, ...header, ink, accent: fitted, "on-accent": onAccent, solar: fit(base.solar ?? wanted) };
  return {
    ...Object.fromEntries(Object.entries(colors).map(([name, value]) => [`--color-${name}`, value])),
    // Viền widget phải tách được khỏi hình nền cùng tông.
    "--widget-ring": dark ? "rgb(255 255 255 / 0.28)" : "rgb(15 23 42 / 0.32)",
    // Nét kẻ vẽ bằng mực sẽ chìm trên nền riêng tối: dùng màu đường kẻ suy từ nền.
    ...(background && dark ? { "--rule-image": "none", "--rule-color": "initial" } : {}),
  };
}

const loadedFaces = new Set<string>();

function loadFaces(skin: ThemeDefinition): void {
  for (const face of skin.fonts.faces ?? []) {
    if (loadedFaces.has(face.url)) continue;
    loadedFaces.add(face.url);
    new FontFace(face.family, `url("${face.url}")`, { weight: face.weight ?? "normal" }).load().then(
      (loaded) => document.fonts.add(loaded),
      () => loadedFaces.delete(face.url),
    );
  }
}

/** Các sọc bằng nhau theo thứ tự màu. */
function stripes(colors?: string[]): string {
  if (!colors) return "none";
  const width = 100 / colors.length;
  return `linear-gradient(90deg, ${colors.map((color, i) => `${color} ${i * width}% ${(i + 1) * width}%`).join(", ")})`;
}

/** Mọi thứ không phải màu: phông, bo góc, bóng, lớp nền. */
function shape(skin: ThemeDefinition, mode: Mode): Record<string, string> {
  const { fonts, radius } = skin;
  const overlay = overlayOf(skin, mode);
  const rule = ruleOf(skin, mode);
  const image = (url?: string) => (url ? `url("${url}")` : "none");
  return {
    "--font-sans": fonts.sans,
    "--font-serif": fonts.serif,
    "--font-display": fonts.display,
    "--font-condensed": fonts.condensed,
    "--radius-sm": radius.sm,
    "--radius-md": radius.md,
    "--radius-lg": radius.lg,
    "--widget-shadow": skin.shadow,
    "--paper-texture": image(overlay.texture),
    "--watermark": image(overlay.watermark?.image),
    "--watermark-opacity": String(overlay.watermark?.opacity ?? 0),
    "--watermark-position": overlay.watermark?.position ?? "center",
    "--watermark-size": overlay.watermark?.size ?? "cover",
    "--frame-image": image(overlay.frame),
    // `initial` để CSS dùng giá trị dự phòng khi theme không có đường chia riêng.
    "--rule-color": rule?.color ?? "initial",
    "--rule-image": image(rule?.image),
    "--header-strip": stripes(skin.strip),
  };
}

export function applyTheme(theme: Theme, accent: string, custom: Custom = NO_CUSTOM, skinId: SkinId | string = "modern"): void {
  const root = document.documentElement;
  const skin = getTheme(skinId);
  for (const [name, value] of Object.entries({ ...shape(skin, resolve(theme, skin.id).mode), ...tokens(theme, accent, custom, skin.id) })) {
    root.style.setProperty(name, value);
  }
  root.dataset.skin = skin.id;
  root.dataset.header = skin.header;
  root.toggleAttribute("data-seal", skin.seal ?? false);
  root.style.colorScheme = isDark(theme, custom.background, skin.id) ? "dark" : "light";
  loadFaces(skin);
}
