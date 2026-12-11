import { describe, expect, it } from "vitest";
import { zodiac } from "./yinyang";

describe("zodiac of the day", () => {
  it.each([
    ["Kỷ Mùi", 7, 1],
    ["Giáp Tý", 0, 6],
    ["Quý Hợi", 11, 5],
    ["Bính Ngọ", 6, 0],
  ])("reads the branch of %s and the one it clashes with", (canChi, day, clash) => {
    expect(zodiac(canChi)).toEqual({ day, clash });
  });

  it("highlights nothing for a name it does not know", () => {
    expect(zodiac("")).toBeNull();
  });
});
