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

const WARNINGS = [
  { value: 0, label: "Đúng giờ" },
  { value: 5, label: "5 phút" },
  { value: 10, label: "10 phút" },
  { value: 30, label: "30 phút" },
  { value: 60, label: "1 giờ" },
  { value: 1440, label: "1 ngày" },
  { value: 2880, label: "2 ngày" },
];

/** 5 phút là mức cũ: chỉ hiện ở lịch hẹn đang dùng nó. */
export function warningChoices(selected: number[]) {
  return WARNINGS.filter((w) => w.value !== 5 || selected.includes(5));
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
  solarYearly: "Hàng năm (dương lịch)",
  lunarYearly: "Hàng năm (âm lịch)",
};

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

export function toInput(draft: Draft, selectedDate: string): ReminderInput {
  return {
    title: draft.title.trim(),
    date: draft.editing?.date ?? selectedDate,
    time: normalizeTime(draft.time) ?? draft.time,
    repeat: draft.repeat,
    note: draft.note.trim(),
    warnings: draft.warnings,
  };
}
