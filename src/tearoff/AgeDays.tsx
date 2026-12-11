import { invoke } from "@tauri-apps/api/core";
import { Settings } from "lucide-react";
import { FoldSummary } from "../shared/FoldSummary";
import { BadShape } from "../shared/marks";
import { useSkin } from "../shared/useSkin";
import { useState } from "react";
import { parts } from "../shared/dates";
import { ErrorNote } from "../shared/ErrorNote";
import { monthKey } from "../shared/goodDays";
import type { AgeMonth, ClashDay } from "./ageStore";
import { GoodDayList } from "./GoodDayList";
import { readOpen, saveOpen } from "./openState";
import { useAgeDays } from "./useAgeDays";

type ListProps = {
  /** Ngày trên tờ lịch. */
  date: string;
  today: string;
  onSelect: (date: string) => void;
};

type ClashProps = { days: ClashDay[]; date: string; onSelect: (date: string) => void };

function ClashDays({ days, date, onSelect }: ClashProps) {
  const marks = useSkin().marks;
  if (!days.length) return <p className="m-0 text-muted">Tháng này không có ngày xung.</p>;
  return (
    <ul className="m-0 flex list-none flex-wrap gap-1 p-0">
      {days.map((day) => (
        <li key={day.date}>
          <button
            type="button"
            className={`flex h-6 items-center gap-1 rounded-md border px-2 text-meta font-semibold text-red hover:bg-surface active:bg-line ${day.date === date ? "border-accent ring-2 ring-accent" : "border-red"}`}
            aria-current={day.date === date ? "date" : undefined}
            onClick={() => onSelect(day.date)}
          >
            <BadShape shape={marks.bad} size={10} />
            {parts(day.date).day}/{parts(day.date).month} · {day.canChi}
          </button>
        </li>
      ))}
    </ul>
  );
}

function AgeResult({ data, date, today, onSelect }: ListProps & { data: AgeMonth }) {
  return (
    <div className="flex flex-col gap-2">
      <p className="m-0">
        Sinh {data.birthLunar} âm lịch
        <span className="block text-meta text-muted">{data.birthCanChi.replaceAll(":", " ")}</span>
      </p>

      <div>
        <h3 className="m-0 mb-1 text-body font-bold">Ngày xung tuổi, nên tránh</h3>
        <ClashDays days={data.clashDays} date={date} onSelect={onSelect} />
      </div>

      <div>
        <h3 className="m-0 mb-1 text-body font-bold">Ngày tốt hợp tuổi</h3>
        <GoodDayList days={data.days} selected={date} today={today} onSelect={onSelect} />
      </div>

      <dl className="m-0 text-meta text-muted">
        <dt className="inline font-semibold">Tháng âm xung tuổi: </dt>
        <dd className="m-0 inline">{data.clashMonths}</dd>
        <br />
        <dt className="inline font-semibold">Năm không hợp tuổi: </dt>
        <dd className="m-0 inline">{data.clashYears}</dd>
      </dl>
    </div>
  );
}

export function AgeDays({ date, today, onSelect }: ListProps) {
  const [isOpen, setOpen] = useState(() => readOpen(localStorage, "age"));
  const { status, data, error, retry } = useAgeDays(monthKey(date), isOpen);

  return (
    <section aria-label="Xem ngày theo tuổi" className="ruled mt-2 border-t border-line pt-2">
      <details
        open={isOpen}
        onToggle={(event) => {
          const open = event.currentTarget.open;
          setOpen(open);
          saveOpen(localStorage, open, "age");
        }}
      >
        <FoldSummary className="mb-1 font-serif text-title font-bold">
          <h2 className="m-0 inline text-title">Xem ngày theo tuổi</h2>
        </FoldSummary>
        {status === "unset" && (
          <div className="flex flex-col items-start gap-2">
            <p className="m-0 text-muted">Nhập ngày sinh để xem ngày tốt, xấu hợp với tuổi bạn.</p>
            <button type="button" className="btn btn-sm" onClick={() => void invoke("open_settings")}>
              <Settings size={12} aria-hidden /> Mở Cài đặt
            </button>
          </div>
        )}
        {status === "loading" && <div className="skeleton h-24" aria-label="Đang tra ngày theo tuổi" />}
        {status === "error" && <ErrorNote message={error} onRetry={retry} />}
        {status === "ready" && data && <AgeResult data={data} date={date} today={today} onSelect={onSelect} />}
      </details>
    </section>
  );
}
