import { isSunday, parts, weekdayName } from "../shared/dates";
import type { DayInfo } from "../shared/types";
import { DayObservances } from "./DayObservances";
import { DayStep } from "./DayStep";
import { LuckyHours, LunarPillars, SolarTermLine } from "./SheetParts";

type Props = { info: DayInfo; onSelect: (date: string) => void };

/** Tờ lịch Đạo Giáo: Can Chi, Tiết Khí và Giờ Hoàng Đạo trình bày như ấn phẩm cổ. */
export function TaoistSheet({ info, onSelect }: Props) {
  const { date } = info;
  const dayColor = isSunday(date) || info.holiday ? "text-red" : "text-solar";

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
      <DayObservances key={info.date} items={info.observances} />

      <LunarPillars info={info} han />
      <SolarTermLine info={info} han />
      <LuckyHours info={info} han />
    </>
  );
}
