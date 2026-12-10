/** Bảng màu theo theme và màu nhấn, đặt đè lên token trong styles.css. */
export type Theme = "light" | "dark" | "glass";

type Rgba = [number, number, number, number];

const LIGHT = {
  paper: "#fffdf8",
  surface: "#f5f1e8",
  line: "#e5dfd2",
  edge: "#857d6d",
  field: "#ffffff",
  ink: "#0f172a",
  muted: "#475569",
  gold: "#8a5406",
  red: "#b91c1c",
  green: "#166534",
  /** Dải gáy tờ lịch (chỉ trang trí). */
  band: "#b91c1c",
};

const PALETTES: Record<Theme, typeof LIGHT> = {
  light: LIGHT,
  dark: {
    paper: "#16181d",
    surface: "#1f232b",
    line: "#333945",
    edge: "#8b93a3",
    field: "#101216",
    ink: "#eef1f6",
    muted: "#b4bccb",
    gold: "#e0a94a",
    red: "#ff8a80",
    green: "#6fd08c",
    band: "#8f2d2d",
  },
  // Trong mờ nhưng đủ đục để chữ vẫn đạt 4.5:1 trên mọi hình nền.
  glass: {
    ...LIGHT,
    paper: "rgb(255 253 248 / 0.9)",
    surface: "rgb(245 241 232 / 0.94)",
    field: "rgb(255 255 255 / 0.94)",
  },
};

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

/** Nền tối khi chữ trắng nổi hơn chữ đen trên màu đó. */
export function isDark(theme: Theme, background: string | null = null): boolean {
  return background ? contrast(WHITE, background) > contrast(BLACK, background) : theme === "dark";
}

const translucent = (color: string, alpha: number): string => {
  const [r, g, b] = parse(color);
  return `rgb(${r} ${g} ${b} / ${alpha})`;
};

/** Suy cả bảng màu từ màu nền người dùng chọn. */
function fromBackground(theme: Theme, background: string) {
  const dark = isDark(theme, background);
  const base = dark ? PALETTES.dark : LIGHT;
  const pole = dark ? WHITE : BLACK;
  const away = dark ? BLACK : WHITE;
  // Vùng phụ ngả về phía chữ; nếu thế làm chữ khó đọc thì ngả ngược lại.
  const toward = mix(background, pole, 0.05);
  const surface = contrast(pole, toward) >= 4.5 ? toward : mix(background, away, 0.05);
  const solid = { paper: background, surface, field: mix(background, away, 0.5) };
  const glass = { paper: translucent(solid.paper, 0.9), surface: translucent(solid.surface, 0.94), field: translucent(solid.field, 0.94) };
  // Nền lưng chừng không chịu được độ trong mờ thì để đục.
  const panels = theme === "glass" && passes(pole, [glass.paper, glass.surface], 4.5) ? glass : solid;
  return { ...base, ...panels, line: mix(background, pole, 0.14), edge: readable(mix(background, pole, 0.5), [panels.paper, panels.surface], pole, 3) };
}

export function tokens(theme: Theme, accent: string, custom: Custom = NO_CUSTOM): Record<string, string> {
  const { background, textColor } = custom;
  const dark = isDark(theme, background);
  const pole = dark ? WHITE : BLACK;
  const base = background ? fromBackground(theme, background) : PALETTES[theme];
  const panels = [base.paper, base.surface];
  const fit = (color: string) => readable(color, panels, pole);
  const ink = textColor ? fit(textColor) : background ? fit(base.ink) : base.ink;
  const adjusted = background
    ? { gold: fit(base.gold), red: fit(base.red), green: fit(base.green), muted: fit(base.muted) }
    : {};
  // Chữ phụ đi theo màu chữ đã chọn, nhạt hơn một bậc.
  const muted = textColor ? { muted: fit(mix(ink, base.paper, 0.25)) } : {};
  const fitted = fit(accent);
  const onAccent = background
    ? contrast(WHITE, fitted) >= contrast(BLACK, fitted) ? WHITE : BLACK
    : dark ? PALETTES.dark.paper : WHITE;
  const colors = { ...base, ...adjusted, ...muted, ink, accent: fitted, "on-accent": onAccent };
  return {
    ...Object.fromEntries(Object.entries(colors).map(([name, value]) => [`--color-${name}`, value])),
    // Viền widget phải tách được khỏi hình nền cùng tông.
    "--widget-ring": dark ? "rgb(255 255 255 / 0.28)" : "rgb(15 23 42 / 0.32)",
  };
}

export function applyTheme(theme: Theme, accent: string, custom: Custom = NO_CUSTOM): void {
  const root = document.documentElement;
  for (const [name, value] of Object.entries(tokens(theme, accent, custom))) {
    root.style.setProperty(name, value);
  }
  root.style.colorScheme = isDark(theme, custom.background) ? "dark" : "light";
}
