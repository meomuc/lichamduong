import { memo, useMemo } from "react";
import type { BaguaOrder, ClockInfo } from "../shared/types";
import { CENTER, point, SIZE, timeText, wheelAngle } from "./geometry";
import { Hands } from "./Hands";
import type { DigitStyle } from "./tokens";

export type FaceProps = { info: ClockInfo | null; now: Date; bagua: BaguaOrder };

type Props = FaceProps & {
  face: (props: FaceProps) => React.ReactNode;
  /** Vành quay riêng của mặt, nằm trên một lớp để không phải vẽ lại cả mặt. */
  wheel?: () => React.ReactNode;
  /** Mặt tối giản chỉ giữ 12 vạch giờ. */
  quiet: boolean;
  hasSecond: boolean;
  /** Thời gian một vòng của kim giờ (ms). */
  hourMs: number;
  asleep: boolean;
  drag: true | undefined;
  digits: DigitStyle;
};

const VIEW = `0 0 ${SIZE} ${SIZE}`;
const LAYER = "pointer-events-none absolute inset-0 size-full";

const Ticks = memo(function Ticks({ quiet }: { quiet: boolean }) {
  return Array.from({ length: 60 }, (_, minute) => {
    const isHour = minute % 5 === 0;
    if (quiet && !isHour) return null;
    const [x1, y1] = point(minute * 6, isHour ? 96 : 101);
    const [x2, y2] = point(minute * 6, 105);
    return <line key={minute} x1={x1} y1={y1} x2={x2} y2={y2} stroke="var(--clock-ink)" strokeWidth={isHour ? 1.8 : 0.7} opacity={isHour ? 0.75 : 0.4} />;
  });
});

/** Mặt tròn: nền và hoa văn đứng yên, kim ở các lớp riêng phía trên. */
export function Dial({ face: Face, wheel: Wheel, quiet, hasSecond, hourMs, asleep, drag, digits, info, now, bagua }: Props) {
  const text = timeText(now);
  // Mặt chỉ đổi theo phút: không dựng lại hàng trăm nét SVG mỗi giây.
  const minute = Math.floor(now.getTime() / 60_000);
  const drawn = useMemo(() => <Face info={info} now={new Date(minute * 60_000)} bagua={bagua} />, [Face, info, minute, bagua]);
  const rim = useMemo(() => Wheel && <Wheel />, [Wheel]);
  return (
    <div data-tauri-drag-region={drag} className={`relative aspect-square w-full shrink-0 overflow-hidden rounded-full shadow-widget ${drag ? "cursor-move" : ""}`}>
      <svg aria-hidden viewBox={VIEW} className={LAYER}>
        <circle cx={CENTER} cy={CENTER} r={159} fill="var(--clock-dial)" stroke="var(--clock-rim)" strokeWidth={2} />
        {drawn}
        <Ticks quiet={quiet} />
      </svg>
      {rim && (
        <svg aria-hidden data-wheel viewBox={VIEW} className={`${LAYER} will-change-transform motion-reduce:transform-none!`} style={{ transform: `rotate(${wheelAngle(now, hasSecond && !asleep)}deg)` }}>
          {rim}
        </svg>
      )}
      {/* Số giờ nằm dưới kim, như ô số trên đồng hồ cơ. */}
      <time dateTime={text} style={digits} className="pointer-events-none absolute inset-x-0 top-[63%] text-center text-[26px] leading-8 lining-nums tabular-nums text-(--clock-ink)">
        {text}
      </time>
      <Hands now={now} hasSecond={hasSecond} hourMs={hourMs} asleep={asleep} />
      <svg aria-hidden viewBox={VIEW} className={LAYER}>
        <circle cx={CENTER} cy={CENTER} r={5} fill="var(--clock-second)" />
        <circle cx={CENTER} cy={CENTER} r={1.8} fill="var(--clock-dial)" />
      </svg>
    </div>
  );
}
