import { Taiji } from "../../shared/taiji";
import type { FaceProps } from "../Dial";
import { BRANCHES_HAN, CENTER, point } from "../geometry";

/** Con giáp: 12 địa chi quanh vành, chi của giờ được tô; Thái Cực nhỏ phía trên tâm. */
export function Zodiac({ info }: FaceProps) {
  return (
    <g>
      <circle cx={CENTER} cy={CENTER} r={150} fill="none" stroke="var(--clock-rim)" strokeWidth={1.5} />
      <circle cx={CENTER} cy={CENTER} r={112} fill="none" stroke="var(--clock-rim)" />
      {Array.from(BRANCHES_HAN, (han, index) => {
        const [x, y] = point(index * 30, 131);
        const isNow = info?.hour.branch === index;
        return (
          <g key={han} data-now={isNow || undefined}>
            {isNow && <circle cx={x} cy={y} r={16} fill="var(--clock-accent)" />}
            <text lang="zh" x={x} y={y} textAnchor="middle" dominantBaseline="central" fontSize={19} fill={isNow ? "var(--clock-seal-ink)" : "var(--clock-ink)"} className="font-han">
              {han}
            </text>
          </g>
        );
      })}
      <Taiji cx={CENTER} cy={100} r={17} yin="var(--clock-ink)" yang="var(--clock-dial)" />
    </g>
  );
}
