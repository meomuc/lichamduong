import { badDayOf } from "../shared/badDays";
import { WEEKDAY_SHORT, parts, weekDays } from "../shared/dates";
import { GoodMark } from "../shared/GoodMark";
import { BadShape, ReminderShape } from "../shared/marks";
import { useSkin } from "../shared/useSkin";
import { dayStyle } from "./dayStyle";
import type { GridProps } from "./MonthView";

/** 7 hàng chia đều chiều cao: đủ chỗ cho ngày âm đầy đủ và tên ngày lễ. */
export function WeekView({ anchor, selected, today, days, good, onSelect }: GridProps) {
  const marks = useSkin().marks;
  return (
    <div className="grid min-h-0 flex-1 grid-rows-7 gap-1">
      {weekDays(anchor).map((date, index) => {
        const day = days.get(date);
        if (!day) return <span key={date} />;
        const isSelected = date === selected;
        const style = dayStyle(day, isSelected, date === today);
        const { lunar } = day;
        const rating = good.get(date)?.rating;
        const bad = badDayOf(lunar.day);
        return (
          <button
            key={date}
            type="button"
            className={`flex min-h-0 auto-height:min-h-[calc(44px*var(--font-scale,1))] items-center gap-3 rounded-md border px-3 text-left ${style.row}`}
            aria-label={rating ? `${style.label}, ${rating}` : style.label}
            title={[day.holiday, bad && `Ngày ${bad}`, rating].filter(Boolean).join(" · ") || undefined}
            aria-pressed={isSelected}
            aria-current={date === today ? "date" : undefined}
            onClick={() => onSelect(date)}
          >
            <span className={`w-6 shrink-0 text-meta font-semibold ${style.solar}`}>{WEEKDAY_SHORT[index]}</span>
            <span className={`w-6 shrink-0 text-right font-serif text-day font-bold ${style.solar}`}>{parts(date).day}</span>
            <span className={`shrink-0 ${style.lunar}`}>
              {lunar.day}/{lunar.month}
              {lunar.leap ? " nhuận" : ""} âm
            </span>
            <span className="flex min-w-0 flex-1 items-center justify-end gap-1 text-meta">
              {day.holiday && <span className="truncate text-red">{day.holiday}</span>}
              {bad && (
                <span className="flex shrink-0 items-center gap-0.5 font-semibold text-red">
                  <BadShape shape={marks.bad} size={10} />
                  {!day.holiday && !rating && bad}
                </span>
              )}
              {rating && (
                <span className="flex shrink-0 items-center gap-1 font-semibold text-gold">
                  <GoodMark rating={rating} />
                  {!day.holiday && rating}
                </span>
              )}
            </span>
            <span className="flex w-3 shrink-0 justify-center">{day.hasReminder && <ReminderShape shape={marks.reminder} size={12} />}</span>
          </button>
        );
      })}
    </div>
  );
}
