import baguaSource from "./art/bagua.svg?raw";
import frameSource from "./art/fret-frame.svg?raw";
import { recolor } from "./recolor";
import type { Overlay, Palette, ThemeDefinition } from "./types";

/** Dương: giấy trắng ngà, mực đen. */
const light: Palette = {
  paper: "#f7f4ec",
  surface: "#ebe7dc",
  line: "#c9c4b6",
  edge: "#625e52",
  field: "#fdfbf6",
  ink: "#111214",
  muted: "#44464c",
  gold: "#6b4e06",
  red: "#a82119",
  green: "#19543e",
  band: "#111214",
  "on-band": "#f7f4ec",
  header: "#111214",
  "on-header": "#f7f4ec",
  solar: "#111214",
  jade: "#19543e",
};

/** Âm: đảo ngược của Dương. */
const dark: Palette = {
  paper: "#111214",
  surface: "#1b1d21",
  line: "#373a41",
  edge: "#8e919a",
  field: "#08090a",
  ink: "#f4f1e8",
  muted: "#b9bcc4",
  gold: "#e3b64f",
  red: "#ff8474",
  green: "#6fd0a4",
  band: "#f4f1e8",
  "on-band": "#111214",
  header: "#f4f1e8",
  "on-header": "#111214",
  solar: "#f4f1e8",
  jade: "#19543e",
};

const art = (ink: string): Overlay => ({
  frame: recolor(frameSource, "#d4af37", ink),
  watermark: { image: recolor(baguaSource, "#111214", ink), ink, opacity: 0.05, position: "center", size: "92% auto" },
});

const serif = 'Constantia, Cambria, "Times New Roman", serif';
const sans = '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif';

export const yinyang: ThemeDefinition = {
  id: "yinyang",
  name: "Âm Dương",
  description: "Thái Cực, Bát Quái, 12 con giáp.",
  modes: ["light", "dark"],
  palettes: { light, dark },
  variants: { dark: { overlay: art("#f4f1e8"), rule: { color: "#8e919a" } } },
  accents: [
    { name: "Hỏa", light: "#a82119", dark: "#ff8474" },
    { name: "Mộc", light: "#19543e", dark: "#6fd0a4" },
    { name: "Thủy", light: "#173f7d", dark: "#8db4ff" },
    { name: "Thổ", light: "#6b4e06", dark: "#e3b64f" },
  ],
  modeNames: { light: "Dương", dark: "Âm" },
  fonts: { sans, serif, display: serif, condensed: sans },
  radius: { sm: "2px", md: "4px", lg: "8px" },
  shadow: "0 0 0 1px var(--widget-ring), 0 2px 8px rgb(17 18 20 / 0.3)",
  header: "band",
  marks: { selected: "halves", today: "corners", good: "yang", bad: "opposed", reminder: "taiji", check: "halves", add: "disc", section: "taiji" },
  overlay: art("#111214"),
  rule: { color: "#625e52" },
  sheet: "yinyang",
};
