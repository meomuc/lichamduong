import brushSource from "./art/brush.svg?raw";
import mountainsSource from "./art/mountains.svg?raw";
import fiberSource from "./art/xuan-fiber.svg?raw";
import { recolor } from "./recolor";
import type { Overlay, Palette, ThemeDefinition } from "./types";

/** Giấy trắng, mực đen; son chỉ cho ấn, Chủ nhật, ngày lễ và ngày xấu. */
const light: Palette = {
  paper: "#fcfcfa",
  surface: "#efefeb",
  line: "#c9c9c3",
  edge: "#55554f",
  field: "#ffffff",
  ink: "#080808",
  muted: "#3f3f3c",
  gold: "#5c430f",
  red: "#a81b10",
  green: "#1f4a34",
  band: "#a81b10",
  "on-band": "#fcfcfa",
  header: "#efefeb",
  "on-header": "#080808",
  solar: "#080808",
};

/** Mực đêm: bản âm của giấy trắng. */
const dark: Palette = {
  paper: "#0a0a0a",
  surface: "#171717",
  line: "#363636",
  edge: "#a3a39e",
  field: "#000000",
  ink: "#fafaf7",
  muted: "#c4c4be",
  gold: "#e3c27a",
  red: "#ff7a68",
  green: "#8ecfa8",
  band: "#b83b2a",
  "on-band": "#fbf6ea",
  header: "#171717",
  "on-header": "#fafaf7",
  solar: "#fafaf7",
};

/** Cùng bộ sợi giấy, núi và nét cọ, vẽ bằng mực của từng chế độ. */
const art = (fiber: string, ink: string, rule: string): { overlay: Overlay; rule: { color: string; image: string } } => ({
  overlay: {
    texture: recolor(fiberSource, "#8a7d62", fiber),
    watermark: { image: recolor(mountainsSource, "#595959", ink), ink, opacity: 0.07, position: "bottom center", size: "100% auto" },
  },
  rule: { color: rule, image: recolor(brushSource, "#3b3b3b", ink) },
});

const day = art("#77776f", "#1a1a1a", "#55554f");

const serif = '"Palatino Linotype", "Book Antiqua", Cambria, serif';
const sans = '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif';

export const inkwash: ThemeDefinition = {
  id: "inkwash",
  name: "Thủy Mặc",
  description: "Đen trắng, núi mực, ấn son.",
  modes: ["light", "dark"],
  palettes: { light, dark },
  accents: [
    { name: "Mực", light: "#080808", dark: "#fafaf7" },
    { name: "Son", light: "#a81b10", dark: "#ff7a68" },
    { name: "Chàm", light: "#1e3a6e", dark: "#9db8ee" },
    { name: "Trúc", light: "#25523a", dark: "#8ecfa8" },
  ],
  modeNames: { light: "Giấy trắng", dark: "Mực đêm" },
  fonts: { sans, serif, display: serif, condensed: sans },
  radius: { sm: "2px", md: "4px", lg: "8px" },
  shadow: "0 0 0 1px var(--widget-ring), 0 2px 8px rgb(0 0 0 / 0.28)",
  header: "plain",
  marks: { selected: "brush", today: "dot", good: "plum", bad: "stroke", reminder: "drop", check: "brush", add: "seal", section: "seal" },
  overlay: day.overlay,
  rule: day.rule,
  variants: { dark: art("#bdbdb6", "#d8d8d4", "#8a8a84") },
  seal: true,
  sheet: "classic",
};
