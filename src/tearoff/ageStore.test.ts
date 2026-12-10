import { describe, expect, it } from "vitest";
import { ageKey, ageStatus, type AgeMonth } from "./ageStore";

const data = { year: 2026, month: 12 } as AgeMonth;

describe("age-based day section", () => {
  it("asks for a birth date only once it is known to be missing", () => {
    expect([ageStatus(undefined, undefined), ageStatus(null, undefined)]).toEqual(["loading", "unset"]);
  });

  it("shows loading, error or the result", () => {
    const birth = "1985-06-15";
    expect([ageStatus(birth, undefined), ageStatus(birth, { error: "mất mạng" }), ageStatus(birth, { data })]).toEqual(["loading", "error", "ready"]);
  });

  it("keeps results of different people and months apart", () => {
    expect(new Set([ageKey("1985-06-15", "2026-12"), ageKey("1985-06-16", "2026-12"), ageKey("1985-06-15", "2027-01")]).size).toBe(3);
  });
});
