import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import type { Observance } from "../shared/types";
import { DayObservances, onSheet } from "./DayObservances";

const day = (id: string, group: Observance["group"], dayOff: boolean): Observance => ({ id, group, short: `Ngắn ${id}`, name: `Tên đầy đủ ${id}`, description: `Mô tả ${id}`, dayOff });

describe("observances on the tear-off sheet", () => {
  it("takes no room on an ordinary day", () => {
    expect(renderToStaticMarkup(<DayObservances items={[]} />)).toBe("");
  });

  it("shows the short name and says in words which one is a day off", () => {
    const markup = renderToStaticMarkup(<DayObservances items={[day("a", "modern", true), day("b", "traditional", false)]} />);
    expect(markup).toContain("Ngắn a");
    expect(markup).toContain("Ngắn b");
    expect(markup.match(/Nghỉ lễ/g)).toHaveLength(1);
    // Tên đầy đủ nằm ở chú giải khi rê chuột.
    expect(markup).toContain('title="Tên đầy đủ a. Mô tả a"');
  });

  it("keeps to two lines and counts the rest", () => {
    const markup = renderToStaticMarkup(<DayObservances items={["a", "b", "c"].map((id) => day(id, "modern", false))} />);
    expect(markup.match(/<li/g)).toHaveLength(2);
    expect(markup).toContain("+1");
    expect(markup).not.toContain("Ngắn c<");
  });

  it("hides a group that is switched off for the sheet", () => {
    const items = [day("a", "modern", false), day("b", "traditional", false)];
    const shown = { traditional: { sheet: true, list: false }, modern: { sheet: false, list: true } };
    expect(onSheet(items, shown).map((item) => item.id)).toEqual(["b"]);
    // Chưa đọc được cài đặt thì chưa hiện gì, tránh nháy.
    expect(onSheet(items, null)).toEqual([]);
  });
});
