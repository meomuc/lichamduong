import { formatDate, isSunday } from "../shared/dates";
import type { CalendarDay } from "../shared/types";

/** Quy tắc hiển thị chung cho ô ngày (Tháng) và hàng ngày (Tuần). */
export function dayStyle(day: CalendarDay, isSelected: boolean, isToday: boolean) {
  const { lunar } = day;
  // Mùng 1 và rằm tô đỏ.
  const isMarked = lunar.day === 1 || lunar.day === 15;
  const isRed = isSunday(day.date) || day.holiday !== null;
  return {
    surface: isSelected ? "border-accent bg-accent" : `hover:bg-surface active:bg-line ${isToday ? "border-gold bg-surface" : "border-transparent"}`,
    solar: isSelected ? "text-on-accent" : isRed ? "text-red" : "text-ink",
    lunar: isSelected ? "text-on-accent" : isMarked ? "font-bold text-red" : "text-muted",
    dot: day.hasReminder ? (isSelected ? "bg-on-accent" : "bg-gold") : "bg-transparent",
    label: [
      formatDate(day.date),
      `âm lịch ${lunar.day} tháng ${lunar.month}${lunar.leap ? " nhuận" : ""}`,
      day.holiday,
      day.hasReminder ? "có nhắc nhở" : null,
    ]
      .filter(Boolean)
      .join(", "),
  };
}
