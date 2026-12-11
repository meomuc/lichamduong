import type { FaceProps } from "../Dial";
import { BAGUA_RINGS, CENTER, point, pointedSector, trigramLines } from "../geometry";

const TRIGRAM_NAMES = ["Càn", "Đoài", "Ly", "Chấn", "Tốn", "Khảm", "Cấn", "Khôn"];

type YaoProps = { lines: boolean[]; y: number; width: number; height: number; gap: number; fill: string };

/** Chồng hào quanh trục giữa; hào đầu nằm dưới cùng (hướng về tâm khi vẽ ở đỉnh). */
function Yao({ lines, y, width, height, gap, fill }: YaoProps) {
  const left = CENTER - width / 2;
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

/** Bát Quái: gỗ mun, nét vàng đồng; kim giờ chỉ một quái, quẻ của giờ ở giữa. */
export function Bagua({ info, now, bagua }: FaceProps) {
  const pointed = pointedSector(now);
  const [x1, y1] = point(pointed * 45 - 22.5, 119);
  const [x2, y2] = point(pointed * 45 + 22.5, 119);
  return (
    <g>
      {/* Vân gỗ rất mờ. */}
      {Array.from({ length: 13 }, (_, i) => 20 + i * 11).map((r) => (
        <ellipse key={r} cx={CENTER - 6} cy={CENTER + 4} rx={r} ry={r * 0.93} fill="none" stroke="var(--clock-ink)" strokeWidth={0.6} opacity={0.03} />
      ))}
      <circle cx={CENTER} cy={CENTER} r={153} fill="none" stroke="var(--clock-rim)" strokeWidth={0.75} />
      <circle cx={CENTER} cy={CENTER} r={119} fill="none" stroke="var(--clock-rim)" strokeWidth={0.75} opacity={0.7} />
      <path d={`M${CENTER} ${CENTER}L${x1} ${y1}A119 119 0 0 1 ${x2} ${y2}Z`} fill="var(--clock-accent)" opacity={0.1} />
      {BAGUA_RINGS[bagua].map((number, index) => (
        <g key={number} data-trigram={TRIGRAM_NAMES[number - 1]} data-active={index === pointed || undefined} transform={`rotate(${index * 45} ${CENTER} ${CENTER})`} opacity={index === pointed ? 1 : 0.5}>
          <Yao lines={trigramLines(number)} y={24} width={28} height={3.2} gap={3} fill="var(--clock-accent)" />
        </g>
      ))}
      {info && (
        <g textAnchor="middle" className="font-serif">
          <Yao lines={info.hexagram.lines} y={90} width={30} height={2.6} gap={2.2} fill="var(--clock-ink)" />
          <text x={CENTER} y={124} fontSize={14} fill="var(--clock-ink)">
            {info.hexagram.name}
          </text>
          <text x={CENTER} y={249} fontSize={12} fill="var(--clock-muted)">
            {info.hexagram.meaning}
          </text>
        </g>
      )}
    </g>
  );
}
