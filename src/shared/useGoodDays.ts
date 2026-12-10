import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import { indexByDate, isPending, statusOf, type GoodDay, type MonthStore } from "./goodDays";

/** Ngày tốt của các tháng `YYYY-MM`. Rust giữ cache nên gọi lại rất rẻ. */
export function useGoodDays(months: string[]) {
  const [store, setStore] = useState<MonthStore>({});
  const key = months.join(",");

  const load = useCallback((list: string[], force: boolean) => {
    for (const month of list) {
      const [year, number] = month.split("-").map(Number);
      // Bỏ lỗi cũ để hiện trạng thái đang tải khi thử lại.
      setStore((old) => ({ ...old, [month]: { days: old[month]?.days, pending: true } }));
      invoke<{ days: GoodDay[] }>("get_good_days", { year, month: number, force }).then(
        (result) => setStore((old) => ({ ...old, [month]: { days: result.days } })),
        (e) => setStore((old) => ({ ...old, [month]: { days: old[month]?.days, error: String(e) } })),
      );
    }
  }, []);

  useEffect(() => {
    if (key) load(key.split(","), false);
  }, [key, load]);

  return {
    days: indexByDate(store, months),
    ...statusOf(store, months),
    isPending: isPending(store, months),
    retry: () => load(months, false),
    refresh: () => load(months, true),
  };
}
