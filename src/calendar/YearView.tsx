import { isSunday, isoOf, monthGrid, parts } from "../shared/dates";
import type { CalendarDay } from "../shared/types";

type Props = {
  anchor: string;
  today: string;
  days: Map<string, CalendarDay>;
  onOpenMonth: (date: string) => void;
};

function dayColor(date: string, today: string, day: CalendarDay | undefined): string {
  if (date === today) return "rounded bg-navy font-bold text-white";
  if (isSunday(date) || day?.holiday) return "text-red";
  return day?.hasReminder ? "font-bold text-gold underline" : "text-ink";
}

export function YearView({ anchor, today, days, onOpenMonth }: Props) {
  const { year } = parts(anchor);
  return (
    <div className="grid min-h-0 flex-1 grid-cols-3 gap-1 overflow-y-auto">
      {Array.from({ length: 12 }, (_, i) => i + 1).map((month) => {
        const first = isoOf(year, month, 1);
        return (
          <button
            key={month}
            type="button"
            className="flex flex-col rounded-lg border border-line p-1 transition-colors duration-150 hover:border-navy hover:bg-surface"
            aria-label={`Xem tháng ${month} năm ${year}`}
            onClick={() => onOpenMonth(first)}
          >
            <span className="text-[11px] font-bold text-navy">Tháng {month}</span>
            <span className="grid w-full grid-cols-7 text-center text-[9px] leading-3" aria-hidden>
              {monthGrid(first).map((date) =>
                parts(date).month === month ? (
                  <span key={date} className={dayColor(date, today, days.get(date))}>
                    {parts(date).day}
                  </span>
                ) : (
                  <span key={date} />
                ),
              )}
            </span>
          </button>
        );
      })}
    </div>
  );
}
