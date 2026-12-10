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

describe("custom background and text color", () => {
  const backgrounds = ["#ffffff", "#000000", "#1e3a8a", "#ffeb3b", "#808080", "#767676", "#b91c1c", "#0f766e", "#fce7f3"];
  const texts = [null, "#ffffff", "#000000", "#888888", "#ff0000"];

  it.each(themes)("stays readable on any background in %s", (theme) => {
    for (const background of backgrounds) {
      for (const textColor of texts) {
        const t = tokens(theme, "#1e3a8a", { background, textColor });
        for (const wallpaper of wallpapers) {
          for (const surface of [t["--color-paper"], t["--color-surface"]]) {
            for (const name of ["ink", "muted", "gold", "red", "green", "accent"]) {
              expect(contrast(t[`--color-${name}`], surface, wallpaper), `${name} on ${background}/${textColor}`).toBeGreaterThanOrEqual(4.5);
            }
          }
        }
        expect(contrast(t["--color-on-accent"], t["--color-accent"])).toBeGreaterThanOrEqual(4.5);
      }
    }
  });

  it("uses the chosen colors when they are already readable", () => {
    const t = tokens("light", "#1e3a8a", { background: "#fce7f3", textColor: "#3b0764" });
    expect(t["--color-paper"]).toBe("#fce7f3");
    expect(t["--color-ink"]).toBe("#3b0764");
  });

  it("changes nothing without custom colors", () => {
    expect(tokens("dark", "#1e3a8a", { background: null, textColor: null })).toEqual(tokens("dark", "#1e3a8a"));
  });

  it("keeps a light background translucent in glass mode", () => {
    expect(tokens("glass", "#1e3a8a", { background: "#fce7f3", textColor: null })["--color-paper"]).toBe("rgb(252 231 243 / 0.9)");
  });
});
