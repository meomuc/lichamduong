import type { Palette, ThemeDefinition } from "./types";

const light: Palette = {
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
  band: "#b91c1c",
  "on-band": "#ffffff",
  header: "#f5f1e8",
  "on-header": "#0f172a",
};

const dark: Palette = {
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
  "on-band": "#ffffff",
  header: "#1f232b",
  "on-header": "#eef1f6",
};

// Trong mờ nhưng đủ đục để chữ vẫn đạt 4.5:1 trên mọi hình nền.
const glass: Palette = {
  ...light,
  paper: "rgb(255 253 248 / 0.9)",
  surface: "rgb(245 241 232 / 0.94)",
  field: "rgb(255 255 255 / 0.94)",
  header: "rgb(245 241 232 / 0.94)",
};

export const modern: ThemeDefinition = {
  id: "modern",
  name: "Mặc định",
  description: "Tối giản, màu nhấn tùy chọn.",
  modes: ["light", "dark", "glass"],
  palettes: { light, dark, glass },
  accent: "user",
  fonts: {
    sans: '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif',
    serif: 'Cambria, "Times New Roman", serif',
    display: 'Cambria, "Times New Roman", serif',
    condensed: '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif',
  },
  radius: { sm: "4px", md: "8px", lg: "12px" },
  shadow: "0 0 0 1px var(--widget-ring), 0 2px 6px rgb(15 23 42 / 0.32)",
  header: "plain",
  marks: { selected: "circle", today: "dashed", good: "star", bad: "cross", reminder: "dot", check: "square", add: "outline", section: "chevron" },
  overlay: {},
  sheet: "classic",
};
