import brush from "./art/brush.svg";
import mountains from "./art/mountains.svg";
import fiber from "./art/xuan-fiber.svg";
import type { Palette, ThemeDefinition } from "./types";

/** Giấy tuyên chỉ, mực tàu và một màu son duy nhất. */
const light: Palette = {
  paper: "#f4f0e6",
  surface: "#ebe6da",
  line: "#d5cebd",
  edge: "#77705f",
  field: "#faf8f2",
  ink: "#1c1c1c",
  muted: "#595959",
  gold: "#6b4e16",
  red: "#b83b2a",
  green: "#2f4f3e",
  band: "#b83b2a",
  "on-band": "#fbf6ea",
  header: "#ebe6da",
  "on-header": "#1c1c1c",
  solar: "#1c1c1c",
};

const serif = '"Palatino Linotype", "Book Antiqua", Cambria, serif';
const sans = '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif';

export const inkwash: ThemeDefinition = {
  id: "inkwash",
  name: "Thủy Mặc",
  description: "Giấy tuyên, núi mực, ấn son.",
  modes: ["light"],
  palettes: { light },
  accents: [
    { name: "Mực", light: "#080808", dark: "#fafaf7" },
    { name: "Son", light: "#a81b10", dark: "#ff7a68" },
    { name: "Chàm", light: "#1e3a6e", dark: "#9db8ee" },
    { name: "Trúc", light: "#25523a", dark: "#8ecfa8" },
  ],
  modeNames: { light: "Giấy trắng", dark: "Mực đêm" },
  fonts: { sans, serif, display: serif, condensed: sans },
  radius: { sm: "2px", md: "4px", lg: "8px" },
  shadow: "0 0 0 1px var(--widget-ring), 0 2px 8px rgb(28 28 28 / 0.28)",
  header: "plain",
  marks: { selected: "brush", today: "dot", good: "plum", bad: "stroke", reminder: "drop", check: "brush", add: "seal", section: "seal" },
  overlay: { texture: fiber, watermark: { image: mountains, ink: "#595959", opacity: 0.07, position: "bottom center", size: "100% auto" } },
  rule: { color: "#8d877a", image: brush },
  seal: true,
  sheet: "classic",
};
