import { ChevronLeft, ChevronRight } from "lucide-react";
import { MAX_DATE, MIN_DATE, addDays } from "../shared/dates";

type Props = { date: string; step: -1 | 1; onSelect: (date: string) => void };

/** Nút lật sang ngày liền trước hoặc liền sau. */
export function DayStep({ date, step, onSelect }: Props) {
  const label = step < 0 ? "Ngày trước" : "Ngày sau";
  const Icon = step < 0 ? ChevronLeft : ChevronRight;
  const isAtEnd = step < 0 ? date <= MIN_DATE : date >= MAX_DATE;

  return (
    <button type="button" className="icon-btn size-8" aria-label={label} title={label} disabled={isAtEnd} onClick={() => onSelect(addDays(date, step))}>
      <Icon size={20} />
    </button>
  );
}
