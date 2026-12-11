import { useEffect, useRef, type ReactNode } from "react";
import { CENTER, HAND_PERIODS, handPhases, SIZE, type Hand } from "./geometry";

const RESYNC_MS = 60_000;

/** Một kim trên lớp riêng: chỉ lớp đó được xoay nên không vẽ lại mặt đồng hồ. */
function HandLayer({ hand, period = HAND_PERIODS[hand], children }: { hand: Hand; period?: number; children: ReactNode }) {
  const layer = useRef<SVGSVGElement>(null);

  useEffect(() => {
    const element = layer.current;
    if (!element) return;
    const isStepped = hand === "second" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const spin = element.animate([{ transform: "rotate(0deg)" }, { transform: "rotate(360deg)" }], {
      duration: period,
      iterations: Infinity,
      easing: isStepped ? "steps(60, end)" : "linear",
    });
    // Đặt lại theo giờ máy: đồng hồ hoạt ảnh lệch dần và đứng khi máy ngủ.
    const sync = () => {
      spin.currentTime = handPhases(new Date(), hand === "hour" ? period : undefined)[hand];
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
  }, [hand, period]);

  return (
    <svg ref={layer} aria-hidden data-hand={hand} viewBox={`0 0 ${SIZE} ${SIZE}`} className="pointer-events-none absolute inset-0 size-full will-change-transform">
      {children}
    </svg>
  );
}

export function Hands({ hasSecond, hourMs }: { hasSecond: boolean; hourMs: number }) {
  return (
    <>
      <HandLayer hand="hour" period={hourMs}>
        <path d="M156.5 172L158 94L160 90L162 94L163.5 172Z" fill="var(--clock-ink)" />
      </HandLayer>
      <HandLayer hand="minute">
        <path d="M157.6 176L158.8 62L160 59L161.2 62L162.4 176Z" fill="var(--clock-ink)" />
      </HandLayer>
      {hasSecond && (
        <HandLayer hand="second">
          <path d={`M${CENTER} 190V54`} stroke="var(--clock-second)" strokeWidth={1.2} />
          <circle cx={CENTER} cy={183} r={3.5} fill="var(--clock-second)" />
        </HandLayer>
      )}
    </>
  );
}
