import { isSunday, isoOf, monthGrid, parts } from "../shared/dates";
import type { CalendarDay } from "../shared/types";

type Props = {
  anchor: string;
  today: string;
  days: Map<string, CalendarDay>;
  onOpenMonth: (date: string) => void;
};

function dayColor(date: string, today: string, day: CalendarDay | undefined): string {
  // Dấu nhắc nhở (gạch chân) độc lập với màu của hôm nay, Chủ Nhật, ngày lễ.
  const mark = day?.hasReminder ? " font-bold underline decoration-2" : "";
  // Hôm nay: khoanh tròn, không tô nền.
  if (date === today) return `mx-auto w-3.5 rounded-full font-bold text-accent outline outline-accent${mark}`;
  if (isSunday(date) || day?.holiday) return `text-red${mark}`;
  return day?.hasReminder ? `text-gold${mark}` : "text-ink";
}

export function YearView({ anchor, today, days, onOpenMonth }: Props) {
  const { year } = parts(anchor);
  return (
    <div className="grid min-h-0 flex-1 auto-rows-fr grid-cols-3 gap-1 overflow-y-auto">
      {Array.from({ length: 12 }, (_, i) => i + 1).map((month) => {
        const first = isoOf(year, month, 1);
        return (
          <button
            key={month}
            type="button"
            className="flex flex-col rounded-md border border-line px-1 hover:border-accent hover:bg-surface active:bg-line"
            aria-label={`Xem tháng ${month} năm ${year}`}
            onClick={() => onOpenMonth(first)}
          >
            <span className="w-full text-center text-meta font-bold text-accent">Tháng {month}</span>
            <span className="grid w-full grid-cols-7 text-center text-meta leading-3 tracking-tight tabular-nums" aria-hidden>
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
