import { useState } from "react";
import { parts } from "../shared/dates";
import { ErrorNote } from "../shared/ErrorNote";
import { FoldSummary } from "../shared/FoldSummary";
import type { GoodDay } from "../shared/goodDays";
import { GoodDayList } from "./GoodDayList";
import { readOpen, saveOpen } from "./openState";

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
  const [isOpen, setOpen] = useState(() => readOpen(localStorage, "bestDays"));
  return (
    <section aria-label={`Ngày tốt nhất tháng ${month}/${year}`} className="ruled mt-2 border-t border-line pt-2">
      <details
        open={isOpen}
        onToggle={(event) => {
          const open = event.currentTarget.open;
          setOpen(open);
          saveOpen(localStorage, open, "bestDays");
        }}
      >
        <FoldSummary className="mb-1 font-serif text-title font-bold">
          <h3 className="m-0 inline text-title">
            Ngày tốt nhất tháng {month}/{year}
          </h3>
        </FoldSummary>
        {state === "error" && <ErrorNote message={error} onRetry={onRetry} />}
        {state === "loading" && !days.length && <div className="skeleton h-24" aria-label="Đang tải ngày tốt" />}
        <GoodDayList days={days} selected={date} today={today} onSelect={onSelect} />
      </details>
    </section>
  );
}
