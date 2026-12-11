/** Màu và phông số của các mặt đồng hồ. */
import type { ClockFace, Element } from "../shared/types";

/** Mặt thực sự được vẽ: hai mặt cuối chỉ có khi chọn "Theo theme". */
export type RenderedFace = Exclude<ClockFace, "theme"> | "minimal" | "bloc";

const THEME_FACES: Record<string, RenderedFace> = { modern: "minimal", bloc: "bloc", inkwash: "ink", taoist: "bagua", vajrayana: "mandala", yinyang: "zodiac", zen: "dharma" };

export function resolveFace(face: ClockFace, skin: string): RenderedFace {
  return face === "theme" ? (THEME_FACES[skin] ?? "minimal") : face;
}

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
  /** Triện son, khi khác `accent`. */
  stamp?: string;
  stampInk?: string;
};

const INK: FaceTokens = { dial: "#f6f4ee", rim: "#bcb8ac", ink: "#1d1e1f", muted: "#55585a", accent: "#a93223", second: "#a93223", line: "#d3d0c6", sealInk: "#fbf6ee" };
const BAGUA: FaceTokens = { dial: "#16110d", rim: "#8c7142", ink: "#f1e6cf", muted: "#c4b18c", accent: "#d1ab62", second: "#d1ab62", line: "#4a3b25", sealInk: "#16110d" };
const LUOPAN: FaceTokens = { dial: "#101417", rim: "#7d6a43", ink: "#eef0ea", muted: "#aab4b2", accent: "#e5be6b", second: "#ef6a55", line: "#39454a", sealInk: "#101417" };

const MANDALA: FaceTokens = { dial: "#101a3d", rim: "#b58f3a", ink: "#f7ecd0", muted: "#c3c7e0", accent: "#f0b93a", second: "#ff8f7c", line: "#35427a", sealInk: "#101a3d" };

const ZODIAC: FaceTokens = { dial: "#f7f4ec", rim: "#111214", ink: "#111214", muted: "#44464c", accent: "#a82119", second: "#a82119", line: "#c9c4b6", sealInk: "#f7f4ec" };

const DHARMA: FaceTokens = { dial: "#1c1917", rim: "#d4af37", ink: "#efece6", muted: "#b3aca1", accent: "#d4af37", second: "#e2705f", line: "#3b352f", sealInk: "#1c1917" };

/** Mặt Ngũ Hành đổi màu theo hành của giờ. */
const ELEMENTS: Record<Element, FaceTokens> = {
  wood: { dial: "#0f241d", rim: "#3f7a62", ink: "#eaf5ef", muted: "#b5d2c3", accent: "#6fc29c", second: "#6fc29c", line: "#26493b", sealInk: "#0f241d" },
  fire: { dial: "#2b1512", rim: "#8a4a37", ink: "#f7ece4", muted: "#d9bfb2", accent: "#f08a62", second: "#f08a62", line: "#5c342a", sealInk: "#2b1512" },
  earth: { dial: "#2a1f0c", rim: "#8a6a2c", ink: "#f8efdc", muted: "#d9c69c", accent: "#e8b552", second: "#e8b552", line: "#52401b", sealInk: "#2a1f0c" },
  metal: { dial: "#f2ece0", rim: "#b39f73", ink: "#26211a", muted: "#5c5344", accent: "#755718", second: "#755718", line: "#d8cdb4", sealInk: "#f2ece0" },
  water: { dial: "#0d1726", rim: "#3d5a86", ink: "#e8eef8", muted: "#b3c2da", accent: "#7fa8e0", second: "#7fa8e0", line: "#24344f", sealInk: "#0d1726" },
};

/** Giấy ngà, vành đỏ gạch như tờ lịch của theme Lịch Bloc. */
const BLOC: FaceTokens = { dial: "#eae0c8", rim: "#b54434", ink: "#4a3525", muted: "#58412e", accent: "#a62c21", second: "#a62c21", line: "#cfa695", sealInk: "#f7f0df" };
/** Theme Engine đã bảo đảm các cặp màu này đọc được ở mọi chế độ. */
const MINIMAL: FaceTokens = {
  dial: "var(--color-paper)",
  rim: "var(--color-edge)",
  ink: "var(--color-ink)",
  muted: "var(--color-muted)",
  accent: "var(--color-accent)",
  second: "var(--color-accent)",
  line: "var(--color-line)",
  sealInk: "var(--color-on-accent)",
};

/** Mặt "Theo theme": màu theo chế độ và màu nhấn đang chọn, giữ lại một nét riêng của mặt. */
const THEMED: Partial<Record<RenderedFace, Partial<FaceTokens>>> = {
  minimal: {},
  bloc: { rim: "var(--color-band)" },
  ink: { stamp: "var(--color-band)", stampInk: "var(--color-on-band)" },
  bagua: { rim: "var(--color-gold)" },
  mandala: { rim: "var(--color-gold)" },
  zodiac: { rim: "var(--color-ink)" },
  dharma: { rim: "var(--color-gold)" },
};

const PALETTES: Record<Exclude<RenderedFace, "elements">, FaceTokens> = { minimal: MINIMAL, bloc: BLOC, ink: INK, bagua: BAGUA, luopan: LUOPAN, mandala: MANDALA, zodiac: ZODIAC, dharma: DHARMA };

export function faceTokens(face: RenderedFace, element: Element, followsTheme = false): FaceTokens {
  if (followsTheme && THEMED[face]) return { ...MINIMAL, ...THEMED[face] };
  return face === "elements" ? ELEMENTS[element] : PALETTES[face];
}

export type DigitStyle = { fontFamily: string; fontWeight: number; fontStretch?: "condensed" };

/** Chỉ dùng phông có sẵn của Windows. */
const DIGITS: Record<RenderedFace, DigitStyle> = {
  minimal: { fontFamily: '"Segoe UI Variable Display", "Segoe UI", sans-serif', fontWeight: 300 },
  bloc: { fontFamily: '"Bahnschrift Condensed", Bahnschrift, "Arial Narrow", sans-serif', fontWeight: 700, fontStretch: "condensed" },
  ink: { fontFamily: '"Palatino Linotype", Cambria, serif', fontWeight: 400 },
  elements: { fontFamily: "Constantia, Cambria, serif", fontWeight: 700 },
  bagua: { fontFamily: "Cambria, serif", fontWeight: 700 },
  luopan: { fontFamily: 'Bahnschrift, "Segoe UI", sans-serif', fontWeight: 400 },
  mandala: { fontFamily: "Sylfaen, Constantia, serif", fontWeight: 400 },
  zodiac: { fontFamily: 'Georgia, "Times New Roman", serif', fontWeight: 400 },
  dharma: { fontFamily: '"Segoe UI Variable Display", "Segoe UI", sans-serif', fontWeight: 400 },
};

export function digitStyle(face: RenderedFace): DigitStyle {
  return DIGITS[face];
}

export function clockVariables(tokens: FaceTokens): Record<string, string> {
  const kebab = (name: string) => name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);
  return Object.fromEntries(Object.entries(tokens).map(([name, value]) => [`--clock-${kebab(name)}`, value]));
}

/** Thứ tự tương sinh theo chiều kim đồng hồ. */
export const ELEMENT_ORDER: Element[] = ["wood", "fire", "earth", "metal", "water"];
/** Sắc riêng của từng cung, đủ thấy trên cả nền tối lẫn nền sáng. */
export const ELEMENT_HUES: Record<Element, string> = { wood: "#4f9a78", fire: "#d0684a", earth: "#bf8c32", metal: "#a8946a", water: "#5580bd" };
