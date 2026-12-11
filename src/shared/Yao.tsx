type Props = { lines: boolean[]; cx: number; y: number; width: number; height: number; gap: number; fill: string };

/** Chồng hào có tâm tại (`cx`, `y`); hào đầu nằm dưới cùng (hướng về tâm khi vẽ ở đỉnh). Hào âm đứt giữa. */
export function Yao({ lines, cx, y, width, height, gap, fill }: Props) {
  const left = cx - width / 2;
  return lines.map((isYang, index) => {
    const top = y + ((lines.length - 1) / 2 - index) * (height + gap) - height / 2;
    return isYang ? (
      <rect key={index} x={left} y={top} width={width} height={height} fill={fill} />
    ) : (
      <g key={index} fill={fill}>
        <rect x={left} y={top} width={width * 0.4} height={height} />
        <rect x={left + width * 0.6} y={top} width={width * 0.4} height={height} />
      </g>
    );
  });
}
