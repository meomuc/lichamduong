/** Ngày dạng `YYYY-MM-DD`, tính bằng UTC để không lệch múi giờ. */
export type IsoDate = string;
export type ViewMode = "week" | "month" | "year";

export const MIN_DATE: IsoDate = "1900-01-01";
export const MAX_DATE: IsoDate = "2199-12-31";

export const WEEKDAY_SHORT = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];
const WEEKDAYS = ["Chủ Nhật", "Thứ Hai", "Thứ Ba", "Thứ Tư", "Thứ Năm", "Thứ Sáu", "Thứ Bảy"];

export function parts(iso: IsoDate): { year: number; month: number; day: number } {
  const [year, month, day] = iso.split("-").map(Number);
  return { year, month, day };
}

/** `month` tính từ 1; giá trị tràn được chuẩn hóa. */
export function isoOf(year: number, month: number, day: number): IsoDate {
  return new Date(Date.UTC(year, month - 1, day)).toISOString().slice(0, 10);
}

export function clampDate(iso: IsoDate): IsoDate {
  if (iso < MIN_DATE) return MIN_DATE;
  return iso > MAX_DATE ? MAX_DATE : iso;
}

export function addDays(iso: IsoDate, days: number): IsoDate {
  const { year, month, day } = parts(iso);
  return isoOf(year, month, day + days);
}

export function addMonths(iso: IsoDate, months: number): IsoDate {
  const { year, month, day } = parts(iso);
  const lastDay = new Date(Date.UTC(year, month - 1 + months + 1, 0)).getUTCDate();
  return isoOf(year, month + months, Math.min(day, lastDay));
}

/** 0 = Chủ Nhật. */
export function weekdayIndex(iso: IsoDate): number {
  const { year, month, day } = parts(iso);
  return new Date(Date.UTC(year, month - 1, day)).getUTCDay();
}

export const weekdayName = (iso: IsoDate): string => WEEKDAYS[weekdayIndex(iso)];
export const isSunday = (iso: IsoDate): boolean => weekdayIndex(iso) === 0;

const mondayOf = (iso: IsoDate): IsoDate => addDays(iso, -((weekdayIndex(iso) + 6) % 7));

const daysFrom = (start: IsoDate, count: number): IsoDate[] => Array.from({ length: count }, (_, i) => addDays(start, i));

export const weekDays = (iso: IsoDate): IsoDate[] => daysFrom(mondayOf(iso), 7);

export function monthGrid(iso: IsoDate): IsoDate[] {
  const { year, month } = parts(iso);
  return daysFrom(mondayOf(isoOf(year, month, 1)), 42);
}

export function shiftView(mode: ViewMode, iso: IsoDate, step: number): IsoDate {
  const next = mode === "week" ? addDays(iso, 7 * step) : addMonths(iso, mode === "month" ? step : 12 * step);
  if (next < MIN_DATE) return MIN_DATE;
  // Năm 2200 trở đi vượt khoảng hỗ trợ.
  return next > MAX_DATE || next.length > 10 ? MAX_DATE : next;
}

export function formatDate(iso: IsoDate): string {
  const { year, month, day } = parts(iso);
  return `${String(day).padStart(2, "0")}/${String(month).padStart(2, "0")}/${year}`;
}
