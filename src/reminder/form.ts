import type { Repeat, ReminderInput, ReminderItem } from "../shared/types";

export type Draft = {
  /** `null` khi đang thêm mới. */
  editing: ReminderItem | null;
  title: string;
  time: string;
  repeat: Repeat;
  note: string;
  /** Các mức báo, tính bằng phút trước giờ hẹn. */
  warnings: number[];
};

export const emptyDraft: Draft = { editing: null, title: "", time: "08:00", repeat: "none", note: "", warnings: [0] };

const MINUTES_PER_DAY = 1440;

const WARNINGS = [
  { value: 0, label: "Đúng giờ" },
  { value: 5, label: "5 phút" },
  { value: 10, label: "10 phút" },
  { value: 30, label: "30 phút" },
  { value: 60, label: "1 giờ" },
  { value: 1440, label: "1 ngày" },
  { value: 2880, label: "2 ngày" },
];

/** 5 phút là mức cũ: chỉ hiện ở nhắc nhở đang dùng nó. */
export function warningChoices(selected: number[], repeat: Repeat = "none") {
  return WARNINGS.filter((w) => (w.value !== 5 || selected.includes(5)) && (repeat !== "daily" || w.value < MINUTES_PER_DAY));
}

/** Các mức dùng được với kiểu lặp này: việc hằng ngày không báo trước cả ngày. */
export function warningsFor(repeat: Repeat, selected: number[]): number[] {
  if (repeat !== "daily") return selected;
  const kept = selected.filter((value) => value < MINUTES_PER_DAY);
  return kept.length ? kept : [0];
}

/** Bật hoặc tắt một mức; luôn còn ít nhất một mức. */
export function toggleWarning(selected: number[], value: number): number[] {
  const next = selected.includes(value) ? selected.filter((v) => v !== value) : [...selected, value].sort((a, b) => a - b);
  return next.length ? next : selected;
}

/** `null` khi chỉ báo đúng giờ, vì đó là mặc định. */
export function warningSummary(warnings: number[]): string | null {
  if (warnings.every((w) => w === 0)) return null;
  return WARNINGS.filter((w) => warnings.includes(w.value))
    .map((w) => w.label.toLowerCase())
    .join(", ");
}

export const REPEAT_LABELS: Record<Repeat, string> = {
  none: "Không lặp",
  daily: "Hằng ngày",
  weekly: "Hằng tuần",
  solarMonthly: "Hằng tháng (dương lịch)",
  lunarMonthly: "Hằng tháng (âm lịch)",
  solarYearly: "Hằng năm (dương lịch)",
  lunarYearly: "Hằng năm (âm lịch)",
};

export type Cycle = "none" | "daily" | "weekly" | "monthly" | "yearly";
export type CalendarKind = "solar" | "lunar";

export const CYCLES: { value: Cycle; label: string; short: string }[] = [
  { value: "none", label: "Không lặp", short: "" },
  { value: "daily", label: "Hằng ngày", short: "ngày" },
  { value: "weekly", label: "Hằng tuần", short: "tuần" },
  { value: "monthly", label: "Hằng tháng", short: "tháng" },
  { value: "yearly", label: "Hằng năm", short: "năm" },
];

/** Chỉ tháng và năm khác nhau giữa lịch dương và lịch âm. */
const BY_CALENDAR = {
  monthly: { solar: "solarMonthly", lunar: "lunarMonthly" },
  yearly: { solar: "solarYearly", lunar: "lunarYearly" },
} as const;

export const hasCalendarChoice = (cycle: Cycle): cycle is keyof typeof BY_CALENDAR => cycle in BY_CALENDAR;

export function repeatOf(cycle: Cycle, calendar: CalendarKind): Repeat {
  return hasCalendarChoice(cycle) ? BY_CALENDAR[cycle][calendar] : cycle;
}

export function repeatParts(repeat: Repeat): [Cycle, CalendarKind] {
  if (repeat === "none" || repeat === "daily" || repeat === "weekly") return [repeat, "solar"];
  const calendar: CalendarKind = repeat.startsWith("lunar") ? "lunar" : "solar";
  return [repeat.endsWith("Monthly") ? "monthly" : "yearly", calendar];
}

/** Khoảng cách tới một ngày sau hôm nay, cả hai dạng `YYYY-MM-DD`. */
export function dueLabel(today: string, date: string): string {
  const days = Math.round((Date.parse(date) - Date.parse(today)) / 86_400_000);
  return days === 1 ? "Ngày mai" : `Còn ${days} ngày`;
}

/** Nhận "9:5", "930", "7"... và trả `HH:MM`, hoặc `null` nếu không hợp lệ. */
export function normalizeTime(text: string): string | null {
  const match = /^(\d{1,2})(?::(\d{1,2}))?$/.exec(text.trim()) ?? /^(\d{1,2})(\d{2})$/.exec(text.trim());
  if (!match) return null;
  const hour = Number(match[1]);
  const minute = Number(match[2] ?? 0);
  if (hour > 23 || minute > 59) return null;
  return `${String(hour).padStart(2, "0")}:${String(minute).padStart(2, "0")}`;
}

export function validateDraft(draft: Draft): string | null {
  if (!draft.title.trim()) return "Hãy nhập tiêu đề sự kiện";
  if (!normalizeTime(draft.time)) return "Giờ nhắc phải có dạng HH:MM (00:00 - 23:59)";
  return null;
}

export function draftFor(item: ReminderItem): Draft {
  return { editing: item, title: item.title, time: item.time, repeat: item.repeat, note: item.note, warnings: item.warnings };
}

/** Đổi ngày thì bỏ chế độ sửa; nội dung đang gõ cho mục mới được giữ. */
export function draftAfterDateChange(draft: Draft): Draft {
  return draft.editing ? emptyDraft : draft;
}

/** Giữ ngày đầu của chuỗi; đổi kiểu lặp thì tính lại từ lần đang sửa, để mục không rơi vào quá khứ. */
function anchorOf(item: ReminderItem, repeat: Repeat): string {
  return repeat === item.repeat ? item.date : item.occurs;
}

export function toInput(draft: Draft, selectedDate: string): ReminderInput {
  return {
    title: draft.title.trim(),
    date: draft.editing ? anchorOf(draft.editing, draft.repeat) : selectedDate,
    time: normalizeTime(draft.time) ?? draft.time,
    repeat: draft.repeat,
    note: draft.note.trim(),
    warnings: warningsFor(draft.repeat, draft.warnings),
  };
}
