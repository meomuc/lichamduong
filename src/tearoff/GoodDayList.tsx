import { parts, weekdayName } from "../shared/dates";
import { tierOf, type GoodDay } from "../shared/goodDays";
import { GoodMark } from "../shared/GoodMark";

type Props = {
  days: GoodDay[];
  /** Ngày trên tờ lịch. */
  selected: string;
  today: string;
  onSelect: (date: string) => void;
};

/** Danh sách ngày tốt theo xếp hạng; bấm để chọn ngày. */
export function GoodDayList({ days, selected, today, onSelect }: Props) {
  return (
    <ol className="m-0 list-none p-0">
      {days.map((day) => {
        const isSelected = day.date === selected;
        const ratingColor = tierOf(day.rating) === "top" ? "text-gold" : "text-ink";
        return (
          <li key={day.date}>
            <button
              type="button"
              className={`flex w-full items-center gap-2 rounded-md border px-2 py-1 text-left ${isSelected ? "border-accent" : "border-transparent hover:bg-surface active:bg-line"}`}
              aria-current={isSelected ? "date" : undefined}
              title={`Sao tốt: ${day.goodStars}\nSao xấu: ${day.badStars}`}
              onClick={() => onSelect(day.date)}
            >
              <span className="w-6 shrink-0 text-right font-serif text-day font-bold tabular-nums">{parts(day.date).day}</span>
              <span className="min-w-0 flex-1">
                <span className={`block font-semibold ${ratingColor}`}>{day.rating}</span>
                <span className="block text-meta text-muted">
                  {weekdayName(day.date)} · âm {day.lunar} · Trực {day.duty}
                  {day.date < today ? " · đã qua" : ""}
                </span>
              </span>
              <GoodMark rating={day.rating} size={14} className="shrink-0 text-gold" />
            </button>
          </li>
        );
      })}
    </ol>
  );
}
