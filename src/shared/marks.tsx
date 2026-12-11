/**
 * Ký hiệu đánh dấu trên lịch. Theme chỉ khai tên hình (`ThemeDefinition.marks`),
 * thành phần lấy tên từ theme đang dùng rồi vẽ, không cần biết đó là theme nào.
 * Mỗi theme dùng hình khác nhau, không chỉ khác màu.
 */
import { ChevronRight, Diamond, Droplet, Flag, Star, X } from "lucide-react";
import type { MarkSet } from "./themes";

type Mark = { size?: number; className?: string };

const RINGS: Record<MarkSet["selected"], string> = {
  circle: "text-accent",
  pencil: "text-red",
  brush: "text-ink",
  octagon: "text-gold",
};
const TODAY: Record<MarkSet["today"], string> = {
  dashed: "text-gold",
  underline: "text-red",
  dot: "text-red",
  "dashed-octagon": "text-gold",
};
const REMINDER: Record<MarkSet["reminder"], string> = {
  dot: "text-gold",
  flag: "text-red",
  drop: "text-ink",
  bead: "text-gold",
};

const OCTAGON = "13,1.5 27,1.5 38.5,13 38.5,27 27,38.5 13,38.5 1.5,27 1.5,13";
const LINE = { fill: "none", stroke: "currentColor", vectorEffect: "non-scaling-stroke" } as const;

/** Vòng của ngày đang chọn, vẽ trong khung 40×40. */
export function RingShape({ shape }: { shape: MarkSet["selected"] }) {
  if (shape === "pencil") return <path {...LINE} strokeWidth={1.6} strokeLinecap="round" d="M31 6.5C22 0.5 6 3 2.5 17C0.5 30 11 39 22 38.5C34 38 40 29 38 17.5C36.5 8 27 2 14 4.5" />;
  if (shape === "brush") {
    return (
      <>
        <path {...LINE} strokeWidth={3.2} strokeLinecap="round" d="M27 3.5C36 7.5 40 17 38 26C35.5 35.5 24 40.5 14 37.5C4.5 34 0 24 2.5 14.5C4 9 8 4.5 13 3" />
        <path {...LINE} strokeWidth={1} strokeLinecap="round" d="M13 3C15.5 1.8 18 1.4 20.5 1.6" />
      </>
    );
  }
  if (shape === "octagon") return <polygon {...LINE} strokeWidth={2} points={OCTAGON} />;
  return <circle {...LINE} strokeWidth={2} cx="20" cy="20" r="19" />;
}

/** Dấu hôm nay, vẽ trong khung 40×40. */
export function TodayShape({ shape }: { shape: MarkSet["today"] }) {
  if (shape === "underline") return <path {...LINE} strokeWidth={1.4} strokeLinecap="round" d="M9 37.2H31M11 40H29" />;
  if (shape === "dot") return <circle fill="currentColor" cx="20" cy="38" r="2.4" />;
  if (shape === "dashed-octagon") return <polygon {...LINE} strokeWidth={1.6} strokeDasharray="4 3" points={OCTAGON} />;
  return <circle {...LINE} strokeWidth={2} strokeDasharray="4 3" cx="20" cy="20" r="19" />;
}

/** Nét vẽ của ngày đang chọn và hôm nay, phủ kín ô ngày. */
export function DayRing({ marks, isSelected, isToday }: { marks: MarkSet; isSelected: boolean; isToday: boolean }) {
  // Vòng đứt trùng chỗ với vòng chọn nên nhường; gạch chân và chấm thì hiện cùng.
  const hasToday = isToday && !(isSelected && (marks.today === "dashed" || marks.today === "dashed-octagon"));
  const ring = isSelected ? RINGS[marks.selected] : isToday ? "text-transparent" : "text-transparent group-hover:text-edge group-active:text-accent";
  return (
    <svg viewBox="0 0 40 40" className="pointer-events-none absolute inset-0 size-full overflow-visible" aria-hidden>
      <g className={ring}>
        <RingShape shape={marks.selected} />
      </g>
      {hasToday && (
        <g className={TODAY[marks.today]}>
          <TodayShape shape={marks.today} />
        </g>
      )}
    </svg>
  );
}

