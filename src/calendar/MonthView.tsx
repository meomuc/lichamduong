import { WEEKDAY_SHORT, monthGrid, parts } from "../shared/dates";
import type { GoodDay } from "../shared/goodDays";
import type { CalendarDay } from "../shared/types";
import { DayCell } from "./DayCell";

export type GridProps = {
  anchor: string;
  selected: string;
  today: string;
  days: Map<string, CalendarDay>;
  good: Map<string, GoodDay>;
  onSelect: (date: string) => void;
};

export function WeekdayHeader() {
  return (
    <div className="ruled-below grid shrink-0 grid-cols-7 text-center text-meta font-semibold text-muted">
      {WEEKDAY_SHORT.map((name) => (
        <span key={name} className={name === "CN" ? "text-red" : undefined}>
          {name}
        </span>
      ))}
    </div>
  );
}

export function MonthView({ anchor, selected, today, days, good, onSelect }: GridProps) {
  const month = parts(anchor).month;
  return (
    <>
      <WeekdayHeader />
      <div className="grid min-h-0 flex-1 grid-cols-7 grid-rows-6 gap-1 pt-1">
        {monthGrid(anchor).map((date) => {
          const day = days.get(date);
          return day ? (
            <DayCell
              key={date}
              day={day}
              isSelected={date === selected}
              isToday={date === today}
              isOutside={parts(date).month !== month}
              // Chỉ đánh dấu ngày thuộc tháng đang xem.
              rating={parts(date).month === month ? good.get(date)?.rating : undefined}
              onSelect={onSelect}
            />
          ) : (
            <span key={date} />
          );
        })}
      </div>
    </>
  );
}
