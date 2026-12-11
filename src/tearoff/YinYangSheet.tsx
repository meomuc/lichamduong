import { BAGUA_RINGS, BRANCHES, BRANCHES_HAN, trigramLines } from "../clock/geometry";
import { isSunday, parts, weekdayName } from "../shared/dates";
import { polar } from "../shared/polar";
import { Taiji } from "../shared/taiji";
import type { DayInfo } from "../shared/types";
import { Yao } from "../shared/Yao";
import { DayObservances } from "./DayObservances";
import { DayStep } from "./DayStep";
import { LuckyHours, LunarPillars, SolarTermLine } from "./SheetParts";
import { zodiac } from "./yinyang";

type Props = { info: DayInfo; onSelect: (date: string) => void };

const CENTER = 120;

/** Thái Cực ở tâm, Bát Quái Hậu Thiên, ngoài cùng là 12 con giáp (Tý ở đáy). */
function Wheel({ dayCanChi }: { dayCanChi: string }) {
  const today = zodiac(dayCanChi);
  return (
    <svg viewBox="0 0 240 240" className="mx-auto block w-full max-w-64" role="img" aria-label={today ? `Ngày ${BRANCHES[today.day]}, xung ${BRANCHES[today.clash]}` : "Vòng 12 con giáp"}>
      <g fill="none" stroke="var(--color-edge)">
        <circle cx={CENTER} cy={CENTER} r={83} />
        <circle cx={CENTER} cy={CENTER} r={47} />
      </g>
      {BAGUA_RINGS.later.map((number, index) => (
        <g key={number} transform={`rotate(${index * 45} ${CENTER} ${CENTER})`}>
          <Yao lines={trigramLines(number)} cx={CENTER} y={CENTER - 63} width={24} height={4} gap={3} split={4} fill="var(--color-ink)" />
        </g>
      ))}
      <Taiji cx={CENTER} cy={CENTER} r={42} rim="var(--color-edge)" />
      {BRANCHES.map((name, index) => {
        const [x, y] = polar(CENTER, 180 + index * 30, 101);
        const isDay = today?.day === index;
        const isClash = today?.clash === index;
        const color = isDay ? "var(--color-on-accent)" : isClash ? "var(--color-red)" : "var(--color-ink)";
        return (
          <g key={name} data-day={isDay || undefined} data-clash={isClash || undefined} textAnchor="middle" fill={color}>
            {isDay && <circle cx={x} cy={y} r={17} fill="var(--color-accent)" />}
            {isClash && <circle cx={x} cy={y} r={16} fill="none" stroke="var(--color-red)" strokeWidth={1.5} strokeDasharray="3 2.5" />}
            <text lang="zh" x={x} y={y} fontSize={15} className="font-han">
              {BRANCHES_HAN[index]}
            </text>
            <text x={x} y={y + 11} fontSize={10} fontWeight={600}>
              {name}
            </text>
          </g>
        );
      })}
    </svg>
  );
}

/** Tờ lịch Âm Dương: đối xứng quanh vòng Thái Cực, Can Chi làm trọng tâm. */
export function YinYangSheet({ info, onSelect }: Props) {
  const { date } = info;
  const dayColor = isSunday(date) || info.holiday ? "text-red" : "text-solar";
  const today = zodiac(info.dayCanChi);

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
      <Wheel dayCanChi={info.dayCanChi} />
      {today && (
        <p className="m-0 mb-2 text-center">
          Ngày <b>{BRANCHES[today.day]}</b> · xung <b className="text-red">{BRANCHES[today.clash]}</b>
        </p>
      )}
      <LunarPillars info={info} han />
      <SolarTermLine info={info} han />
      <LuckyHours info={info} han />
    </>
  );
}
