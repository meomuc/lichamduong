import type { ReactNode } from "react";
import type { ClockFace } from "../shared/types";
import { ClockFrame } from "./ClockFrame";
import { Dial, type FaceProps } from "./Dial";
import { Ink } from "./faces/Ink";
import { InfoPlate } from "./InfoPlate";
import { clockVariables, faceTokens } from "./tokens";
import { useClockInfo, useNow } from "./useClockInfo";

const FACES: Partial<Record<ClockFace, (props: FaceProps) => ReactNode>> = { ink: Ink };

export function App() {
  const now = useNow();
  const { info, error, reload } = useClockInfo(now);

  return (
    <ClockFrame>
      {(drag, settings) => {
        const face = settings?.face ?? "ink";
        const style = clockVariables(faceTokens(face, info?.hour.element ?? "earth"));
        return (
          <div className="clock-root flex min-h-0 flex-1 flex-col gap-2" style={style} data-face={face}>
            <Dial face={FACES[face] ?? Ink} quiet={face === "ink"} hasSecond={settings?.secondHand ?? true} drag={drag} info={info} now={now} />
            <InfoPlate info={info} now={now} error={error} onRetry={reload} />
          </div>
        );
      }}
    </ClockFrame>
  );
}
