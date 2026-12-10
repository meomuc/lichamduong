import { parts } from "../shared/dates";
import type { CalendarDay } from "../shared/types";
import { dayStyle } from "./dayStyle";

type Props = {
  day: CalendarDay;
  isSelected: boolean;
  isToday: boolean;
  isOutside: boolean;
  onSelect: (date: string) => void;
};

export function DayCell({ day, isSelected, isToday, isOutside, onSelect }: Props) {
  const { lunar } = day;
  const style = dayStyle(day, isSelected, isToday);
  const lunarText = lunar.day === 1 ? `${lunar.day}/${lunar.month}${lunar.leap ? "N" : ""}` : String(lunar.day);
  // Ngày thuộc tháng khác: nhạt và không đậm.
  const solar = isOutside && !isSelected ? "font-normal text-muted" : `font-bold ${style.solar}`;

  return (
    <button
      type="button"
      className={`flex min-h-0 flex-col items-center justify-center rounded-md border ${style.surface}`}
      aria-label={style.label}
      aria-pressed={isSelected}
      aria-current={isToday ? "date" : undefined}
      title={day.holiday ?? undefined}
      onClick={() => onSelect(day.date)}
    >
      <span className={`font-serif text-day ${solar}`}>{parts(day.date).day}</span>
      <span className={`text-meta leading-3 ${style.lunar}`}>{lunarText}</span>
      <span className={`size-1 rounded-full ${style.dot}`} aria-hidden />
    </button>
  );
}
