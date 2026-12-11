import type { FaceProps } from "../Dial";
import { arcPath, BRANCHES, branchTurn, CENTER, point } from "../geometry";

const TERMS = [
  "Xuân Phân", "Thanh Minh", "Cốc Vũ", "Lập Hạ", "Tiểu Mãn", "Mang Chủng", "Hạ Chí", "Tiểu Thử",
  "Đại Thử", "Lập Thu", "Xử Thử", "Bạch Lộ", "Thu Phân", "Hàn Lộ", "Sương Giáng", "Lập Đông",
  "Tiểu Tuyết", "Đại Tuyết", "Đông Chí", "Tiểu Hàn", "Đại Hàn", "Lập Xuân", "Vũ Thủy", "Kinh Trập",
];

/** La Kinh: vòng tiết khí và vòng 12 chi quay theo thời gian; chỉ trục hiện tại được làm rõ. */
export function LuoPan({ info, now }: FaceProps) {
  const sun = info?.sunDegrees ?? 0;
  return (
    <g textAnchor="middle" dominantBaseline="central">
      <g transform={`rotate(${-sun} ${CENTER} ${CENTER})`}>
        {TERMS.map((name, index) => {
          const isCurrent = index === info?.termIndex;
          const [x1, y1] = point(index * 15, 130);
          const [x2, y2] = point(index * 15, 157);
          return (
            <g key={name}>
              <line x1={x1} y1={y1} x2={x2} y2={y2} stroke="var(--clock-rim)" strokeWidth={0.6} opacity={0.6} />
              <g data-term={name} data-active={isCurrent || undefined} transform={`rotate(${index * 15 + 7.5} ${CENTER} ${CENTER})`} opacity={isCurrent ? 1 : 0.45} fill={isCurrent ? "var(--clock-accent)" : "var(--clock-ink)"}>
                {name.split(" ").map((word, line) => (
                  <text key={word} x={CENTER} y={12 + line * 10} fontSize={8.5} fontWeight={isCurrent ? 700 : 400}>
                    {word}
                  </text>
                ))}
              </g>
            </g>
          );
        })}
      </g>
      <circle cx={CENTER} cy={CENTER} r={130} fill="none" stroke="var(--clock-rim)" strokeWidth={0.75} />
      <g transform={`rotate(${branchTurn(now)} ${CENTER} ${CENTER})`} className="font-serif">
        {BRANCHES.map((name, index) => {
          const isCurrent = index === info?.hour.branch;
          return (
            <g key={name}>
              {isCurrent && <path d={arcPath(index * 30 - 14, index * 30 + 14, 119)} fill="none" stroke="var(--clock-accent)" strokeWidth={20} opacity={0.18} />}
              <g data-branch={name} data-active={isCurrent || undefined} transform={`rotate(${index * 30} ${CENTER} ${CENTER})`} opacity={isCurrent ? 1 : 0.55}>
                <text x={CENTER} y={CENTER - 119} fontSize={isCurrent ? 13 : 11} fontWeight={isCurrent ? 700 : 400} fill={isCurrent ? "var(--clock-accent)" : "var(--clock-ink)"}>
                  {name}
                </text>
              </g>
            </g>
          );
        })}
      </g>
      <circle cx={CENTER} cy={CENTER} r={108} fill="none" stroke="var(--clock-rim)" strokeWidth={0.75} opacity={0.8} />
      {/* Vạch chỉ cố định ở đỉnh: giờ và tiết khí hiện tại nằm dưới nó. */}
      <path d={`M${CENTER - 6} 0H${CENTER + 6}L${CENTER} 10Z`} fill="var(--clock-second)" />
      {info && (
        <text x={CENTER} y={106} fontSize={13} fill="var(--clock-accent)" className="font-serif">
          {info.hour.lucky ? "Hoàng Đạo" : "Hắc Đạo"}
        </text>
      )}
    </g>
  );
}
