export type GoodDay = { date: string; rating: string; lunar: string; canChi: string; duty: string; kind: string; goodStars: string; badStars: string };

export type Tier = "top" | "good";
export type MonthStore = Record<string, { days?: GoodDay[]; error?: string; pending?: boolean }>;

const TOP = ["Hoàn hảo", "Gần như hoàn hảo", "Tuyệt vời"];

export const tierOf = (rating: string): Tier => (TOP.includes(rating) ? "top" : "good");

/** `YYYY-MM` của một ngày. */
export const monthKey = (date: string): string => date.slice(0, 7);

export const monthsOf = (dates: string[]): string[] => [...new Set(dates.map(monthKey))];

export function indexByDate(store: MonthStore, months: string[]): Map<string, GoodDay> {
  return new Map(months.flatMap((month) => store[month]?.days ?? []).map((day) => [day.date, day]));
}

/** Còn lệnh đang chạy, kể cả khi vẫn hiện dữ liệu cũ. */
export const isPending = (store: MonthStore, months: string[]): boolean => months.some((month) => store[month]?.pending);

export function statusOf(store: MonthStore, months: string[]): { state: "loading" | "error" | "ready"; error: string } {
  if (months.some((month) => !store[month]?.days && !store[month]?.error)) return { state: "loading", error: "" };
  const error = months.map((month) => store[month]?.error).find(Boolean);
  return error ? { state: "error", error } : { state: "ready", error: "" };
}
