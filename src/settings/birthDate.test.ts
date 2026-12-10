import { describe, expect, it } from "vitest";
import { isBirthDate } from "./birthDate";

const TODAY = "2026-12-11";

describe("birth date typed in settings", () => {
  it("accepts a finished date up to today", () => {
    expect(["1900-01-01", "1985-06-15", TODAY].map((v) => isBirthDate(v, TODAY))).toEqual([true, true, true]);
  });

  it("ignores half-typed years, the future and an empty box", () => {
    expect(["", "0001-06-15", "0198-06-15", "2026-12-12"].map((v) => isBirthDate(v, TODAY))).toEqual([false, false, false, false]);
  });
});
