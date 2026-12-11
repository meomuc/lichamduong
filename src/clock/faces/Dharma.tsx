import { Lotus } from "../../shared/zen/icons";
import { CENTER, point } from "../geometry";

/** Tám hướng, lệch nửa nan để không nan nào chạm đúng số 12. */
const SPOKES = Array.from({ length: 8 }, (_, i) => i * 45 + 22.5);

/** Phần đứng yên: một đóa sen nét đơn phía trên tâm. */
export function Dharma() {
  return (
    <g transform={`translate(${CENTER - 20} 80)`} style={{ color: "var(--clock-rim)" }}>
      <Lotus size={40} />
    </g>
  );
}

/** Vành Pháp luân tám nan, nằm ngoài vòng vạch giờ nên không cắt qua số. */
export function DharmaRim() {
  return (
    <g fill="none" stroke="var(--clock-rim)" strokeWidth={1.5} strokeLinecap="round">
      <circle cx={CENTER} cy={CENTER} r={144} />
      <circle cx={CENTER} cy={CENTER} r={134} opacity={0.5} />
      <circle cx={CENTER} cy={CENTER} r={112} opacity={0.5} />
      {SPOKES.map((angle) => {
        const [x1, y1] = point(angle, 112);
        const [x2, y2] = point(angle, 134);
        const [knobX, knobY] = point(angle, 150);
        return (
          <g key={angle}>
            <line x1={x1} y1={y1} x2={x2} y2={y2} />
            <circle cx={knobX} cy={knobY} r={4} />
          </g>
        );
      })}
    </g>
  );
}
