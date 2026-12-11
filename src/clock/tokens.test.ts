import { describe, expect, it } from "vitest";
import { contrast } from "../shared/theme";
import type { Element } from "../shared/types";
import { clockVariables, digitStyle, faceTokens, resolveFace } from "./tokens";

/** Mặt có bảng màu riêng; mặt tối giản lấy màu theme. */
const FACES = ["ink", "elements", "bagua", "luopan", "mandala", "zodiac", "dharma"] as const;
const PAINTED = ["bloc", ...FACES] as const;
const ELEMENTS: Element[] = ["wood", "fire", "earth", "metal", "water"];

describe("clock face tokens", () => {
  it.each(PAINTED.flatMap((face) => ELEMENTS.map((element) => [face, element] as const)))("%s/%s keeps text readable", (face, element) => {
    const tokens = faceTokens(face, element);
    for (const text of [tokens.ink, tokens.muted, tokens.accent]) expect(contrast(text, tokens.dial)).toBeGreaterThanOrEqual(4.5);
    expect(contrast(tokens.second, tokens.dial)).toBeGreaterThanOrEqual(3);
    expect(contrast(tokens.sealInk, tokens.accent)).toBeGreaterThanOrEqual(4.5);
  });

  it("follows the element only on the five elements face", () => {
    expect(new Set(ELEMENTS.map((e) => faceTokens("elements", e).dial)).size).toBe(5);
    expect(new Set(ELEMENTS.map((e) => faceTokens("bagua", e).dial)).size).toBe(1);
  });

  it("draws the theme's own face unless one is picked by hand", () => {
    expect(["modern", "bloc", "inkwash", "taoist", "vajrayana", "yinyang", "zen"].map((skin) => resolveFace("theme", skin))).toEqual(["minimal", "bloc", "ink", "bagua", "mandala", "zodiac", "dharma"]);
    expect(resolveFace("luopan", "bloc")).toBe("luopan");
    expect(resolveFace("theme", "lạ")).toBe("minimal");
  });

  it("takes the minimal face's colours from the theme", () => {
    expect(faceTokens("minimal", "fire")).toMatchObject({ dial: "var(--color-paper)", ink: "var(--color-ink)", accent: "var(--color-accent)" });
  });

  it.each(["minimal", "bloc", "ink", "bagua", "mandala", "zodiac"] as const)("paints the %s face with the theme's mode and accent when it follows the theme", (face) => {
    expect(faceTokens(face, "fire", true)).toMatchObject({ dial: "var(--color-paper)", ink: "var(--color-ink)", muted: "var(--color-muted)", accent: "var(--color-accent)", second: "var(--color-accent)", sealInk: "var(--color-on-accent)" });
  });

  it("keeps each themed face's own touch", () => {
    expect(faceTokens("bloc", "fire", true).rim).toBe("var(--color-band)");
    expect(faceTokens("bagua", "fire", true).rim).toBe("var(--color-gold)");
    expect(faceTokens("ink", "fire", true)).toMatchObject({ stamp: "var(--color-band)", stampInk: "var(--color-on-band)" });
  });

  it("keeps the colours of a face picked by hand", () => {
    expect(faceTokens("ink", "fire", false).dial).toBe("#f6f4ee");
    expect(faceTokens("bagua", "fire").dial).toBe("#16110d");
  });

  it("gives every face its own numerals", () => {
    const rendered = ["minimal", "bloc", ...FACES] as const;
    const styles = rendered.map((face) => JSON.stringify(digitStyle(face)));
    expect(new Set(styles).size).toBe(rendered.length);
    expect(digitStyle("ink").fontFamily).toContain("Palatino");
    expect(digitStyle("bloc").fontStretch).toBe("condensed");
  });

  it("exposes every token as a CSS variable", () => {
    expect(clockVariables(faceTokens("ink", "fire"))).toMatchObject({ "--clock-dial": "#f6f4ee", "--clock-seal-ink": "#fbf6ee" });
  });
});
