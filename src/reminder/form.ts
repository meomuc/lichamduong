import type { Repeat, ReminderInput, ReminderItem } from "../shared/types";

export type Draft = {
  /** `null` khi đang thêm mới. */
  editing: ReminderItem | null;
  title: string;
  time: string;
  repeat: Repeat;
  note: string;
  remindBefore: number;
};

export const emptyDraft: Draft = { editing: null, title: "", time: "08:00", repeat: "none", note: "", remindBefore: 0 };

export const WARNING_OPTIONS = [
  { value: 0, label: "Đúng giờ" },
  { value: 5, label: "Trước 5 phút" },
  { value: 10, label: "Trước 10 phút" },
  { value: 30, label: "Trước 30 phút" },
  { value: 60, label: "Trước 1 giờ" },
];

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
  return { editing: item, title: item.title, time: item.time, repeat: item.repeat, note: item.note, remindBefore: item.remindBefore };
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
    remindBefore: draft.remindBefore,
  };
}
