import { TERMS_HAN } from "../shared/occasion";
import type { DayInfo } from "../shared/types";
import { hanCanChi } from "./bloc";
import { quoteFor } from "./quotes";
import { luckyHour } from "./taoist";

/** Phần dưới số ngày của các tờ lịch trang trí. `han` thêm chữ Hán cho Can Chi, tiết khí, giờ. */
type Props = { info: DayInfo; han?: boolean };

/** Đề mục nằm giữa hai nét kẻ, như sách khắc ván. */
function Heading({ children }: { children: string }) {
  return (
    <h2 className="m-0 flex items-center gap-2 py-1 font-serif text-body font-bold tracking-wide text-gold before:h-px before:flex-1 before:bg-edge after:h-px after:flex-1 after:bg-edge">
      {children}
    </h2>
  );
}

export function LunarPillars({ info, han }: Props) {
  const { lunar } = info;
  const pillars = [
    { title: "Năm", canChi: info.yearCanChi },
    { title: "Tháng", canChi: info.monthCanChi },
    { title: "Ngày", canChi: info.dayCanChi },
  ];
  return (
    <section aria-label="Âm lịch">
      <p className="m-0 pb-2 text-center font-serif text-title font-bold">
        Ngày {lunar.day} tháng {lunar.month}
        {lunar.leap ? " nhuận" : ""} âm lịch
      </p>
      <ul className="m-0 grid list-none grid-cols-3 border-4 border-double border-edge p-0 text-center">
        {pillars.map(({ title, canChi }) => (
          <li key={title} className="border-l border-edge py-1 first:border-l-0">
            <span className="block text-meta text-muted">{title}</span>
            {han && (
              <span lang="zh" aria-hidden className="block font-han text-day text-gold">
                {hanCanChi(canChi)}
              </span>
            )}
            <span className="block font-semibold">{canChi}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}

export function SolarTermLine({ info, han }: Props) {
  return (
    <p className="m-0 mt-2 flex items-center justify-center gap-2">
      {han && (
        <span lang="zh" aria-hidden className="rounded-sm bg-jade px-1.5 py-0.5 font-han text-title text-on-band">
          {TERMS_HAN[info.solarTerm]}
        </span>
      )}
      <span className="font-serif font-semibold">
        Tiết {info.solarTerm}
        {info.startsSolarTerm && <span className="text-red"> · bắt đầu hôm nay</span>}
      </span>
    </p>
  );
}

export function LuckyHours({ info, han }: Props) {
  return (
    <>
      <section aria-label="Giờ hoàng đạo" className="mt-1">
        <Heading>Giờ hoàng đạo</Heading>
        <ul className="m-0 grid list-none grid-cols-3 gap-1 p-0">
          {info.luckyHours.map(luckyHour).map((hour) => (
            <li key={hour.name} className="flex items-center justify-center gap-1.5 rounded-sm border border-line bg-surface py-1">
              {han && (
                <span lang="zh" aria-hidden className="font-han text-day text-gold">
                  {hour.han}
                </span>
              )}
              <span className="text-center leading-tight">
                <span className="block font-semibold">{hour.name}</span>
                <span className="block text-meta text-muted tabular-nums">{hour.range}</span>
              </span>
            </li>
          ))}
        </ul>
      </section>
      <p className="m-0 px-2 py-2 text-center font-serif text-muted italic">“{quoteFor(info.date)}”</p>
    </>
  );
}
