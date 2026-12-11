import { BAGUA_RINGS, BRANCHES, BRANCHES_HAN, trigramLines } from "../clock/geometry";
import { isSunday, parts, weekdayName } from "../shared/dates";
import { Taiji } from "../shared/taiji";
import type { DayInfo } from "../shared/types";
import { DayStep } from "./DayStep";
import { LuckyHours, LunarPillars, SolarTermLine } from "./SheetParts";
import { zodiac } from "./yinyang";

type Props = { info: DayInfo; onSelect: (date: string) => void };

const CENTER = 120;

function at(degrees: number, radius: number): [number, number] {
  const angle = (degrees * Math.PI) / 180;
  return [CENTER + radius * Math.sin(angle), CENTER - radius * Math.cos(angle)];
}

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
        <g key={number} transform={`rotate(${index * 45} ${CENTER} ${CENTER})`} fill="var(--color-ink)">
          {trigramLines(number).map((isYang, line) => (
            <g key={line}>
              <rect x={CENTER - 12} y={CENTER - 58 - line * 7} width={isYang ? 24 : 10} height={4} />
              {!isYang && <rect x={CENTER + 2} y={CENTER - 58 - line * 7} width={10} height={4} />}
            </g>
          ))}
        </g>
      ))}
      <Taiji cx={CENTER} cy={CENTER} r={42} yin="var(--color-band)" yang="var(--color-on-band)" />
      {BRANCHES.map((name, index) => {
        const [x, y] = at(180 + index * 30, 101);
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
      {info.holiday && <p className="m-0 text-center font-bold text-red">{info.holiday}</p>}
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
