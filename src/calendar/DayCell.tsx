import { formatDate, isSunday, parts } from "../shared/dates";
import type { CalendarDay } from "../shared/types";

type Props = {
  day: CalendarDay;
  isSelected: boolean;
  isToday: boolean;
  isOutside?: boolean;
  showLunarMonth?: boolean;
  onSelect: (date: string) => void;
};

export function DayCell({ day, isSelected, isToday, isOutside = false, showLunarMonth = false, onSelect }: Props) {
  const { lunar } = day;
  // Mùng 1 và rằm tô đỏ.
  const isMarked = lunar.day === 1 || lunar.day === 15;
  const isRed = isSunday(day.date) || day.holiday !== null;
  const lunarText = showLunarMonth || lunar.day === 1 ? `${lunar.day}/${lunar.month}${lunar.leap ? "N" : ""}` : String(lunar.day);

  const label = [
    formatDate(day.date),
    `âm lịch ${lunar.day} tháng ${lunar.month}${lunar.leap ? " nhuận" : ""}`,
    day.holiday,
    day.hasReminder ? "có nhắc nhở" : null,
  ]
    .filter(Boolean)
    .join(", ");

  const solarColor = isSelected ? "text-white" : isOutside ? "text-muted" : isRed ? "text-red" : "text-ink";
  const lunarColor = isSelected ? "text-white" : isMarked ? "font-bold text-red" : "text-muted";

  return (
    <button
      type="button"
      className={`relative flex min-h-0 flex-col items-center justify-center rounded-lg border transition-colors duration-150 ${
        isSelected ? "border-navy bg-navy" : `hover:bg-surface ${isToday ? "border-gold bg-surface" : "border-transparent"}`
      }`}
      aria-label={label}
      aria-pressed={isSelected}
      aria-current={isToday ? "date" : undefined}
      title={day.holiday ?? undefined}
      onClick={() => onSelect(day.date)}
    >
      <span className={`font-serif text-[17px] leading-5 font-bold ${solarColor} ${isOutside && !isSelected ? "font-normal" : ""}`}>{parts(day.date).day}</span>
      <span className={`text-[11px] leading-3 ${lunarColor}`}>{lunarText}</span>
      <span className={`mt-0.5 size-1.5 rounded-full ${day.hasReminder ? (isSelected ? "bg-white" : "bg-gold") : "bg-transparent"}`} aria-hidden />
    </button>
  );
}
