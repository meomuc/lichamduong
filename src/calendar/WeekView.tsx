import { formatDate, weekDays } from "../shared/dates";
import { DayCell } from "./DayCell";
import { WeekdayHeader, type GridProps } from "./MonthView";

export function WeekView({ anchor, selected, today, days, onSelect }: GridProps) {
  const week = weekDays(anchor);
  const holidays = week.flatMap((date) => {
    const day = days.get(date);
    return day?.holiday ? [`${formatDate(date).slice(0, 5)}: ${day.holiday}`] : [];
  });

  return (
    <>
      <WeekdayHeader />
      <div className="grid h-24 shrink-0 grid-cols-7 gap-0.5 pt-1">
        {week.map((date) => {
          const day = days.get(date);
          return day ? <DayCell key={date} day={day} isSelected={date === selected} isToday={date === today} showLunarMonth onSelect={onSelect} /> : <span key={date} />;
        })}
      </div>
      <ul className="m-0 mt-2 min-h-0 flex-1 list-none overflow-y-auto p-0 text-red">
        {holidays.map((text) => (
          <li key={text}>{text}</li>
        ))}
      </ul>
    </>
  );
}
