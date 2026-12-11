import { describe, expect, test } from "vitest";
import type { Repeat, ReminderItem } from "../shared/types";
import { draftAfterDateChange, draftFor, dueLabel, emptyDraft, normalizeTime, toInput, toggleWarning, validateDraft, warningChoices, warningSummary, repeatOf, repeatParts, warningsFor } from "./form";

const saved: ReminderItem = {
  id: "a",
  title: "Giỗ ông",
  date: "2025-04-07",
  time: "08:00",
  repeat: "lunarYearly",
  note: "",
  done: false,
  warnings: [10, 1440],
  occurs: "2026-04-26",
};

describe("reminder form", () => {
  test("normalizes loosely typed times to HH:MM", () => {
    expect(normalizeTime("9:5")).toBe("09:05");
    expect(normalizeTime("930")).toBe("09:30");
    expect(normalizeTime("2359")).toBe("23:59");
    expect(normalizeTime("7")).toBe("07:00");
    expect(normalizeTime("24:00")).toBeNull();
    expect(normalizeTime("sáng")).toBeNull();
  });

  test("requires a title and a valid time", () => {
    expect(validateDraft({ ...emptyDraft, title: "  " })).toMatch("tiêu đề");
    expect(validateDraft({ ...emptyDraft, title: "Họp", time: "99" })).toMatch("HH:MM");
    expect(validateDraft({ ...emptyDraft, title: "Họp" })).toBeNull();
  });

  test("a new reminder is anchored to the selected date", () => {
    expect(toInput({ ...emptyDraft, title: " Họp " }, "2026-12-10").date).toBe("2026-12-10");
  });

  test("changing the date cancels an edit but keeps a half-typed new reminder", () => {
    expect(draftAfterDateChange(draftFor(saved))).toEqual(emptyDraft);
    const typing = { ...emptyDraft, title: "Đang gõ" };
    expect(draftAfterDateChange(typing)).toEqual(typing);
  });

  test("keeps the early warnings through an edit", () => {
    expect(toInput(draftFor(saved), "2027-04-16").warnings).toEqual([10, 1440]);
    expect(toInput({ ...emptyDraft, title: "Họp" }, "2026-12-10").warnings).toEqual([0]);
  });

  test("picks several warning levels but never none", () => {
    expect(toggleWarning([0], 1440)).toEqual([0, 1440]);
    expect(toggleWarning([0, 1440], 30)).toEqual([0, 30, 1440]);
    expect(toggleWarning([0, 30], 0)).toEqual([30]);
    expect(toggleWarning([30], 30)).toEqual([30]);
  });

  test("offers five minutes only to appointments that already use it", () => {
    expect(warningChoices([0]).map((c) => c.value)).toEqual([0, 10, 30, 60, 1440, 2880]);
    expect(warningChoices([5]).map((c) => c.value)).toEqual([0, 5, 10, 30, 60, 1440, 2880]);
  });

  test("summarises the warnings unless it is only on time", () => {
    expect(warningSummary([0])).toBeNull();
    expect(warningSummary([30])).toBe("30 phút");
    expect(warningSummary([0, 60, 2880])).toBe("đúng giờ, 1 giờ, 2 ngày");
  });

  test("editing keeps the original anchor date of a repeating reminder", () => {
    expect(toInput(draftFor(saved), "2027-04-16").date).toBe("2025-04-07");
  });
});

describe("upcoming appointments", () => {
  test("says how far away a date is, across month and year ends", () => {
    expect(dueLabel("2026-12-10", "2026-12-11")).toBe("Ngày mai");
    expect(dueLabel("2026-12-30", "2027-01-02")).toBe("Còn 3 ngày");
    expect(dueLabel("2026-12-10", "2027-12-10")).toBe("Còn 365 ngày");
  });
});

describe("repeat choice", () => {
  test("splits a stored repeat into how often and which calendar", () => {
    expect(["none", "daily", "weekly", "solarMonthly", "lunarMonthly", "solarYearly", "lunarYearly"].map((r) => repeatParts(r as Repeat))).toEqual([
      ["none", "solar"],
      ["daily", "solar"],
      ["weekly", "solar"],
      ["monthly", "solar"],
      ["monthly", "lunar"],
      ["yearly", "solar"],
      ["yearly", "lunar"],
    ]);
  });

  test("only months and years follow the lunar calendar", () => {
    expect(repeatOf("monthly", "lunar")).toBe("lunarMonthly");
    expect(repeatOf("yearly", "solar")).toBe("solarYearly");
    expect(repeatOf("daily", "lunar")).toBe("daily");
    expect(repeatOf("weekly", "lunar")).toBe("weekly");
    expect(repeatOf("none", "lunar")).toBe("none");
  });

  test("a daily reminder drops the warnings measured in days", () => {
    expect(warningChoices([0], "daily").map((w) => w.value)).toEqual([0, 10, 30, 60]);
    expect(warningsFor("daily", [0, 60, 1440])).toEqual([0, 60]);
    expect(warningsFor("daily", [2880])).toEqual([0]);
    expect(warningsFor("weekly", [2880])).toEqual([2880]);
    expect(toInput({ ...emptyDraft, title: "Thuốc", repeat: "daily", warnings: [1440] }, "2026-12-11").warnings).toEqual([0]);
  });
});

describe("editing a repeating reminder", () => {
  const daily: ReminderItem = { ...saved, repeat: "daily", date: "2026-12-01", occurs: "2026-12-11", warnings: [0] };

  test("changing how it repeats starts from the day being edited", () => {
    expect(toInput({ ...draftFor(daily), repeat: "none" }, "2026-12-20").date).toBe("2026-12-11");
    expect(toInput({ ...draftFor(daily), repeat: "weekly" }, "2026-12-20").date).toBe("2026-12-11");
  });

  test("other edits keep the first day of the series", () => {
    expect(toInput({ ...draftFor(daily), title: "Đổi tên" }, "2026-12-20").date).toBe("2026-12-01");
  });
});
