import { isSunday, parts, weekdayName } from "../shared/dates";
import { Flames, Gates, Petals } from "../shared/mandala";
import type { DayInfo } from "../shared/types";
import { DayObservances } from "./DayObservances";
import { DayStep } from "./DayStep";
import { LuckyHours, LunarPillars, SolarTermLine } from "./SheetParts";

type Props = { info: DayInfo; onSelect: (date: string) => void };

const CENTER = 120;

/** Tờ lịch Mật Tông: số ngày ngự giữa mandala. */
export function VajraSheet({ info, onSelect }: Props) {
  const { date } = info;
  const dayColor = isSunday(date) || info.holiday ? "text-red" : "text-solar";

  return (
    <>
      <p className={`m-0 pt-3 text-center font-serif text-title font-bold tracking-widest uppercase ${dayColor}`}>{weekdayName(date)}</p>
      <div className="flex items-center justify-between">
        <DayStep date={date} step={-1} onSelect={onSelect} />
        <div className="@container relative aspect-square w-full max-w-56 min-w-0">
          <svg viewBox="0 0 240 240" className="absolute inset-0 size-full" aria-hidden>
            <g className="text-red">
              <Flames center={CENTER} inner={109} outer={119} count={40} />
            </g>
            <g className="text-gold">
              <circle cx={CENTER} cy={CENTER} r={106} fill="none" stroke="currentColor" />
              <Petals center={CENTER} inner={86} outer={105} count={20} />
              <circle cx={CENTER} cy={CENTER} r={85} fill="none" stroke="currentColor" />
              <Gates center={CENTER} half={58} />
            </g>
            <circle cx={CENTER} cy={CENTER} r={54} fill="var(--color-paper)" stroke="var(--color-gold)" strokeWidth={2.5} />
          </svg>
          <time dateTime={date} style={{ fontSize: "min(var(--text-display), 30cqw)" }} className={`absolute inset-0 flex items-center justify-center font-display leading-none font-bold ${dayColor}`}>
            {parts(date).day}
          </time>
        </div>
        <DayStep date={date} step={1} onSelect={onSelect} />
      </div>
      <DayObservances key={info.date} items={info.observances} />
      <LunarPillars info={info} />
      <SolarTermLine info={info} />
      <LuckyHours info={info} />
    </>
  );
}
