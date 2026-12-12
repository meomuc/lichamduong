import { describe, expect, it } from "vitest";
import rust from "../../crates/core/src/config.rs?raw";
import { contrast, tokens, type Theme, tint } from "./theme";
import { THEMES, overlayOf } from "./themes";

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

describe("accents of a theme", () => {
  const skins = Object.values(THEMES);

  it.each(skins)("$id offers at least four, all readable in every mode", (skin) => {
    expect(skin.accents.length).toBeGreaterThanOrEqual(4);
    for (const mode of skin.modes) {
      for (const preset of skin.accents) {
        const t = tokens(mode, preset.light, undefined, skin.id);
        expect(contrast(t["--color-accent"], t["--color-surface"]), `${skin.id}/${mode} ${preset.name}`).toBeGreaterThanOrEqual(4.5);
        expect(contrast(t["--color-on-accent"], t["--color-accent"]), `${skin.id}/${mode} ${preset.name}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });

  it("uses the shade of a preset that suits the mode", () => {
    const [gold] = THEMES.taoist.accents;
    expect(tokens("dark", gold.light, undefined, "taoist")["--color-accent"]).toBe(gold.dark);
  });

  it("keeps a color of the user's own on a themed skin", () => {
    expect(tokens("light", "#14532d", undefined, "bloc")["--color-accent"]).toBe("#14532d");
  });

  // Rust phải biết vẻ ban đầu của mỗi theme để đổi theme và nâng cấp cài đặt cũ.
  it("starts every theme with the look config.rs assumes", () => {
    const body = rust.slice(rust.indexOf("fn default_look"), rust.indexOf("fn switch_look"));
    const looks = new Map([...body.matchAll(/"(\w+)" => \(Theme::(\w+), "(#\w+)"\)/g)].map(([, id, mode, accent]) => [id, [mode.toLowerCase(), accent]]));
    const fallback = body.match(/_ => \(Theme::(\w+), "(#\w+)"\)/)!;
    for (const skin of skins) {
      expect([skin.modes[0], skin.accents[0].light], skin.id).toEqual(looks.get(skin.id) ?? [fallback[1].toLowerCase(), fallback[2]]);
    }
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

describe("themes", () => {
  const backgrounds = [null, "#fce7f3", "#172554", "#808080"];
  const text = ["ink", "muted", "gold", "red", "green", "accent", "solar"];

  it.each(Object.values(THEMES))("$id stays readable in every mode", (skin) => {
    for (const mode of skin.modes) {
      for (const background of backgrounds) {
        const t = tokens(mode, "#1e3a8a", { background, textColor: null }, skin.id);
        const paper = t["--color-paper"];
        for (const wallpaper of wallpapers) {
          // Chữ nằm trên cả vùng có hình chìm.
          const mark = overlayOf(skin, mode).watermark;
          const printed = mark ? tint(paper, mark.ink, mark.opacity) : paper;
          for (const surface of [paper, t["--color-surface"], printed]) {
            for (const name of text) {
              expect(contrast(t[`--color-${name}`], surface, wallpaper), `${skin.id}/${mode}/${background} ${name}`).toBeGreaterThanOrEqual(4.5);
            }
          }
          expect(contrast(t["--color-on-header"], t["--color-header"], wallpaper), `${skin.id}/${mode} header`).toBeGreaterThanOrEqual(4.5);
        }
        expect(contrast(t["--color-on-band"], t["--color-band"]), `${skin.id} band`).toBeGreaterThanOrEqual(4.5);
        expect(contrast(t["--color-on-accent"], t["--color-accent"])).toBeGreaterThanOrEqual(4.5);
      }
    }
  });

  it.each(["bloc", "taoist", "inkwash"] as const)("%s has a light and a dark mode with artwork of its own", (id) => {
    const skin = THEMES[id];
    expect(skin.modes).toEqual(expect.arrayContaining(["light", "dark"]));
    expect(overlayOf(skin, "light").watermark!.image).not.toBe(overlayOf(skin, "dark").watermark!.image);
  });

  it("offers the same themes as the Rust side", () => {
    const skins = rust.match(/pub const SKINS: \[&str; \d+\] = \[([^\]]*)\]/)![1];
    expect([...skins.matchAll(/"(\w+)"/g)].map((m) => m[1])).toEqual(Object.keys(THEMES));
  });

  it("paints the Vajrayana theme with a five-colour strip under its maroon header", () => {
    const { vajrayana } = THEMES;
    expect(vajrayana.modes).toEqual(["light", "dark"]);
    expect(vajrayana.strip).toEqual(["#1f4fbf", "#f5f5f0", "#c8281e", "#1e8a5a", "#e8b31c"]);
    for (const mode of vajrayana.modes) expect(vajrayana.palettes[mode]!.header).toBe("#7a1620");
  });

  it("balances the Yin-Yang theme: each mode is the other turned inside out", () => {
    const { yinyang } = THEMES;
    expect(yinyang.modes).toEqual(["light", "dark"]);
    // Mực của chế độ này là nền của chế độ kia.
    expect(yinyang.palettes.dark!.paper).toBe(yinyang.palettes.light!.ink);
    expect(yinyang.palettes.dark!.paper).toBe(yinyang.palettes.light!.band);
    expect(yinyang.palettes.dark!.band).toBe(yinyang.palettes.dark!.ink);
  });

  it("keeps text on the jade tiles readable in every theme and mode that has them", () => {
    for (const skin of Object.values(THEMES)) {
      for (const mode of skin.modes) {
        const { jade, "on-band": onBand } = skin.palettes[mode]!;
        if (jade) expect(contrast(onBand, jade), `${skin.id}/${mode}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });

  it.each(["bloc", "yinyang"] as const)("keeps the %s band of the current mode on a custom background", (id) => {
    for (const mode of THEMES[id].modes) {
      const t = tokens(mode, "#1e3a8a", { background: "#808080", textColor: null }, id);
      expect([t["--color-band"], t["--color-header"]], mode).toEqual([THEMES[id].palettes[mode]!.band, THEMES[id].palettes[mode]!.header]);
    }
  });

  it("keeps the colors of the old calendar block", () => {
    const t = tokens("light", "#1e3a8a", undefined, "bloc");
    expect([t["--color-paper"], t["--color-band"], t["--color-on-band"], t["--color-red"], t["--color-solar"], t["--color-ink"]]).toEqual(["#eae0c8", "#b54434", "#f7f0df", "#a62c21", "#2a4b6c", "#4a3525"]);
  });

  it.each(["light", "dark"] as const)("draws the ink wash in black and white in %s mode, red kept for the seal", (mode) => {
    const t = tokens(mode, "#080808", undefined, "inkwash");
    // Xám trung tính: ba kênh gần bằng nhau, không ngả vàng như giấy cũ.
    const channels = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
    for (const name of ["paper", "surface", "line", "edge", "ink", "muted", "solar"]) {
      const rgb = channels(t[`--color-${name}`]);
      expect(Math.max(...rgb) - Math.min(...rgb), name).toBeLessThanOrEqual(8);
    }
    expect(contrast(t["--color-ink"], t["--color-paper"])).toBeGreaterThanOrEqual(17);
    for (const name of ["red", "band"]) {
      const [r, g, b] = channels(t[`--color-${name}`]);
      expect(r - Math.max(g, b), name).toBeGreaterThan(80);
    }
  });

  it("keeps the Taoist ebony, ivory and old gold", () => {
    const t = tokens("dark", "#644806", undefined, "taoist");
    expect([t["--color-paper"], t["--color-surface"], t["--color-ink"], t["--color-muted"], t["--color-accent"], t["--color-band"], t["--color-jade"]]).toEqual(["#161b22", "#1d232c", "#f0e6d2", "#9ba3af", "#d4af37", "#c0392b", "#2e6f65"]);
    expect(contrast(t["--color-on-band"], t["--color-jade"])).toBeGreaterThanOrEqual(4.5);
  });

  it("drops the dark brush rules on a dark custom background", () => {
    const dark = tokens("light", "#1e3a8a", { background: "#172554", textColor: null }, "inkwash");
    expect([dark["--rule-image"], dark["--rule-color"]]).toEqual(["none", "initial"]);
    expect(tokens("light", "#1e3a8a", { background: "#fce7f3", textColor: null }, "inkwash")["--rule-image"]).toBeUndefined();
  });

  it("falls back to a mode the theme supports and to modern for unknown themes", () => {
    expect(tokens("glass", "#1e3a8a", undefined, "bloc")).toEqual(tokens("light", "#1e3a8a", undefined, "bloc"));
    expect(tokens("dark", "#1e3a8a", undefined, "khong-co")).toEqual(tokens("dark", "#1e3a8a"));
  });
});

describe("zen theme", () => {
  it("comes in paper, ebony and a translucent paper", () => {
    const zen = THEMES.zen;
    expect(zen.modes).toEqual(["light", "dark", "glass"]);
    const colors = (mode: "light" | "dark") => [zen.palettes[mode]!.paper, zen.palettes[mode]!.ink, zen.palettes[mode]!.muted];
    expect(colors("light")).toEqual(["#f8f6f0", "#2c2c2a", "#6e6d68"]);
    expect(colors("dark")).toEqual(["#1c1917", "#efece6", "#9c958b"]);
    expect(zen.accents[0]).toMatchObject({ light: "#4a5d4e", dark: "#d4af37" });
    expect(zen.palettes.glass!.paper).toBe("rgb(248 246 240 / 0.9)");
  });

  it("keeps its lotus watermark faint", () => {
    for (const mode of THEMES.zen.modes) {
      const mark = overlayOf(THEMES.zen, mode).watermark!;
      expect(mark.opacity).toBeGreaterThanOrEqual(0.06);
      expect(mark.opacity).toBeLessThanOrEqual(0.1);
    }
  });
});
