type Props = { lines: boolean[]; cx: number; y: number; width: number; height: number; gap: number; fill: string; split?: number };

/** Chồng hào có tâm tại (`cx`, `y`); hào đầu nằm dưới cùng (hướng về tâm khi vẽ ở đỉnh). Hào âm đứt giữa. */
export function Yao({ lines, cx, y, width, height, gap, fill, split = width * 0.2 }: Props) {
  const left = cx - width / 2;
  const half = (width - split) / 2;
  return lines.map((isYang, index) => {
    const top = y + ((lines.length - 1) / 2 - index) * (height + gap) - height / 2;
    return isYang ? (
      <rect key={index} x={left} y={top} width={width} height={height} fill={fill} />
    ) : (
      <g key={index} fill={fill}>
        <rect x={left} y={top} width={half} height={height} />
        <rect x={left + half + split} y={top} width={half} height={height} />
      </g>
    );
  });
}
