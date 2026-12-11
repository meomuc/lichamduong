import folk from "./art/folk.svg";
import grain from "./art/paper-grain.svg";
import type { Palette, ThemeDefinition } from "./types";

/** Giấy lịch ngà, mực đỏ gạch và xanh mực cổ (theo ảnh tờ lịch mẫu). */
const light: Palette = {
  paper: "#eae0c8",
  surface: "#dfd3b6",
  line: "#cfa695",
  edge: "#8a5a45",
  field: "#f4eedd",
  ink: "#4a3525",
  muted: "#58412e",
  gold: "#6f4305",
  red: "#a62c21",
  green: "#1f4f2f",
  band: "#b54434",
  "on-band": "#f7f0df",
  header: "#b54434",
  "on-header": "#f7f0df",
  solar: "#2a4b6c",
};

export const bloc: ThemeDefinition = {
  id: "bloc",
  name: "Lịch Bloc",
  description: "Tờ lịch giấy xưa, dải đỏ gạch.",
  modes: ["light"],
  palettes: { light },
  accents: [
    { name: "Đỏ gạch", light: "#a62c21", dark: "#ff9580" },
    { name: "Xanh mực", light: "#2a4b6c", dark: "#9cc3ea" },
    { name: "Lục cổ", light: "#1f5c3a", dark: "#8fcf9c" },
    { name: "Nâu đồng", light: "#6f4305", dark: "#e6b35a" },
  ],
  modeNames: { light: "Giấy ngà", dark: "Giấy đêm" },
  fonts: {
    sans: '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif',
    serif: '"Times New Roman", Cambria, serif',
    display: '"Times New Roman", Cambria, serif',
    condensed: '"Arial Narrow", "Segoe UI", Arial, sans-serif',
  },
  radius: { sm: "2px", md: "4px", lg: "4px" },
  shadow: "0 0 0 1px var(--widget-ring), 0 3px 6px rgb(60 35 15 / 0.45)",
  header: "band",
  marks: { selected: "pencil", today: "underline", good: "flower", bad: "slash", reminder: "flag", check: "tick", add: "stamp", section: "tab" },
  overlay: { texture: grain, watermark: { image: folk, ink: "#2a4b6c", opacity: 0.07 } },
  rule: { color: "var(--color-band)" },
  sheet: "bloc",
};
