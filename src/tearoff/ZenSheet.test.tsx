import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import type { DayInfo } from "../shared/types";
import { tokens } from "../shared/theme";
import { THEMES } from "../shared/themes";
import { quoteFor } from "./quotes";
import { ZenSheet } from "./ZenSheet";

const info = {
  date: "2026-12-11",
  lunar: { day: 3, month: 11, year: 2026, leap: false },
  dayCanChi: "Kỷ Mùi",
  monthCanChi: "Canh Tý",
  yearCanChi: "Bính Ngọ",
  solarTerm: "Đại Tuyết",
  startsSolarTerm: false,
  holiday: null,
  observances: [],
  luckyHours: [],
} as unknown as DayInfo;

describe("Zen tear-off sheet", () => {
  const markup = renderToStaticMarkup(<ZenSheet info={info} onSelect={() => {}} />);

  it("is the sheet of the Zen theme", () => {
    expect(THEMES.zen.sheet).toBe("zen");
  });

  it("shows the solar day, the lunar day and the solar term", () => {
    expect(markup).toContain(">11</time>");
    expect(markup).toContain("Ngày 3 tháng 11 âm lịch");
    expect(markup).toContain("Tiết Đại Tuyết");
  });

  it("parts the solar and lunar day with the endless knot and circles the quote with an ensō", () => {
    expect(markup.indexOf("data-knot")).toBeGreaterThan(markup.indexOf("</time>"));
    expect(markup.indexOf("data-knot")).toBeLessThan(markup.indexOf("tháng 11 âm lịch"));
    expect(markup).toContain("data-enso");
    expect(markup).toContain(quoteFor(info.date));
  });

  it("draws the knot, the ensō and the lotus watermark in the decorative bronze", () => {
    expect(markup.match(/text-\(--color-trim\)/g)).toHaveLength(2);
    expect(tokens("light", "#4a5d4e", undefined, "zen")["--color-trim"]).toBe("#c5a059");
    expect(tokens("dark", "#4a5d4e", undefined, "zen")["--color-trim"]).toBe("#d4af37");
    expect(THEMES.zen.overlay.watermark?.ink).toBe("#c5a059");
  });
});
