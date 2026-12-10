import { isSunday, parts, weekdayName } from "../shared/dates";
import { TERMS_HAN } from "../shared/occasion";
import type { DayInfo } from "../shared/types";
import { hanCanChi } from "./bloc";
import { DayStep } from "./DayStep";
import { quoteFor } from "./quotes";
import { luckyHour } from "./taoist";

type Props = { info: DayInfo; onSelect: (date: string) => void };

/** Đề mục nằm giữa hai nét kẻ, như sách khắc ván. */
function Heading({ children }: { children: string }) {
  return (
    <h2 className="m-0 flex items-center gap-2 py-1 font-serif text-body font-bold tracking-wide text-gold before:h-px before:flex-1 before:bg-edge after:h-px after:flex-1 after:bg-edge">
      {children}
    </h2>
  );
}

/** Tờ lịch Đạo Giáo: Can Chi, Tiết Khí và Giờ Hoàng Đạo trình bày như ấn phẩm cổ. */
export function TaoistSheet({ info, onSelect }: Props) {
  const { date, lunar } = info;
  const dayColor = isSunday(date) || info.holiday ? "text-red" : "text-solar";
  const pillars = [
    { title: "Năm", canChi: info.yearCanChi },
    { title: "Tháng", canChi: info.monthCanChi },
    { title: "Ngày", canChi: info.dayCanChi },
  ];

  return (
    <>
      <p className={`m-0 pt-3 text-center font-serif text-title font-bold tracking-widest uppercase ${dayColor}`}>{weekdayName(date)}</p>
      <div className="flex items-center justify-between">
        <DayStep date={date} step={-1} onSelect={onSelect} />
        <time dateTime={date} className={`font-display text-display font-bold ${dayColor}`}>
          {parts(date).day}
        </time>
        <DayStep date={date} step={1} onSelect={onSelect} />
      </div>
      {info.holiday && <p className="m-0 text-center font-bold text-red">{info.holiday}</p>}

      <section aria-label="Âm lịch">
        <p className="m-0 pb-2 text-center font-serif text-title font-bold">
          Ngày {lunar.day} tháng {lunar.month}
          {lunar.leap ? " nhuận" : ""} âm lịch
        </p>
        <ul className="m-0 grid list-none grid-cols-3 border-4 border-double border-edge p-0 text-center">
          {pillars.map(({ title, canChi }) => (
            <li key={title} className="border-l border-edge py-1 first:border-l-0">
              <span className="block text-meta text-muted">{title}</span>
              <span lang="zh" aria-hidden className="block font-han text-day text-gold">
                {hanCanChi(canChi)}
              </span>
              <span className="block font-semibold">{canChi}</span>
            </li>
          ))}
        </ul>
      </section>

      <p className="m-0 mt-2 flex items-center justify-center gap-2">
        <span lang="zh" aria-hidden className="rounded-sm bg-jade px-1.5 py-0.5 font-han text-title text-on-band">
          {TERMS_HAN[info.solarTerm]}
        </span>
        <span className="font-serif font-semibold">
          Tiết {info.solarTerm}
          {info.startsSolarTerm && <span className="text-red"> · bắt đầu hôm nay</span>}
        </span>
      </p>

      <section aria-label="Giờ hoàng đạo" className="mt-1">
        <Heading>Giờ hoàng đạo</Heading>
        <ul className="m-0 grid list-none grid-cols-3 gap-1 p-0">
          {info.luckyHours.map(luckyHour).map((hour) => (
            <li key={hour.name} className="flex items-center justify-center gap-1.5 rounded-sm border border-line bg-surface py-1">
              <span lang="zh" aria-hidden className="font-han text-day text-gold">
                {hour.han}
              </span>
              <span className="leading-tight">
                <span className="block font-semibold">{hour.name}</span>
                <span className="block text-meta text-muted tabular-nums">{hour.range}</span>
              </span>
            </li>
          ))}
        </ul>
      </section>
      <p className="m-0 px-2 py-2 text-center font-serif text-muted italic">“{quoteFor(date)}”</p>
    </>
  );
}
