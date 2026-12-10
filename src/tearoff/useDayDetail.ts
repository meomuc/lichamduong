import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import type { DayDetail, DetailEvent } from "../shared/types";
import { useTauriEvent } from "../shared/useSelection";
import { stateFor, withDetail, withError, type DetailStore } from "./detailStore";

/**
 * Chi tiết của ngày đang chọn. Backend tự tải khi đổi ngày và phát `day-detail`;
 * ở đây chỉ tự gọi cho lần mở đầu tiên và khi người dùng bấm làm mới.
 */
export function useDayDetail(date: string) {
  const [store, setStore] = useState<DetailStore>({});
  const [isRefreshing, setRefreshing] = useState(false);
  const started = useRef(false);

  useTauriEvent<DetailEvent>("day-detail", ({ date: day, detail, error }) =>
    setStore((old) => (detail ? withDetail(old, day, detail) : withError(old, day, error ?? "Không tải được dữ liệu"))),
  );

  const load = (target: string, force: boolean) => {
    setRefreshing(true);
    invoke<DayDetail>("get_day_detail", { date: target, force })
      .then(
        (detail) => setStore((old) => withDetail(old, target, detail)),
        (e) => setStore((old) => withError(old, target, String(e))),
      )
      .finally(() => setRefreshing(false));
  };

  useEffect(() => {
    if (!date || started.current) return;
    started.current = true;
    load(date, false);
  }, [date]);

  return { ...stateFor(store, date), isRefreshing, refresh: () => load(date, true) };
}
