import { describe, expect, it } from "vitest";
import { contrast, tokens, type Theme } from "./theme";

const themes: Theme[] = ["light", "dark", "glass"];
const accents = ["#1e3a8a", "#ffff00", "#000000", "#ffffff", "#808080", "#ff0000", "#00ffcc"];
// Nền kính được pha với hình nền, xét hai cực đen và trắng.
const wallpapers = ["#000000", "#ffffff"];

describe("theme tokens", () => {
  it.each(themes)("keeps every text color readable in %s", (theme) => {
    const t = tokens(theme, "#1e3a8a");
    for (const wallpaper of wallpapers) {
      for (const background of [t["--color-paper"], t["--color-surface"]]) {
        for (const name of ["ink", "muted", "gold", "red", "green", "accent"]) {
          expect(contrast(t[`--color-${name}`], background, wallpaper), `${name} on ${background}`).toBeGreaterThanOrEqual(4.5);
        }
      }
    }
  });

  it.each(themes)("adjusts any accent until it is readable in %s", (theme) => {
    for (const accent of accents) {
      const t = tokens(theme, accent);
      for (const wallpaper of wallpapers) {
        expect(contrast(t["--color-accent"], t["--color-surface"], wallpaper), accent).toBeGreaterThanOrEqual(4.5);
      }
      expect(contrast(t["--color-on-accent"], t["--color-accent"]), accent).toBeGreaterThanOrEqual(4.5);
    }
  });

  it("keeps an accent that is already readable", () => {
    expect(tokens("light", "#1e3a8a")["--color-accent"]).toBe("#1e3a8a");
  });
});
