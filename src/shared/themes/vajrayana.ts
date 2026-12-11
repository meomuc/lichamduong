import brocade from "./art/brocade-frame.svg";
import brocadeSource from "./art/brocade-frame.svg?raw";
import mandala from "./art/mandala.svg";
import mandalaSource from "./art/mandala.svg?raw";
import grain from "./art/paper-grain.svg";
import { recolor } from "./recolor";
import type { Palette, ThemeDefinition } from "./types";

/** Vải thangka: nền toan ngà, nâu son, đỏ boóc đô và vàng. */
const light: Palette = {
  paper: "#f4ead0",
  surface: "#ebdcb4",
  line: "#c9a86a",
  edge: "#8a5c12",
  field: "#fbf4e0",
  ink: "#2c1210",
  muted: "#553429",
  gold: "#6d4b06",
  red: "#9a1b14",
  green: "#14573f",
  band: "#7a1620",
  "on-band": "#fbe9bd",
  header: "#7a1620",
  "on-header": "#fbe9bd",
  solar: "#7a1620",
  jade: "#14573f",
};

/** Lưu ly: xanh khoáng đậm, nét vàng kim. */
const dark: Palette = {
  paper: "#101a3d",
  surface: "#19254f",
  line: "#35427a",
  edge: "#b58f3a",
  field: "#0b1230",
  ink: "#f7ecd0",
  muted: "#c3c7e0",
  gold: "#f0b93a",
  red: "#ff8f7c",
  green: "#67d1a6",
  band: "#7a1620",
  "on-band": "#fbe9bd",
  header: "#7a1620",
  "on-header": "#fbe9bd",
  solar: "#f0b93a",
  jade: "#14573f",
};

const serif = 'Cambria, Constantia, "Times New Roman", serif';
const sans = '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif';

const watermark = (image: string, ink: string) => ({ image, ink, opacity: 0.07, position: "center", size: "92% auto" });

export const vajrayana: ThemeDefinition = {
  id: "vajrayana",
  name: "Mật Tông",
  description: "Thangka, mandala, màu khoáng.",
  modes: ["light", "dark"],
  palettes: { light, dark },
  variants: {
    dark: {
      overlay: { frame: recolor(brocadeSource, "#8a5c12", "#f0b93a"), watermark: watermark(recolor(mandalaSource, "#8a5c12", "#f0b93a"), "#f0b93a") },
      rule: { color: "#b58f3a" },
    },
  },
  accents: [
    { name: "Hoàng kim", light: "#6d4b06", dark: "#f0b93a" },
    { name: "Chu sa", light: "#9a1b14", dark: "#ff8f7c" },
    { name: "Lưu ly", light: "#1d358a", dark: "#98b4ff" },
    { name: "Lục tùng", light: "#14573f", dark: "#67d1a6" },
  ],
  modeNames: { light: "Vải Thangka", dark: "Lưu ly" },
  fonts: { sans, serif, display: serif, condensed: sans },
  radius: { sm: "2px", md: "4px", lg: "6px" },
  shadow: "0 0 0 1px var(--widget-ring), 0 2px 8px rgb(30 8 12 / 0.35)",
  header: "band",
  strip: ["#1f4fbf", "#f5f5f0", "#c8281e", "#1e8a5a", "#e8b31c"],
  marks: { selected: "lotus", today: "beads", good: "norbu", bad: "dagger", reminder: "triad", check: "lotus", add: "jewel", section: "vajra" },
  overlay: { texture: grain, frame: brocade, watermark: watermark(mandala, "#8a5c12") },
  rule: { color: "#a8863e" },
  sheet: "vajrayana",
};
