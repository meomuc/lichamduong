import type { FaceProps } from "../Dial";
import { BRANCHES, CENTER } from "../geometry";

/** Lịch Bloc: vành đỏ gạch hai nét và dải băng ghi giờ can chi như đầu tờ lịch. */
export function Bloc({ info }: FaceProps) {
  return (
    <g>
      <circle cx={CENTER} cy={CENTER} r={152} fill="none" stroke="var(--clock-rim)" strokeWidth={11} />
      <circle cx={CENTER} cy={CENTER} r={141} fill="none" stroke="var(--clock-rim)" strokeWidth={1} />
      {info && (
        <>
          <rect x={120} y={92} width={80} height={22} rx={2} fill="var(--clock-accent)" />
          <text x={CENTER} y={104} textAnchor="middle" dominantBaseline="central" fontSize={13} fontWeight={700} letterSpacing={1} fill="var(--clock-seal-ink)" className="font-serif">
            GIỜ {BRANCHES[info.hour.branch].toLocaleUpperCase("vi")}
          </text>
        </>
      )}
    </g>
  );
}
