import { WEEKDAY_SHORT, parts, weekDays } from "../shared/dates";
import { dayStyle } from "./dayStyle";
import type { GridProps } from "./MonthView";

/** 7 hàng chia đều chiều cao: đủ chỗ cho ngày âm đầy đủ và tên ngày lễ. */
export function WeekView({ anchor, selected, today, days, onSelect }: GridProps) {
  return (
    <div className="grid min-h-0 flex-1 grid-rows-7 gap-1">
      {weekDays(anchor).map((date, index) => {
        const day = days.get(date);
        if (!day) return <span key={date} />;
        const isSelected = date === selected;
        const style = dayStyle(day, isSelected, date === today);
        const { lunar } = day;
        return (
          <button
            key={date}
            type="button"
            className={`flex min-h-0 items-center gap-3 rounded-md border px-3 text-left ${style.surface}`}
            aria-label={style.label}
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
            <span className={`min-w-0 flex-1 truncate text-right text-meta ${isSelected ? "text-on-accent" : "text-red"}`}>{day.holiday}</span>
            <span className={`size-2 shrink-0 rounded-full ${style.dot}`} aria-hidden />
          </button>
        );
      })}
    </div>
  );
}
