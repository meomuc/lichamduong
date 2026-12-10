import type { GoodDay } from "../shared/goodDays";

export type ClashDay = { date: string; canChi: string };

/** Kết quả `get_age_days`: một tháng đã lọc theo ngày sinh trong cài đặt. */
export type AgeMonth = {
  year: number;
  month: number;
  birthLunar: string;
  birthCanChi: string;
  clashDays: ClashDay[];
  clashMonths: string;
  clashYears: string;
  days: GoodDay[];
};

export type AgeEntry = { data?: AgeMonth; error?: string };

export const ageKey = (birth: string, month: string): string => `${birth}|${month}`;

/** `birth`: `undefined` là chưa đọc xong cài đặt, `null` là chưa nhập. */
export function ageStatus(birth: string | null | undefined, entry: AgeEntry | undefined): "unset" | "loading" | "error" | "ready" {
  if (birth === null) return "unset";
  if (entry?.data) return "ready";
  return entry?.error ? "error" : "loading";
}
