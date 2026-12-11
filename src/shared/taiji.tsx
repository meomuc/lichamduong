/** Thái Cực: hai con cá ôm nhau, mỗi bên mang một chấm của bên kia. */
export function Taiji({ cx, cy, r, yin = "#111214", yang = "#f7f4ec", rim = yin }: { cx: number; cy: number; r: number; yin?: string; yang?: string; rim?: string }) {
  const half = r / 2;
  return (
    <g>
      <circle cx={cx} cy={cy} r={r} fill={yang} />
      <path d={`M${cx} ${cy - r}A${r} ${r} 0 0 1 ${cx} ${cy + r}A${half} ${half} 0 0 1 ${cx} ${cy}A${half} ${half} 0 0 0 ${cx} ${cy - r}Z`} fill={yin} />
      <circle cx={cx} cy={cy - half} r={r / 7} fill={yin} />
      <circle cx={cx} cy={cy + half} r={r / 7} fill={yang} />
      <circle cx={cx} cy={cy} r={r} fill="none" stroke={rim} strokeWidth={1.5} />
    </g>
  );
}
