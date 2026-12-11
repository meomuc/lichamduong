import { X } from "lucide-react";
import { useRef, useState, type ReactNode } from "react";
import { SettingsGlyph } from "../shared/glyphs";
import type { ClockSettings } from "../shared/types";
import { useSkin } from "../shared/useSkin";
import { ClockFrame } from "./ClockFrame";
import { Dial, type FaceProps } from "./Dial";
import { Bagua } from "./faces/Bagua";
import { Bloc } from "./faces/Bloc";
import { Dharma, DharmaRim } from "./faces/Dharma";
import { Minimal } from "./faces/Minimal";
import { Elements } from "./faces/Elements";
import { Ink } from "./faces/Ink";
import { Mandala } from "./faces/Mandala";
import { Zodiac } from "./faces/Zodiac";
import { LuoPan } from "./faces/LuoPan";
import { InfoPlate } from "./InfoPlate";
import { QuickDrawer } from "./QuickDrawer";
import { hourPeriod } from "./geometry";
import { clockVariables, digitStyle, faceTokens, resolveFace, type RenderedFace } from "./tokens";
import { useAsleep, useClockInfo, useNow } from "./useClockInfo";

const FACES: Record<RenderedFace, (props: FaceProps) => ReactNode> = { minimal: Minimal, bloc: Bloc, ink: Ink, elements: Elements, bagua: Bagua, luopan: LuoPan, mandala: Mandala, zodiac: Zodiac, dharma: Dharma };
const WHEELS: Partial<Record<RenderedFace, () => ReactNode>> = { dharma: DharmaRim };
/** Mặt thoáng chỉ giữ 12 vạch giờ. */
const QUIET: RenderedFace[] = ["minimal", "ink", "dharma"];
const DEFAULTS: ClockSettings = { face: "theme", secondHand: true, bagua: "early", showInfo: false };

export function App() {
  const asleep = useAsleep();
  const now = useNow(asleep);
  const { info, error, reload } = useClockInfo(now);
  const [isOpen, setOpen] = useState(false);
  const gear = useRef<HTMLButtonElement>(null);
  const { id: skin, glyphs } = useSkin();

  const close = () => {
    setOpen(false);
    gear.current?.focus();
  };
  const label = isOpen ? "Đóng cài đặt nhanh" : "Cài đặt nhanh";

  return (
    <ClockFrame>
      {(drag, settings, widget) => {
        const clock = settings ?? DEFAULTS;
        const face = resolveFace(clock.face, skin);
        const style = clockVariables(faceTokens(face, info?.hour.element ?? "earth", clock.face === "theme"));
        return (
          <div className="clock-root group relative flex shrink-0 flex-col gap-2" style={style} data-face={face}>
            <Dial face={FACES[face]} wheel={WHEELS[face]} quiet={QUIET.includes(face)} digits={digitStyle(face)} hasSecond={clock.secondHand} hourMs={hourPeriod(face)} asleep={asleep} drag={drag} info={info} now={now} bagua={clock.bagua} />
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
              {isOpen ? <X size={14} aria-hidden /> : <SettingsGlyph set={glyphs} size={14} />}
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
