import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, test } from "vitest";
import { BadShape, DayRing, GoodShape, ReminderShape, RingShape, SectionShape, TodayShape } from "./marks";
import styles from "./styles.css?raw";
import { THEMES } from "./themes";

const sets = Object.values(THEMES).map((theme) => theme.marks);
const draw = renderToStaticMarkup;

describe("theme mark sets", () => {
  test.each(["selected", "today", "good", "bad", "reminder", "check", "add", "section"] as const)("every theme has its own %s mark", (slot) => {
    expect(new Set(sets.map((marks) => marks[slot])).size).toBe(sets.length);
  });

  test("the ink wash marks today in ink, keeping red for the seal and bad days", () => {
    const today = draw(createElement(DayRing, { marks: THEMES.inkwash.marks, isSelected: false, isToday: true }));
    expect(today).not.toContain("text-red");
  });

  test("the marks differ in shape, not only in colour", () => {
    const plain = (markup: string) => markup.replace(/class="[^"]*"/g, "");
    const unique = (drawings: string[]) => expect(new Set(drawings.map(plain)).size).toBe(sets.length);
    unique(sets.map((m) => draw(createElement(RingShape, { shape: m.selected }))));
    unique(sets.map((m) => draw(createElement(TodayShape, { shape: m.today }))));
    unique(sets.map((m) => draw(createElement(GoodShape, { shape: m.good, isTop: true }))));
    unique(sets.map((m) => draw(createElement(BadShape, { shape: m.bad }))));
    unique(sets.map((m) => draw(createElement(ReminderShape, { shape: m.reminder }))));
  });

  test("section headings carry the theme's mark, folding or not", () => {
    const folding = sets.map((m) => draw(createElement(SectionShape, { shape: m.section, isFold: true })).replace(/class="[^"]*"/g, ""));
    expect(new Set(folding).size).toBe(sets.length);
    // Đơn giản không thêm gì trước tiêu đề không gập được.
    expect(draw(createElement(SectionShape, { shape: "chevron", isFold: false }))).toBe("");
    expect(draw(createElement(SectionShape, { shape: "seal", isFold: false }))).toContain("<svg");
  });

  test("an open Zen section fills the hub, because turning an eight-spoke wheel shows nothing", () => {
    expect(styles).toMatch(/details\[open\] > summary \.fold-wheel circle \+ circle \{[^}]*fill: currentColor/);
  });

  test("the best days are filled and the other good days outlined", () => {
    for (const { good } of sets) {
      const filled = draw(createElement(GoodShape, { shape: good, isTop: true }));
      const outline = draw(createElement(GoodShape, { shape: good, isTop: false }));
      expect(filled).toContain('fill="currentColor"');
      expect(outline).not.toContain('fill="currentColor"');
    }
  });
});
