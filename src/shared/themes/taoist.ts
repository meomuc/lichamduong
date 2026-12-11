import ebony from "./art/ebony.svg";
import frame from "./art/fret-frame.svg";
import frameSource from "./art/fret-frame.svg?raw";
import grain from "./art/paper-grain.svg";
import taiji from "./art/taiji.svg";
import taijiSource from "./art/taiji.svg?raw";
import { recolor } from "./recolor";
import type { Palette, ThemeDefinition } from "./types";

/**
 * Gỗ mun, chàm đêm và vàng kim cổ. Đỏ son `#c0392b` và ngọc bích `#2e6f65` chỉ
 * làm nền ấn và ô; chữ đỏ, chữ xanh dùng sắc sáng hơn cho đủ tương phản.
 */
const dark: Palette = {
  paper: "#161b22",
  surface: "#1d232c",
  line: "#343b46",
  edge: "#8a7a45",
  field: "#11161d",
  ink: "#f0e6d2",
  muted: "#9ba3af",
  gold: "#d4af37",
  red: "#e8786a",
  green: "#74c2b0",
  band: "#c0392b",
  "on-band": "#fbf3e2",
  header: "#1d232c",
  "on-header": "#f0e6d2",
  solar: "#d4af37",
  jade: "#2e6f65",
};

/** Giấy hoàng chỉ viết phù: nền vàng nhạt, mực đen, chu sa. */
const light: Palette = {
  paper: "#f3e7c4",
  surface: "#e9d9ab",
  line: "#c9b57c",
  edge: "#7a6428",
  field: "#faf2da",
  ink: "#1c1a14",
  muted: "#4a4534",
  gold: "#644806",
  red: "#9c2416",
  green: "#1b5347",
  band: "#9c2416",
  "on-band": "#fbf0d4",
  header: "#e9d9ab",
  "on-header": "#1c1a14",
  solar: "#644806",
  jade: "#2e6f65",
};

const serif = 'Constantia, Cambria, "Times New Roman", serif';
const sans = '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif';

export const taoist: ThemeDefinition = {
  id: "taoist",
  name: "Đạo Giáo",
  description: "Gỗ mun, vàng kim, bát quái.",
  modes: ["dark", "light"],
  palettes: { dark, light },
  variants: {
    light: {
      overlay: {
        texture: grain,
        frame: recolor(frameSource, "#d4af37", "#7a6428"),
        watermark: { image: recolor(taijiSource, "#d4af37", "#7a5a12"), ink: "#7a5a12", opacity: 0.07, position: "center", size: "92% auto" },
      },
      rule: { color: "#a89150" },
    },
  },
  accents: [
    { name: "Vàng kim", light: "#644806", dark: "#d4af37" },
    { name: "Chu sa", light: "#9c2416", dark: "#e8786a" },
    { name: "Ngọc bích", light: "#1b5347", dark: "#74c2b0" },
    { name: "Chàm", light: "#27406b", dark: "#93b4e8" },
  ],
  modeNames: { light: "Hoàng chỉ", dark: "Gỗ mun" },
  fonts: { sans, serif, display: serif, condensed: sans },
  radius: { sm: "2px", md: "3px", lg: "4px" },
  shadow: "0 0 0 1px var(--widget-ring), 0 3px 8px rgb(0 0 0 / 0.5)",
  header: "plain",
  marks: { selected: "octagon", today: "dashed-octagon", good: "diamond", bad: "yao", reminder: "bead", check: "diamond", add: "double", section: "trigram" },
  overlay: { texture: ebony, frame, watermark: { image: taiji, ink: "#d4af37", opacity: 0.08, position: "center", size: "92% auto" } },
  rule: { color: "#6f6338" },
  sheet: "taoist",
};
