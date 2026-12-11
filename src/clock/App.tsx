import { Settings2, X } from "lucide-react";
import { useRef, useState, type ReactNode } from "react";
import type { ClockFace, ClockSettings } from "../shared/types";
import { ClockFrame } from "./ClockFrame";
import { Dial, type FaceProps } from "./Dial";
import { Bagua } from "./faces/Bagua";
import { Elements } from "./faces/Elements";
import { Ink } from "./faces/Ink";
import { LuoPan } from "./faces/LuoPan";
import { InfoPlate } from "./InfoPlate";
import { QuickDrawer } from "./QuickDrawer";
import { clockVariables, faceTokens } from "./tokens";
import { useClockInfo, useNow } from "./useClockInfo";

const FACES: Record<ClockFace, (props: FaceProps) => ReactNode> = { ink: Ink, elements: Elements, bagua: Bagua, luopan: LuoPan };
const DEFAULTS: ClockSettings = { face: "ink", secondHand: true, bagua: "early", showInfo: false };

export function App() {
  const now = useNow();
  const { info, error, reload } = useClockInfo(now);
  const [isOpen, setOpen] = useState(false);
  const gear = useRef<HTMLButtonElement>(null);

  const close = () => {
    setOpen(false);
    gear.current?.focus();
  };
  const label = isOpen ? "Đóng cài đặt nhanh" : "Cài đặt nhanh";

  return (
    <ClockFrame>
      {(drag, settings, widget) => {
        const clock = settings ?? DEFAULTS;
        const style = clockVariables(faceTokens(clock.face, info?.hour.element ?? "earth"));
        return (
          <div className="clock-root group relative flex shrink-0 flex-col gap-2" style={style} data-face={clock.face}>
            <Dial face={FACES[clock.face]} quiet={clock.face === "ink"} hasSecond={clock.secondHand} drag={drag} info={info} now={now} bagua={clock.bagua} />
            {/* Góc ngoài mặt tròn; chỉ hiện khi rê chuột, dùng bàn phím hoặc đang mở. */}
            <button
              ref={gear}
              type="button"
              aria-label={label}
              title={label}
              aria-expanded={isOpen}
              onClick={() => (isOpen ? close() : setOpen(true))}
              className={`absolute top-0 right-0 flex size-7 items-center justify-center rounded-full border border-(--clock-rim) bg-(--clock-dial) text-(--clock-ink) group-hover:opacity-100 focus-visible:opacity-100 focus-visible:outline-2 focus-visible:outline-(--clock-accent) ${isOpen ? "opacity-100" : "opacity-0"}`}
            >
              {isOpen ? <X size={14} aria-hidden /> : <Settings2 size={14} aria-hidden />}
            </button>
            {isOpen && <QuickDrawer settings={clock} opacity={widget?.opacity ?? 100} onClose={close} />}
            {!isOpen && clock.showInfo && (
              <div className="flex h-34 flex-col">
                <InfoPlate info={info} now={now} error={error} onRetry={reload} />
              </div>
            )}
          </div>
        );
      }}
    </ClockFrame>
  );
}
