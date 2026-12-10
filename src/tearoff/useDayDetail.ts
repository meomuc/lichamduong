import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import type { DayDetail, DetailEvent } from "../shared/types";
import { useTauriEvent } from "../shared/useSelection";

type Result = { date: string; detail: DayDetail | null; error: string | null };

/**
 * Chi tiết của ngày đang chọn. Backend tự tải khi đổi ngày và phát `day-detail`;
 * ở đây chỉ tự gọi cho lần mở đầu tiên và khi người dùng bấm làm mới.
 */
export function useDayDetail(date: string) {
  const [result, setResult] = useState<Result | null>(null);
  const [isRefreshing, setRefreshing] = useState(false);
  const started = useRef(false);

  useTauriEvent<DetailEvent>("day-detail", (event) => setResult(event));

  const load = (target: string, force: boolean) => {
    setRefreshing(true);
    invoke<DayDetail>("get_day_detail", { date: target, force })
      .then(
        (detail) => setResult({ date: target, detail, error: null }),
        // Làm mới thất bại thì vẫn giữ dữ liệu đang có.
        (e) => setResult((old) => ({ date: target, detail: old?.date === target ? old.detail : null, error: String(e) })),
      )
      .finally(() => setRefreshing(false));
  };

  useEffect(() => {
    if (!date || started.current) return;
    started.current = true;
    load(date, false);
  }, [date]);

  const current = result?.date === date ? result : null;
  return {
    detail: current?.detail ?? null,
    error: current?.error ?? null,
    isLoading: !current,
    isRefreshing,
    refresh: () => load(date, true),
  };
}
