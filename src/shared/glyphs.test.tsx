import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { BellGlyph, SettingsGlyph } from "./glyphs";
import { THEMES } from "./themes";
import { DharmaWheel, TempleBell } from "./zen/icons";

describe("themed control glyphs", () => {
  it("gives only the Zen theme its own bell and settings wheel", () => {
    const own = Object.values(THEMES).filter((theme) => theme.glyphs);
    expect(own.map((theme) => theme.id)).toEqual(["zen"]);
  });

  it("draws the temple bell and the dharma wheel for the Zen set", () => {
    expect(renderToStaticMarkup(<BellGlyph set="zen" size={14} />)).toBe(renderToStaticMarkup(<TempleBell size={14} strokeWidth={1.5} />));
    expect(renderToStaticMarkup(<SettingsGlyph set="zen" size={14} />)).toBe(renderToStaticMarkup(<DharmaWheel size={14} strokeWidth={1.5} />));
  });

  it("keeps the Lucide icons for the other themes", () => {
    expect(renderToStaticMarkup(<BellGlyph size={14} />)).toContain("lucide-bell");
    expect(renderToStaticMarkup(<BellGlyph size={16} ringing />)).toContain("lucide-bell-ring");
    expect(renderToStaticMarkup(<SettingsGlyph size={14} />)).toContain("lucide-settings");
  });
});
