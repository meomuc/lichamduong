import type { FaceProps } from "../Dial";
import { CENTER, point } from "../geometry";
import { Moon } from "../Glyphs";

/** Tối giản theo màu theme: một vòng mảnh, chấm nhấn ở 12 giờ và pha trăng. */
export function Minimal({ info }: FaceProps) {
  const [x, y] = point(0, 116);
  return (
    <g>
      <circle cx={CENTER} cy={CENTER} r={142} fill="none" stroke="var(--clock-line)" strokeWidth={1.5} />
      <circle cx={x} cy={y} r={3.5} fill="var(--clock-accent)" />
      {info && <Moon age={info.moon.age} x={160} y={104} radius={10} />}
    </g>
  );
}
