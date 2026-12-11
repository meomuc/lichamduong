/** Các vòng hình học của mandala, vẽ bằng `currentColor`. Chỉ hình học và biểu tượng cát tường. */

type Ring = { center: number; inner: number; outer: number; count: number };

function at(center: number, degrees: number, radius: number): string {
  const angle = ((degrees - 90) * Math.PI) / 180;
  return `${(center + radius * Math.cos(angle)).toFixed(1)} ${(center + radius * Math.sin(angle)).toFixed(1)}`;
}

/** Mỗi cánh đi từ chân (`inner`) lên đầu nhọn (`outer`) rồi về chân bên kia. */
function petals({ center, inner, outer, count }: Ring): string {
  const half = 180 / count;
  const middle = inner + (outer - inner) * 0.7;
  return Array.from({ length: count }, (_, i) => {
    const tip = i * half * 2;
    return `M${at(center, tip - half, inner)}Q${at(center, tip - half * 0.8, middle)} ${at(center, tip, outer)}Q${at(center, tip + half * 0.8, middle)} ${at(center, tip + half, inner)}`;
  }).join("");
}

/** Vòng lửa: các lưỡi lửa nghiêng cùng một chiều. */
function flames({ center, inner, outer, count }: Ring): string {
  const step = 360 / count;
  const tongues = Array.from({ length: count }, (_, i) => `Q${at(center, i * step + step * 0.15, outer)} ${at(center, i * step + step * 0.75, outer)}Q${at(center, i * step + step * 0.7, inner)} ${at(center, (i + 1) * step, inner)}`);
  return `M${at(center, 0, inner)}${tongues.join("")}`;
}

export function Petals(ring: Ring) {
  return <path d={petals(ring)} fill="none" stroke="currentColor" strokeWidth={1.4} strokeLinejoin="round" />;
}

export function Flames(ring: Ring) {
  return <path d={flames(ring)} fill="none" stroke="currentColor" strokeWidth={1.2} />;
}

/** Đàn vuông bốn cổng chữ T; `half` là nửa cạnh. */
export function Gates({ center, half }: { center: number; half: number }) {
  const top = center - half;
  const gate = `M${center - 10} ${top}V${top - 6}H${center - 18}V${top - 11}H${center + 18}V${top - 6}H${center + 10}V${top}`;
  return (
    <g fill="none" stroke="currentColor" strokeWidth={1.2}>
      <rect x={top} y={top} width={half * 2} height={half * 2} />
      {[0, 90, 180, 270].map((turn) => (
        <path key={turn} d={gate} transform={`rotate(${turn} ${center} ${center})`} />
      ))}
    </g>
  );
}
