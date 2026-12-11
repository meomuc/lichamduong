import { describe, expect, it } from "vitest";
import type { DayInfo } from "../shared/types";
import { blocText, hanDay } from "./bloc";

/** Đúng ngày trên tờ lịch mẫu. */
const sample: DayInfo = {
  date: "2004-08-08",
  lunar: { day: 23, month: 6, year: 2004, leap: false },
  lunarMonthDays: 30,
  dayCanChi: "Kỷ Mùi",
  monthCanChi: "Tân Mùi",
  yearCanChi: "Giáp Thân",
  solarTerm: "Lập Thu",
  startsSolarTerm: false,
  luckyHours: [],
  holiday: null,
  observances: [],
};

describe("old calendar block", () => {
  it("prints the Vietnamese side like the sample page", () => {
    const text = blocText(sample);
    expect([text.solarMonth, text.englishMonth, text.weekday, text.englishWeekday]).toEqual(["Tháng Tám", "August", "Chủ Nhật", "Sunday"]);
    expect([text.lunarMonth, text.hour, text.animal]).toEqual(["Tháng Sáu (đủ)", "Giáp Tý", { name: "Dê", han: "羊" }]);
  });

  it("prints the Chinese side like the sample page", () => {
    const { han } = blocText(sample);
    expect(han).toEqual({ yearMonth: "甲申年六月大", month: "辛未月", day: "廿三", dayHour: "己未日甲子時", term: "立秋", weekday: "星期日" });
  });

  it("names short, leap and year-end months", () => {
    const text = blocText({ ...sample, date: "2026-12-10", lunar: { day: 2, month: 11, year: 2026, leap: false }, lunarMonthDays: 29 });
    expect(text.lunarMonth).toBe("Tháng Một (thiếu)");
    expect(blocText({ ...sample, lunar: { ...sample.lunar, month: 12 } }).lunarMonth).toBe("Tháng Chạp (đủ)");
    expect(blocText({ ...sample, lunar: { ...sample.lunar, leap: true } }).lunarMonth).toBe("Tháng Sáu nhuận (đủ)");
  });

  it("writes lunar days the traditional way", () => {
    expect([1, 10, 15, 20, 21, 30].map(hanDay)).toEqual(["初一", "初十", "十五", "二十", "廿一", "三十"]);
  });
});
