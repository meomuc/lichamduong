import { describe, expect, test } from "vitest";
import { addDays, addMonths, isSunday, monthGrid, parts, shiftView, weekDays, weekdayName } from "./dates";

describe("dates", () => {
  test("adds days across month and year boundaries", () => {
    expect(addDays("2026-12-31", 1)).toBe("2027-01-01");
    expect(addDays("2024-03-01", -1)).toBe("2024-02-29");
  });

  test("clamps the day when moving to a shorter month", () => {
    expect(addMonths("2027-01-31", 1)).toBe("2027-02-28");
    expect(addMonths("2027-01-15", -1)).toBe("2026-12-15");
  });

  test("builds a Monday-first six week month grid", () => {
    const grid = monthGrid("2026-12-10");
    expect(grid).toHaveLength(42);
    expect(grid[0]).toBe("2026-11-30");
    expect(grid[41]).toBe("2027-01-10");
  });

  test("builds the week containing a Sunday starting on the previous Monday", () => {
    expect(weekDays("2026-12-13")[0]).toBe("2026-12-07");
    expect(weekDays("2026-12-13")[6]).toBe("2026-12-13");
  });

  test("names weekdays in Vietnamese", () => {
    expect(weekdayName("2026-12-10")).toBe("Thứ Năm");
    expect(isSunday("2026-12-13")).toBe(true);
    expect(parts("2026-12-10")).toEqual({ year: 2026, month: 12, day: 10 });
  });

  test("navigates by view mode and stays inside the supported years", () => {
    expect(shiftView("week", "2026-12-10", 1)).toBe("2026-12-17");
    expect(shiftView("month", "2026-12-10", -1)).toBe("2026-11-10");
    expect(shiftView("year", "2026-12-10", 1)).toBe("2027-12-10");
    expect(shiftView("year", "2199-06-01", 1)).toBe("2199-12-31");
    expect(shiftView("month", "1900-01-05", -1)).toBe("1900-01-01");
  });
});
