import { describe, expect, test } from "vitest";
import type { ReminderItem } from "../shared/types";
import { draftAfterDateChange, draftFor, dueLabel, emptyDraft, normalizeTime, toInput, validateDraft } from "./form";

const saved: ReminderItem = {
  id: "a",
  title: "Giỗ ông",
  date: "2025-04-07",
  time: "08:00",
  repeat: "lunarYearly",
  note: "",
  done: false,
  remindBefore: 10,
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

  test("keeps the early warning through an edit", () => {
    expect(toInput(draftFor(saved), "2027-04-16").remindBefore).toBe(10);
    expect(toInput({ ...emptyDraft, title: "Họp" }, "2026-12-10").remindBefore).toBe(0);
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
