import { useEffect, useRef, type CSSProperties } from "react";
import { HAND_PERIODS, handAngles, handPhases, SECOND_EASING, SIZE } from "./geometry";

const RESYNC_MS = 60_000;

/**
 * Kim giờ và phút chỉ đặt góc, không chạy hoạt ảnh: một hoạt ảnh đang chạy bắt
 * trình duyệt vẽ lại ở mọi khung hình, kể cả khi kim gần như đứng yên.
 */
function Pointer({ hand, angle, d }: { hand: "hour" | "minute"; angle: number; d: string }) {
  return (
    <svg aria-hidden data-hand={hand} viewBox={`0 0 ${SIZE} ${SIZE}`} className="pointer-events-none absolute inset-0 size-full will-change-transform" style={{ transform: `rotate(${angle}deg)` }}>
      <path d={d} fill="var(--clock-ink)" />
    </svg>
  );
}

/** Tỷ lệ theo mặt 320: thân kim từ y=54 đến 190, đối trọng ở y=183, trục quay ở y=160. */
const BOX: CSSProperties = {
  left: `${((SIZE / 2 - 3.5) / SIZE) * 100}%`,
  top: `${(54 / SIZE) * 100}%`,
  width: `${(7 / SIZE) * 100}%`,
  height: `${(136 / SIZE) * 100}%`,
  transformOrigin: `50% ${((SIZE / 2 - 54) / 136) * 100}%`,
};

/** Lớp chỉ rộng bằng cây kim, nên mỗi nhịp chỉ phải ghép lại một dải nhỏ. */
function SecondHand({ asleep }: { asleep: boolean }) {
  const layer = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const element = layer.current;
    // Cửa sổ ẩn hoặc bị che thì không chạy gì.
    if (!element || asleep) return;
    const isStepped = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const spin = element.animate([{ transform: "rotate(0deg)" }, { transform: "rotate(360deg)" }], {
      duration: HAND_PERIODS.second,
      iterations: Infinity,
      easing: isStepped ? "steps(60, end)" : SECOND_EASING,
    });
    // Đặt lại theo giờ máy: đồng hồ hoạt ảnh lệch dần và đứng khi máy ngủ.
    const sync = () => {
      spin.currentTime = handPhases(new Date()).second;
    };
    sync();
    const timer = window.setInterval(sync, RESYNC_MS);
    document.addEventListener("visibilitychange", sync);
    window.addEventListener("focus", sync);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", sync);
      window.removeEventListener("focus", sync);
      spin.cancel();
    };
  }, [asleep]);

  return (
    <div ref={layer} aria-hidden data-hand="second" className="pointer-events-none absolute will-change-transform" style={BOX}>
      <span className="absolute inset-y-0 left-1/2 w-[17%] -translate-x-1/2 bg-(--clock-second)" />
      <span className="absolute top-[92.3%] left-0 aspect-square w-full rounded-full bg-(--clock-second)" />
    </div>
  );
}

type Props = { now: Date; hasSecond: boolean; hourMs: number; asleep?: boolean };

export function Hands({ now, hasSecond, hourMs, asleep = false }: Props) {
  const angles = handAngles(now, hourMs);
  return (
    <>
      <Pointer hand="hour" angle={angles.hour} d="M156.5 172L158 94L160 90L162 94L163.5 172Z" />
      <Pointer hand="minute" angle={angles.minute} d="M157.6 176L158.8 62L160 59L161.2 62L162.4 176Z" />
      {hasSecond && <SecondHand asleep={asleep} />}
    </>
  );
}
