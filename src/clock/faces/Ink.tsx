import type { FaceProps } from "../Dial";
import { arcPath, BRANCHES } from "../geometry";
import { Moon } from "../Glyphs";

/** Thủy Mặc: nhiều khoảng trống, một vòng mực, pha trăng và triện son ghi chi giờ. */
export function Ink({ info }: FaceProps) {
  return (
    <g>
      <path d={arcPath(24, 330, 134)} fill="none" stroke="var(--clock-ink)" strokeWidth={7} strokeLinecap="round" opacity={0.13} />
      <path d={arcPath(40, 262, 136.5)} fill="none" stroke="var(--clock-ink)" strokeWidth={2.5} strokeLinecap="round" opacity={0.22} />
      {info && (
        <>
          <Moon age={info.moon.age} x={160} y={100} radius={11} />
          <rect x={214} y={147} width={28} height={26} rx={2} fill="var(--clock-stamp, var(--clock-accent))" />
          <text x={228} y={160} textAnchor="middle" dominantBaseline="central" fontSize={12} fontWeight={700} fill="var(--clock-stamp-ink, var(--clock-seal-ink))" className="font-serif">
            {BRANCHES[info.hour.branch]}
          </text>
        </>
      )}
    </g>
  );
}
