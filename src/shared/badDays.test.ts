import { describe, expect, it } from "vitest";
import { badDayOf } from "./badDays";

const days = Array.from({ length: 30 }, (_, i) => i + 1);

describe("folk unlucky days", () => {
  it("knows the Tam Nương days", () => {
    expect(days.filter((day) => badDayOf(day) === "Tam Nương")).toEqual([3, 7, 13, 18, 22, 27]);
  });

  it("knows the Nguyệt Kỵ days", () => {
    expect(days.filter((day) => badDayOf(day) === "Nguyệt Kỵ")).toEqual([5, 14, 23]);
  });

  it("leaves every other day unmarked", () => {
    expect(days.filter((day) => badDayOf(day) === null)).toHaveLength(21);
  });
});
