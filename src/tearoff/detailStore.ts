import type { DayDetail } from "../shared/types";

type Entry = { detail: DayDetail | null; error: string | null };

/** Kết quả lưu theo từng ngày, nên câu trả lời đến muộn không đè ngày khác. */
export type DetailStore = Readonly<Record<string, Entry>>;

export const withDetail = (store: DetailStore, date: string, detail: DayDetail): DetailStore => ({
  ...store,
  [date]: { detail, error: null },
});

/** Giữ dữ liệu đang có khi làm mới thất bại. */
export const withError = (store: DetailStore, date: string, error: string): DetailStore => ({
  ...store,
  [date]: { detail: store[date]?.detail ?? null, error },
});

export function stateFor(store: DetailStore, date: string): Entry & { isLoading: boolean } {
  const entry = store[date];
  return { detail: entry?.detail ?? null, error: entry?.error ?? null, isLoading: !entry };
}
