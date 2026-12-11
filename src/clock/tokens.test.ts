import { describe, expect, it } from "vitest";
import { contrast } from "../shared/theme";
import type { ClockFace, Element } from "../shared/types";
import { clockVariables, faceTokens } from "./tokens";

const FACES: ClockFace[] = ["ink", "elements", "bagua", "luopan"];
const ELEMENTS: Element[] = ["wood", "fire", "earth", "metal", "water"];

describe("clock face tokens", () => {
  it.each(FACES.flatMap((face) => ELEMENTS.map((element) => [face, element] as const)))("%s/%s keeps text readable", (face, element) => {
    const tokens = faceTokens(face, element);
    for (const text of [tokens.ink, tokens.muted, tokens.accent]) expect(contrast(text, tokens.dial)).toBeGreaterThanOrEqual(4.5);
    expect(contrast(tokens.second, tokens.dial)).toBeGreaterThanOrEqual(3);
    expect(contrast(tokens.sealInk, tokens.accent)).toBeGreaterThanOrEqual(4.5);
  });

  it("follows the element only on the five elements face", () => {
    expect(new Set(ELEMENTS.map((e) => faceTokens("elements", e).dial)).size).toBe(5);
    expect(new Set(ELEMENTS.map((e) => faceTokens("bagua", e).dial)).size).toBe(1);
  });

  it("exposes every token as a CSS variable", () => {
    expect(clockVariables(faceTokens("ink", "fire"))).toMatchObject({ "--clock-dial": "#f6f4ee", "--clock-seal-ink": "#fbf6ee" });
  });
});
