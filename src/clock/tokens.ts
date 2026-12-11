/** Bảng màu của 4 mặt đồng hồ, độc lập với theme chung. */
import type { ClockFace, Element } from "../shared/types";

export type FaceTokens = {
  dial: string;
  rim: string;
  ink: string;
  muted: string;
  accent: string;
  second: string;
  line: string;
  /** Chữ trên nền `accent` (triện son, nút đang chọn). */
  sealInk: string;
};

const INK: FaceTokens = { dial: "#f6f4ee", rim: "#bcb8ac", ink: "#1d1e1f", muted: "#55585a", accent: "#a93223", second: "#a93223", line: "#d3d0c6", sealInk: "#fbf6ee" };
const BAGUA: FaceTokens = { dial: "#16110d", rim: "#8c7142", ink: "#f1e6cf", muted: "#c4b18c", accent: "#d1ab62", second: "#d1ab62", line: "#4a3b25", sealInk: "#16110d" };
const LUOPAN: FaceTokens = { dial: "#101417", rim: "#7d6a43", ink: "#eef0ea", muted: "#aab4b2", accent: "#e5be6b", second: "#ef6a55", line: "#39454a", sealInk: "#101417" };

/** Mặt Ngũ Hành đổi màu theo hành của giờ. */
const ELEMENTS: Record<Element, FaceTokens> = {
  wood: { dial: "#0f241d", rim: "#3f7a62", ink: "#eaf5ef", muted: "#b5d2c3", accent: "#6fc29c", second: "#6fc29c", line: "#26493b", sealInk: "#0f241d" },
  fire: { dial: "#2b1512", rim: "#8a4a37", ink: "#f7ece4", muted: "#d9bfb2", accent: "#f08a62", second: "#f08a62", line: "#5c342a", sealInk: "#2b1512" },
  earth: { dial: "#2a1f0c", rim: "#8a6a2c", ink: "#f8efdc", muted: "#d9c69c", accent: "#e8b552", second: "#e8b552", line: "#52401b", sealInk: "#2a1f0c" },
  metal: { dial: "#f2ece0", rim: "#b39f73", ink: "#26211a", muted: "#5c5344", accent: "#755718", second: "#755718", line: "#d8cdb4", sealInk: "#f2ece0" },
  water: { dial: "#0d1726", rim: "#3d5a86", ink: "#e8eef8", muted: "#b3c2da", accent: "#7fa8e0", second: "#7fa8e0", line: "#24344f", sealInk: "#0d1726" },
};

export function faceTokens(face: ClockFace, element: Element): FaceTokens {
  if (face === "elements") return ELEMENTS[element];
  if (face === "bagua") return BAGUA;
  return face === "luopan" ? LUOPAN : INK;
}

export function clockVariables(tokens: FaceTokens): Record<string, string> {
  const kebab = (name: string) => name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);
  return Object.fromEntries(Object.entries(tokens).map(([name, value]) => [`--clock-${kebab(name)}`, value]));
}

/** Thứ tự tương sinh theo chiều kim đồng hồ. */
export const ELEMENT_ORDER: Element[] = ["wood", "fire", "earth", "metal", "water"];
/** Sắc riêng của từng cung, đủ thấy trên cả nền tối lẫn nền sáng. */
export const ELEMENT_HUES: Record<Element, string> = { wood: "#4f9a78", fire: "#d0684a", earth: "#bf8c32", metal: "#a8946a", water: "#5580bd" };
