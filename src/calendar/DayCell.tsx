import { X } from "lucide-react";
import { badDayOf } from "../shared/badDays";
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
  // Chỉ đánh dấu ngày thuộc tháng đang xem.
  const bad = isOutside ? null : badDayOf(lunar.day);
  const term = day.termStart && `Tiết ${day.termStart}`;
  const lunarText = lunar.day === 1 ? `${lunar.day}/${lunar.month}${lunar.leap ? "N" : ""}` : String(lunar.day);
  // Ngày thuộc tháng khác: nhạt và không đậm.
  const solar = isOutside && !isSelected ? "font-normal text-muted" : `font-bold ${style.solar}`;
  const note = [day.holiday, term, bad && `Ngày ${bad}`, rating].filter(Boolean).join(" · ");

  return (
    <button
      type="button"
      className="group relative flex min-h-0 auto-height:min-h-[calc(44px*var(--font-scale,1))] flex-col items-center justify-center rounded-full border border-transparent"
      aria-label={[style.label, term, rating].filter(Boolean).join(", ")}
      aria-pressed={isSelected}
      aria-current={isToday ? "date" : undefined}
      title={note || undefined}
      onClick={() => onSelect(day.date)}
    >
      {/* SVG để vòng luôn tròn dù ô ngày rộng hay cao. */}
      <svg viewBox="0 0 40 40" className={`pointer-events-none absolute inset-0 size-full ${style.ring}`} aria-hidden>
        <circle cx="20" cy="20" r="19" fill="none" stroke="currentColor" strokeWidth="2" strokeDasharray={isToday && !isSelected ? "4 3" : undefined} vectorEffect="non-scaling-stroke" />
      </svg>
      {bad && <X size={9} strokeWidth={3.5} className="absolute top-0.5 left-0.5 text-red" aria-hidden />}
      {rating && <GoodMark rating={rating} size={9} className="absolute top-0.5 right-0.5 text-gold" />}
      <span className={`font-serif text-day ${solar}`}>{parts(day.date).day}</span>
      <span className={`text-meta leading-3 ${style.lunar} ${occasion && !isOutside ? "occasion" : ""}`}>{lunarText}</span>
      <span className={`size-1 rounded-full ${style.dot}`} aria-hidden />
    </button>
  );
}
