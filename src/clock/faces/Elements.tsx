import type { FaceProps } from "../Dial";
import { arcPath, CENTER, point } from "../geometry";
import { ELEMENT_NAMES } from "../InfoPlate";
import { ELEMENT_HUES, ELEMENT_ORDER } from "../tokens";

/** Ngũ Hành: năm cung tương sinh quanh tâm, cung của giờ hiện tại sáng lên. */
export function Elements({ info }: FaceProps) {
  const active = info?.hour.element;
  return (
    <g>
      <defs>
        <radialGradient id="element-glow">
          <stop offset="45%" stopColor="var(--clock-accent)" stopOpacity={0} />
          <stop offset="82%" stopColor="var(--clock-accent)" stopOpacity={0.2} />
          <stop offset="100%" stopColor="var(--clock-accent)" stopOpacity={0} />
        </radialGradient>
      </defs>
      <circle cx={CENTER} cy={CENTER} r={156} fill="url(#element-glow)" />
      {ELEMENT_ORDER.map((element, index) => {
        const middle = index * 72;
        const isActive = element === active;
        const [x, y] = point(middle, 133);
        return (
          <g key={element} data-element={element} data-active={isActive || undefined}>
            <path d={arcPath(middle - 32, middle + 32, 150)} fill="none" stroke={isActive ? "var(--clock-accent)" : ELEMENT_HUES[element]} strokeWidth={isActive ? 6 : 3} strokeLinecap="round" opacity={isActive ? 1 : 0.45} />
            <text x={x} y={y} textAnchor="middle" dominantBaseline="central" fontSize={isActive ? 13 : 11} fontWeight={isActive ? 700 : 400} fill={isActive ? "var(--clock-accent)" : "var(--clock-muted)"}>
              {ELEMENT_NAMES[element]}
            </text>
          </g>
        );
      })}
      {active && (
        <text x={CENTER} y={106} textAnchor="middle" fontSize={15} fill="var(--clock-ink)" className="font-serif">
          {ELEMENT_NAMES[active]} vượng
        </text>
      )}
    </g>
  );
}
