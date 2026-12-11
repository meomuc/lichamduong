import { isSunday, parts, weekdayName } from "../shared/dates";
import type { DayInfo } from "../shared/types";
import { BodhiLeaf, EndlessKnot, Enso } from "../shared/zen/icons";
import { DayObservances } from "./DayObservances";
import { DayStep } from "./DayStep";
import { quoteFor } from "./quotes";

type Props = { info: DayInfo; onSelect: (date: string) => void };

/** Đường chia: hai nét mảnh nhạt dần vào nút thắt vô tận. */
function KnotRule() {
  return (
    <div data-knot className="flex items-center gap-3 px-8 text-(--color-trim)">
      <span className="h-px flex-1 bg-linear-to-r from-transparent to-edge" />
      <EndlessKnot size={22} />
      <span className="h-px flex-1 bg-linear-to-l from-transparent to-edge" />
    </div>
  );
}

/** Tờ lịch Thiền: một số ngày, nhiều khoảng trống, trích dẫn nằm trong vòng ensō. */
export function ZenSheet({ info, onSelect }: Props) {
  const { date, lunar } = info;
  const dayColor = isSunday(date) || info.holiday ? "text-red" : "text-solar";

  return (
    <>
      <p className="m-0 pt-4 text-center font-serif text-body tracking-[0.3em] text-muted uppercase">{weekdayName(date)}</p>
      <div className="flex items-center justify-between py-2">
        <DayStep date={date} step={-1} onSelect={onSelect} />
        <time dateTime={date} className={`font-display text-display leading-none ${dayColor}`}>
          {parts(date).day}
        </time>
        <DayStep date={date} step={1} onSelect={onSelect} />
      </div>
      <DayObservances key={info.date} items={info.observances} />

      <KnotRule />

      <section aria-label="Âm lịch" className="py-3 text-center">
        <p className="m-0 font-serif text-title">
          Ngày {lunar.day} tháng {lunar.month}
          {lunar.leap ? " nhuận" : ""} âm lịch
        </p>
        <p className="m-0 pt-1 text-meta text-muted">
          Ngày {info.dayCanChi} · Tháng {info.monthCanChi} · Năm {info.yearCanChi}
        </p>
        <p className="m-0 flex items-center justify-center gap-1.5 pt-2 text-meta text-gold">
          <BodhiLeaf size={14} />
          <span>
            Tiết {info.solarTerm}
            {info.startsSolarTerm && " · bắt đầu hôm nay"}
          </span>
        </p>
      </section>

      <figure data-enso className="relative m-0 flex min-h-44 items-center justify-center px-6 py-6">
        <Enso size={168} strokeWidth={1.5} className="pointer-events-none absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 text-(--color-trim) opacity-70" />
        <blockquote className="relative m-0 max-w-[15em] text-center font-serif text-ink italic">“{quoteFor(date)}”</blockquote>
      </figure>
    </>
  );
}
