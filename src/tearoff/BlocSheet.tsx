import { Flower, Flower2 } from "lucide-react";
import { isSunday, parts } from "../shared/dates";
import type { DayInfo } from "../shared/types";
import { blocText } from "./bloc";
import { DayObservances } from "./DayObservances";
import { DayStep } from "./DayStep";
import { quoteFor } from "./quotes";

type Props = { info: DayInfo; onSelect: (date: string) => void };

/** Dải đỏ có chữ Việt bên trái, chữ Anh bên phải, hình trang trí ở giữa. */
const BAND = "grid grid-cols-[1fr_auto_1fr] items-center gap-1 bg-band px-2 font-condensed font-bold text-on-band uppercase";

/** Tờ lịch bloc: băng tháng/năm, số ngày lớn, danh ngôn, băng thứ và ba cột âm lịch. */
export function BlocSheet({ info, onSelect }: Props) {
  const { date, lunar } = info;
  const { year, day } = parts(date);
  const text = blocText(info);
  const dayColor = isSunday(date) || info.holiday ? "text-red" : "text-solar";

  return (
    <>
      <div className={`${BAND} py-1 text-title`}>
        <span>{text.solarMonth}</span>
        <span className="flex h-[2.4em] w-[6em] items-center justify-center bg-on-band text-body text-band [clip-path:polygon(50%_0,100%_50%,50%_100%,0_50%)]">{year}</span>
        <span lang="en" className="text-right">
          {text.englishMonth}
        </span>
      </div>

      <div className="flex items-center justify-between px-1">
        <DayStep date={date} step={-1} onSelect={onSelect} />
        <time dateTime={date} className={`font-display text-bloc-day font-bold tabular-nums ${dayColor}`}>
          {day}
        </time>
        <DayStep date={date} step={1} onSelect={onSelect} />
      </div>
      <DayObservances key={info.date} items={info.observances} />
      <p className="m-0 px-4 pt-1 pb-3 text-center font-serif text-balance italic">“{quoteFor(date)}”</p>

      <div className={`${BAND} py-1 text-title`}>
        <span>{text.weekday}</span>
        <Flower size={18} aria-hidden />
        <span lang="en" className="text-right">
          {text.englishWeekday}
        </span>
      </div>

      <div className="grid grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] mb-2 border-b-2 border-band">
        <section aria-label="Âm lịch" className="flex flex-col items-center px-1 py-2 text-center text-meta">
          <p className="m-0 font-condensed text-body font-bold uppercase">{text.lunarMonth}</p>
          <p className="m-0">Tháng {info.monthCanChi}</p>
          <div className="flex items-center justify-center gap-2 py-1">
            <p className="m-0 font-display text-bloc-lunar font-bold text-red tabular-nums">
              <span className="sr-only">Ngày âm </span>
              {lunar.day}
            </p>
            {/* Ấn đỏ con giáp của ngày. */}
            <p className="m-0 flex flex-col items-center">
              <span lang="zh" aria-hidden className="flex size-[2em] items-center justify-center rounded-md bg-band font-han text-day text-on-band">
                {text.animal.han}
              </span>
              <span className="font-bold">Con {text.animal.name}</span>
            </p>
          </div>
          <p className="m-0">Ngày {info.dayCanChi}</p>
          <p className="m-0">Giờ {text.hour}</p>
          <p className="m-0 font-condensed text-body font-bold uppercase">Năm {info.yearCanChi}</p>
        </section>

        <div aria-hidden lang="zh" className="flex flex-col items-center justify-center gap-2 bg-band px-1 py-2 font-han text-title text-on-band">
          <span className="tracking-widest [writing-mode:vertical-rl]">{text.han.weekday}</span>
          <span className="rounded-sm border border-on-band p-0.5">
            <Flower2 size={16} />
          </span>
        </div>

        {/* Cột Hán nhắc lại cột Việt nên ẩn với trình đọc màn hình. */}
        <div aria-hidden lang="zh" className="flex flex-col items-center justify-center px-1 py-2 text-center font-han text-body">
          <p className="m-0">{text.han.yearMonth}</p>
          <p className="m-0">{text.han.month}</p>
          <p className="m-0 py-1 text-bloc-lunar font-bold text-red">{text.han.day}</p>
          <p className="m-0">{text.han.dayHour}</p>
          <p className="m-0">{text.han.term}</p>
        </div>
      </div>
    </>
  );
}
