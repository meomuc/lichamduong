import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";
import type { ClockInfo } from "../shared/types";
import { refreshDelay } from "./geometry";

/** Giờ máy, đổi đúng đầu mỗi giây. */
export function useNow(): Date {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    let timer: number;
    const tick = () => {
      const current = new Date();
      setNow(current);
      timer = window.setTimeout(tick, 1000 - current.getMilliseconds());
    };
    tick();
    return () => window.clearTimeout(timer);
  }, []);
  return now;
}

/** Hỏi Rust khi đổi canh giờ, đổi ngày hoặc sau khi máy thức dậy. */
export function useClockInfo(now: Date): { info: ClockInfo | null; error: string; reload: () => void } {
  const [info, setInfo] = useState<ClockInfo | null>(null);
  const [error, setError] = useState("");
  const deadline = useRef(0);

  const reload = useCallback(() => {
    // Chặn gọi lặp trong lúc đang chờ trả lời.
    deadline.current = Date.now() + 60_000;
    invoke<ClockInfo>("get_clock_info").then(
      (next) => {
        deadline.current = Date.now() + refreshDelay(next.refreshInSeconds);
        setInfo(next);
        setError("");
      },
      (e) => setError(String(e)),
    );
  }, []);

  // So theo giờ máy mỗi giây nên ngủ đông hay chỉnh giờ cũng không bị lỡ mốc.
  useEffect(() => {
    const time = now.getTime();
    if (time >= deadline.current || deadline.current - time > 3 * 3_600_000) reload();
  }, [now, reload]);

  return { info, error, reload };
}
