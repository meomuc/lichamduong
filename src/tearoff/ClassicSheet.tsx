import { isSunday, parts, weekdayName } from "../shared/dates";
import { occasionOf } from "../shared/occasion";
import { OccasionSeal } from "../shared/OccasionSeal";
import type { DayInfo } from "../shared/types";
import { useSkin } from "../shared/useSkin";
import { DayObservances } from "./DayObservances";
import { DayStep } from "./DayStep";
import { quoteFor } from "./quotes";

type Props = { info: DayInfo; onSelect: (date: string) => void };

/** Tờ lịch của theme Đơn giản. */
export function ClassicSheet({ info, onSelect }: Props) {
  const { date, lunar } = info;
  const dayColor = isSunday(date) || info.holiday ? "text-red" : "text-solar";
  const hasSeal = useSkin().seal;
  const occasion = hasSeal ? occasionOf(lunar.day, info.startsSolarTerm ? info.solarTerm : null) : null;

  return (
    <div className="relative">
      {/* Đặt nổi ở góc để ngày có ấn không làm tờ lịch cao thêm. */}
      {occasion && (
        <div className="pointer-events-none absolute top-1 right-0">
          <OccasionSeal occasion={occasion} />
        </div>
      )}
      <p className={`m-0 pt-2 text-center font-serif text-title font-bold ${dayColor}`}>{weekdayName(date)}</p>
      <div className="flex items-center justify-between">
        <DayStep date={date} step={-1} onSelect={onSelect} />
        <time dateTime={date} className={`font-display text-display font-bold ${dayColor}`}>
          {parts(date).day}
        </time>
        <DayStep date={date} step={1} onSelect={onSelect} />
      </div>
      <DayObservances key={info.date} items={info.observances} />

      <section aria-label="Âm lịch" className="ruled border-y border-line py-2 text-center">
        <p className="m-0 font-serif text-title font-bold">
          Ngày {lunar.day} tháng {lunar.month}
          {lunar.leap ? " nhuận" : ""} âm lịch
        </p>
        <p className="m-0 text-meta text-muted">
          Ngày {info.dayCanChi} · Tháng {info.monthCanChi} · Năm {info.yearCanChi}
        </p>
      </section>
      <p className="m-0 px-2 py-2 text-center font-serif text-muted italic">“{quoteFor(date)}”</p>
    </div>
  );
}
