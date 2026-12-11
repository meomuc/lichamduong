import { Flames, Gates, Petals } from "../../shared/mandala";
import type { FaceProps } from "../Dial";
import { BRANCHES, CENTER } from "../geometry";

/** Mandala: vòng lửa và cánh sen quanh vành, đàn vuông mờ dưới kim, chi giờ phía trên. */
export function Mandala({ info }: FaceProps) {
  return (
    <g style={{ color: "var(--clock-rim)" }}>
      <Flames center={CENTER} inner={145} outer={155} count={48} />
      <circle cx={CENTER} cy={CENTER} r={142} fill="none" stroke="currentColor" />
      <Petals center={CENTER} inner={116} outer={140} count={24} />
      <circle cx={CENTER} cy={CENTER} r={114} fill="none" stroke="currentColor" />
      <g opacity={0.3}>
        <Gates center={CENTER} half={62} />
      </g>
      {info && (
        <text x={CENTER} y={90} textAnchor="middle" fontSize={14} fill="var(--clock-accent)" className="font-serif" fontWeight={700}>
          Giờ {BRANCHES[info.hour.branch]}
        </text>
      )}
    </g>
  );
}
