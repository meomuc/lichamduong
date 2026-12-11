import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import type { UpcomingObservance } from "../shared/types";
import { ObservanceList, ReminderTabs, stepTab, tabsFor } from "./Observances";

const both = { traditional: { sheet: true, list: true }, modern: { sheet: true, list: true } };

const item = (id: string, group: UpcomingObservance["group"], date: string, dayOff = false): UpcomingObservance => ({
  id,
  group,
  date,
  lunar: { day: 15, month: 1, year: 2027, leap: false },
  short: `Ngắn ${id}`,
  name: `Tên ${id}`,
  description: "Mô tả",
  dayOff,
});

describe("reminder tabs", () => {
  it("adds a tab for each group put in the reminder list", () => {
    expect(tabsFor(both).map((tab) => tab.label)).toEqual(["Cá nhân", "Truyền thống", "Kỷ niệm"]);
    expect(tabsFor({ ...both, traditional: { sheet: true, list: false } }).map((tab) => tab.id)).toEqual(["personal", "modern"]);
    expect(tabsFor(null).map((tab) => tab.id)).toEqual(["personal"]);
  });

  it("moves with the arrow, Home and End keys and wraps around", () => {
    const tabs = tabsFor(both);
    expect(stepTab(tabs, "personal", "ArrowRight")).toBe("traditional");
    expect(stepTab(tabs, "personal", "ArrowLeft")).toBe("modern");
    expect(stepTab(tabs, "traditional", "End")).toBe("modern");
    expect(stepTab(tabs, "modern", "Home")).toBe("personal");
    expect(stepTab(tabs, "modern", "a")).toBeNull();
  });

  it("marks the open tab and keeps only it in the Tab order", () => {
    const markup = renderToStaticMarkup(<ReminderTabs tabs={tabsFor(both)} current="modern" onSelect={() => {}} />);
    expect(markup).toContain('role="tablist"');
    expect(markup.match(/aria-selected="true"/g)).toHaveLength(1);
    expect(markup.match(/tabindex="-1"/g)).toHaveLength(2);
  });

  it("lists the days with their lunar date, the wait and the day off", () => {
    const items = [item("a", "modern", "2026-12-22"), item("b", "modern", "2027-01-01", true)];
    const markup = renderToStaticMarkup(<ObservanceList items={items} today="2026-12-11" onSelect={() => {}} />);
    expect(markup).toContain("22/12");
    expect(markup).toContain("âm 15/1");
    expect(markup).toContain("Còn 11 ngày");
    expect(markup.match(/Nghỉ lễ/g)).toHaveLength(1);
  });

  it("shows the nearest six and folds the rest behind a button", () => {
    const items = Array.from({ length: 11 }, (_, i) => item(`n${i}`, "traditional", "2027-01-01"));
    const markup = renderToStaticMarkup(<ObservanceList items={items} today="2026-12-11" onSelect={() => {}} />);
    expect(markup.match(/<li/g)).toHaveLength(6);
    expect(markup).toContain("Xem thêm 5 ngày");
  });

  it("says today instead of a countdown on the day itself", () => {
    const markup = renderToStaticMarkup(<ObservanceList items={[item("a", "modern", "2026-12-11")]} today="2026-12-11" onSelect={() => {}} />);
    expect(markup).toContain("Hôm nay");
  });
});
