import lotusSource from "./art/lotus.svg?raw";
import grain from "./art/paper-grain.svg";
import { recolor } from "./recolor";
import type { Overlay, Palette, ThemeDefinition } from "./types";

/** Giấy dó: nền ngà, mực than, rêu và đồng. */
const light: Palette = {
  paper: "#f8f6f0",
  surface: "#f2efe7",
  line: "#ded8c9",
  edge: "#7d786b",
  field: "#fdfcf8",
  ink: "#2c2c2a",
  muted: "#6e6d68",
  gold: "#7a5c1f",
  red: "#9d3324",
  green: "#4a5d4e",
  band: "#4a5d4e",
  "on-band": "#f8f6f0",
  trim: "#c5a059",
  header: "#f8f6f0",
  "on-header": "#2c2c2a",
  solar: "#2c2c2a",
};

/** Gỗ mun: nâu trầm, chữ ngà, vàng kim; chu sa chỉ làm mảng nhấn. */
const dark: Palette = {
  paper: "#1c1917",
  surface: "#25211e",
  line: "#3b352f",
  edge: "#8d857a",
  field: "#141210",
  ink: "#efece6",
  muted: "#9c958b",
  gold: "#d4af37",
  red: "#e2705f",
  green: "#93ad98",
  band: "#b83b2a",
  "on-band": "#ffffff",
  trim: "#d4af37",
  header: "#1c1917",
  "on-header": "#efece6",
  solar: "#efece6",
};

// Trong mờ nhưng đủ đục để chữ vẫn đạt 4.5:1 trên mọi hình nền.
const glass: Palette = {
  ...light,
  paper: "rgb(248 246 240 / 0.9)",
  surface: "rgb(242 239 231 / 0.94)",
  field: "rgb(253 252 248 / 0.94)",
  header: "rgb(248 246 240 / 0.94)",
  // Qua nền mờ trên hình nền tối, chữ phụ và chữ vàng cần đậm hơn.
  muted: "#55544f",
  gold: "#65490f",
  red: "#8c2c1f",
  green: "#3f5043",
};

/** Hoa sen chìm ở góc dưới phải. */
const art = (ink: string, opacity: number): Overlay => ({
  texture: grain,
  watermark: { image: recolor(lotusSource, "#8f7a45", ink), ink, opacity, position: "right -18px bottom -8px", size: "62% auto" },
});

const serif = 'Cambria, Constantia, "Times New Roman", serif';
const sans = '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif';

export const zen: ThemeDefinition = {
  id: "zen",
  name: "Thiền",
  description: "Giấy dó, gỗ mun, sen và pháp luân.",
  modes: ["light", "dark", "glass"],
  palettes: { light, dark, glass },
  variants: { dark: { overlay: art("#d4af37", 0.08), rule: { color: "#3b352f" } } },
  accents: [
    { name: "Rêu · Vàng", light: "#4a5d4e", dark: "#d4af37" },
    { name: "Đồng", light: "#7a5c1f", dark: "#dcc07a" },
    { name: "Chu sa", light: "#9d3324", dark: "#f08a78" },
    { name: "Mực", light: "#2c2c2a", dark: "#d8d4cb" },
  ],
  modeNames: { light: "Giấy dó", dark: "Gỗ mun" },
  fonts: { sans, serif, display: serif, condensed: sans },
  radius: { sm: "6px", md: "10px", lg: "16px" },
  shadow: "0 0 0 1px var(--widget-ring), 0 2px 8px rgb(28 25 23 / 0.18)",
  header: "plain",
  marks: { selected: "enso", today: "bud", good: "lotus", bad: "ripple", reminder: "bell", check: "enso", add: "ring", section: "wheel" },
  overlay: art("#c5a059", 0.06),
  rule: { color: "#ded8c9" },
  sheet: "zen",
  glyphs: "zen",
};
