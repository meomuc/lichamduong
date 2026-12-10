import { describe, expect, it } from "vitest";
import { formatBirthDate, parseBirthDate } from "./birthDate";

const TODAY = "2026-12-11";
const parse = (text: string) => parseBirthDate(text, TODAY);

describe("birth date typed in settings", () => {
  it("reads day/month/year the Vietnamese way", () => {
    expect([parse("15/06/1985"), parse(" 5/6/1985 "), parse("1/1/1900"), parse("11/12/2026")]).toEqual(["1985-06-15", "1985-06-05", "1900-01-01", TODAY]);
  });

  it("ignores half-typed, impossible, too old and future dates", () => {
    expect(["", "15/06/198", "30/02/1985", "06/15/1985", "31/12/1899", "12/12/2026"].map(parse)).toEqual([null, null, null, null, null, null]);
  });

  it("shows the saved date in the same order", () => {
    expect([formatBirthDate("1985-06-05"), formatBirthDate(null)]).toEqual(["05/06/1985", ""]);
  });
});
