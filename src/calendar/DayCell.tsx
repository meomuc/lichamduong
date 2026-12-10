import { parts } from "../shared/dates";
import { GoodMark } from "../shared/GoodMark";
import { occasionOf } from "../shared/occasion";
import type { CalendarDay } from "../shared/types";
import { dayStyle } from "./dayStyle";

type Props = {
  day: CalendarDay;
  isSelected: boolean;
  isToday: boolean;
  isOutside: boolean;
  /** Hạng ngày tốt theo xemngay.com. */
  rating?: string;
  onSelect: (date: string) => void;
};

export function DayCell({ day, isSelected, isToday, isOutside, rating, onSelect }: Props) {
  const { lunar } = day;
  const style = dayStyle(day, isSelected, isToday);
  const occasion = occasionOf(lunar.day, day.termStart);
  const term = day.termStart && `Tiết ${day.termStart}`;
  const lunarText = lunar.day === 1 ? `${lunar.day}/${lunar.month}${lunar.leap ? "N" : ""}` : String(lunar.day);
  // Ngày thuộc tháng khác: nhạt và không đậm.
  const solar = isOutside && !isSelected ? "font-normal text-muted" : `font-bold ${style.solar}`;

  return (
    <button
      type="button"
      className={`relative flex min-h-0 auto-height:min-h-[calc(44px*var(--font-scale,1))] flex-col items-center justify-center rounded-md border ${style.surface}`}
      aria-label={[style.label, term, rating].filter(Boolean).join(", ")}
      aria-pressed={isSelected}
      aria-current={isToday ? "date" : undefined}
      title={[day.holiday, term, rating].filter(Boolean).join(" · ") || undefined}
      onClick={() => onSelect(day.date)}
    >
      {rating && <GoodMark rating={rating} size={9} className={`absolute top-0.5 right-0.5 ${isSelected ? "text-on-accent" : "text-gold"}`} />}
      <span className={`font-serif text-day ${solar}`}>{parts(day.date).day}</span>
      <span className={`text-meta leading-3 ${style.lunar} ${occasion && !isOutside ? "occasion" : ""}`}>{lunarText}</span>
      <span className={`size-1 rounded-full ${style.dot}`} aria-hidden />
    </button>
  );
}
