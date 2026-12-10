import { parts, weekdayName } from "../shared/dates";
import { ErrorNote } from "../shared/ErrorNote";
import { tierOf, type GoodDay } from "../shared/goodDays";
import { GoodMark } from "../shared/GoodMark";

type Props = {
  /** Ngày trên tờ lịch. */
  date: string;
  today: string;
  days: GoodDay[];
  state: "loading" | "error" | "ready";
  error: string;
  onRetry: () => void;
  onSelect: (date: string) => void;
};

/** Thống kê ngày tốt của tháng, hiện khi mục Phong thủy gập lại. */
export function BestDays({ date, today, days, state, error, onRetry, onSelect }: Props) {
  const { year, month } = parts(date);
  return (
    <section aria-label={`Ngày tốt nhất tháng ${month}/${year}`} className="ruled mt-2 border-t border-line pt-2">
      <h3 className="m-0 pb-1 text-body font-bold">
        Ngày tốt nhất tháng {month}/{year}
      </h3>
      {state === "error" && <ErrorNote message={error} onRetry={onRetry} />}
      {state === "loading" && !days.length && <div className="skeleton h-24" aria-label="Đang tải ngày tốt" />}
      <ol className="m-0 list-none p-0">
        {days.map((day) => {
          const isSelected = day.date === date;
          const ratingColor = isSelected ? "" : tierOf(day.rating) === "top" ? "text-gold" : "text-ink";
          return (
            <li key={day.date}>
              <button
                type="button"
                className={`flex w-full items-center gap-2 rounded-md px-2 py-1 text-left ${isSelected ? "bg-accent text-on-accent" : "hover:bg-surface active:bg-line"}`}
                aria-current={isSelected ? "date" : undefined}
                title={`Sao tốt: ${day.goodStars}\nSao xấu: ${day.badStars}`}
                onClick={() => onSelect(day.date)}
              >
                <span className="w-6 shrink-0 text-right font-serif text-day font-bold tabular-nums">{parts(day.date).day}</span>
                <span className="min-w-0 flex-1">
                  <span className={`block font-semibold ${ratingColor}`}>{day.rating}</span>
                  <span className={`block text-meta ${isSelected ? "text-on-accent" : "text-muted"}`}>
                    {weekdayName(day.date)} · âm {day.lunar} · Trực {day.duty}
                    {day.date < today ? " · đã qua" : ""}
                  </span>
                </span>
                <GoodMark rating={day.rating} size={14} className={`shrink-0 ${isSelected ? "" : "text-gold"}`} />
              </button>
            </li>
          );
        })}
      </ol>
    </section>
  );
}
