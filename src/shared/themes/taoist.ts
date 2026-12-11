import ebony from "./art/ebony.svg";
import frame from "./art/fret-frame.svg";
import taiji from "./art/taiji.svg";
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

const serif = 'Constantia, Cambria, "Times New Roman", serif';
const sans = '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif';

export const taoist: ThemeDefinition = {
  id: "taoist",
  name: "Đạo Giáo",
  description: "Gỗ mun, vàng kim, bát quái.",
  modes: ["dark"],
  palettes: { dark },
  accent: "#d4af37",
  fonts: { sans, serif, display: serif, condensed: sans },
  radius: { sm: "2px", md: "3px", lg: "4px" },
  shadow: "0 0 0 1px var(--widget-ring), 0 3px 8px rgb(0 0 0 / 0.5)",
  header: "plain",
  marks: { selected: "octagon", today: "dashed-octagon", good: "diamond", bad: "yao", reminder: "bead", check: "diamond", add: "double", section: "trigram" },
  overlay: { texture: ebony, frame, watermark: { image: taiji, ink: "#d4af37", opacity: 0.08, position: "center", size: "92% auto" } },
  rule: { color: "#6f6338" },
  sheet: "taoist",
};
