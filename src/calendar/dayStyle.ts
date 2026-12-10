import { badDayOf } from "../shared/badDays";
import { formatDate, isSunday } from "../shared/dates";
import type { CalendarDay } from "../shared/types";

/** Quy tắc hiển thị chung cho ô ngày (Tháng) và hàng ngày (Tuần). */
export function dayStyle(day: CalendarDay, isSelected: boolean, isToday: boolean) {
  const { lunar } = day;
  // Mùng 1 và rằm tô đỏ.
  const isMarked = lunar.day === 1 || lunar.day === 15;
  const isRed = isSunday(day.date) || day.holiday !== null;
  const bad = badDayOf(lunar.day);
  // Ngày chọn và hôm nay chỉ có viền, không tô nền.
  return {
    /** Viền hàng ngày ở chế độ Tuần. */
    row: isSelected ? "border-accent" : isToday ? "border-dashed border-gold" : "border-transparent hover:border-edge active:border-accent",
    /** Vòng tròn của ô ngày ở chế độ Tháng; hôm nay vẽ nét đứt để khác ngày chọn. */
    ring: isSelected ? "text-accent" : isToday ? "text-gold" : "text-transparent group-hover:text-edge group-active:text-accent",
    solar: isRed ? "text-red" : "text-ink",
    lunar: isMarked ? "font-bold text-red" : "text-muted",
    dot: day.hasReminder ? "bg-gold" : "bg-transparent",
    label: [
      formatDate(day.date),
      `âm lịch ${lunar.day} tháng ${lunar.month}${lunar.leap ? " nhuận" : ""}`,
      day.holiday,
      bad && `ngày ${bad}`,
      day.hasReminder ? "có nhắc nhở" : null,
    ]
      .filter(Boolean)
      .join(", "),
  };
}