/** Đường viền hoa `petals` cánh tròn quanh tâm (12, 12); `waist` là độ sâu khe giữa hai cánh. */
function blossom(petals: number, waist: number, bulge: number): string {
  const at = (i: number) => {
    const angle = (i / petals) * 2 * Math.PI - Math.PI / 2 - Math.PI / petals;
    return `${(12 + waist * Math.cos(angle)).toFixed(2)} ${(12 + waist * Math.sin(angle)).toFixed(2)}`;
  };
  const arcs = Array.from({ length: petals }, (_, i) => `A${bulge} ${bulge} 0 1 1 ${at(i + 1)}`).join("");
  return `M${at(0)}${arcs}Z`;
}

/** Ít cánh và khe sâu để còn nhận ra ở cỡ 10px. */
const FLOWER = blossom(4, 4.2, 4);
const PLUM = blossom(5, 5, 3.6);

/** Ngày tốt: hình đặc cho hạng cao nhất, hình rỗng cho các hạng còn lại. */
export function GoodShape({ shape, isTop, size = 10, className }: Mark & { shape: MarkSet["good"]; isTop: boolean }) {
  const look = { size, className, fill: isTop ? "currentColor" : "none", strokeWidth: 2.5, "aria-hidden": true };
  if (shape === "star") return <Star {...look} />;
  if (shape === "diamond") return <Diamond {...look} />;
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" className={className} fill={look.fill} stroke="currentColor" strokeWidth={2.2} strokeLinejoin="round" aria-hidden>
      <path d={shape === "flower" ? FLOWER : PLUM} />
    </svg>
  );
}

export function BadShape({ shape, size = 9, className }: Mark & { shape: MarkSet["bad"] }) {
  if (shape === "cross") return <X size={size} strokeWidth={3.5} className={className} aria-hidden />;
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" className={className} aria-hidden>
      {shape === "slash" && <path d="M3 21C8 17 13 10 21 3" fill="none" stroke="currentColor" strokeWidth={4.5} strokeLinecap="round" />}
      {shape === "stroke" && <path d="M2 4C10 6 18 13 22 22C14 18 6 12 2 4Z" fill="currentColor" stroke="currentColor" strokeWidth={1.5} strokeLinejoin="round" />}
      {shape === "yao" && <path d="M2 9H10V15H2ZM14 9H22V15H14Z" fill="currentColor" />}
    </svg>
  );
}

/**
 * Dấu trước tiêu đề mục. `isFold`: mục gập được, dấu xoay khi mở (xem `.fold` trong styles.css).
 * Tiêu đề không gập được thì bỏ mũi tên của theme mặc định.
 */
export function SectionShape({ shape, isFold }: { shape: MarkSet["section"]; isFold: boolean }) {
  if (shape === "chevron") return isFold ? <ChevronRight size={14} className="fold shrink-0 text-muted" aria-hidden /> : null;
  return (
    <svg width={12} height={12} viewBox="0 0 12 12" className={`fold fold-${shape} shrink-0 ${shape === "trigram" ? "text-gold" : "text-red"}`} aria-hidden>
      {shape === "tab" && <path d="M2 1H10V11L6 8L2 11Z" fill="currentColor" />}
      {shape === "seal" && (
        <>
          <rect x="1.5" y="1.5" width="9" height="9" rx="1" fill="currentColor" />
          <rect x="3.5" y="3.5" width="5" height="5" fill="none" stroke="var(--color-paper)" strokeWidth="0.8" />
        </>
      )}
      {shape === "trigram" && <path d="M1 1.5H11V3H1ZM1 5.25H5V6.75H1ZM7 5.25H11V6.75H7ZM1 9H11V10.5H1Z" fill="currentColor" />}
    </svg>
  );
}

export function ReminderShape({ shape, size = 8, className }: Mark & { shape: MarkSet["reminder"] }) {
  const look = `${REMINDER[shape]} ${className ?? ""}`;
  if (shape === "flag") return <Flag size={size} fill="currentColor" strokeWidth={2.5} className={look} aria-hidden />;
  if (shape === "drop") return <Droplet size={size} fill="currentColor" className={look} aria-hidden />;
  return (
    <svg width={size} height={size} viewBox="0 0 8 8" className={look} aria-hidden>
      {shape === "dot" && <circle cx="4" cy="4" r="2" fill="currentColor" />}
      {shape === "bead" && (
        <>
          <circle cx="4" cy="4" r="3.2" fill="none" stroke="currentColor" strokeWidth="1" />
          <circle cx="4" cy="4" r="1.4" fill="currentColor" />
        </>
      )}
    </svg>
  );
}
