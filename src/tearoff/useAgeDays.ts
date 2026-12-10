import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import type { Config, ConfigView } from "../shared/types";
import { useTauriEvent } from "../shared/useSelection";
import { ageKey, ageStatus, type AgeEntry, type AgeMonth } from "./ageStore";

/** Ngày sinh trong cài đặt; chỉ dùng để biết khi nào phải tra lại. */
function useBirthDate(): string | null | undefined {
  const [birth, setBirth] = useState<string | null>();
  useTauriEvent<Config>("config-changed", (config) => setBirth(config.general.birthDate));
  useEffect(() => {
    invoke<ConfigView>("get_config").then(
      (view) => setBirth((current) => (current === undefined ? view.config.general.birthDate : current)),
      () => setBirth(null),
    );
  }, []);
  return birth;
}

/** Ngày theo tuổi của tháng `YYYY-MM`. Mục đang gập thì không tra cứu. */
export function useAgeDays(month: string, isActive: boolean) {
  const birth = useBirthDate();
  const [store, setStore] = useState<Record<string, AgeEntry>>({});
  const key = birth && isActive && month ? ageKey(birth, month) : "";

  const load = useCallback((target: string) => {
    const [year, number] = target.split("|")[1].split("-").map(Number);
    // Bỏ lỗi cũ để hiện trạng thái đang tải khi thử lại.
    setStore((old) => ({ ...old, [target]: { data: old[target]?.data } }));
    invoke<AgeMonth | null>("get_age_days", { year, month: number, force: false }).then(
      (data) => data && setStore((old) => ({ ...old, [target]: { data } })),
      (e) => setStore((old) => ({ ...old, [target]: { data: old[target]?.data, error: String(e) } })),
    );
  }, []);

  useEffect(() => {
    if (key) load(key);
  }, [key, load]);

  const entry = key ? store[key] : undefined;
  return { status: ageStatus(birth, entry), data: entry?.data, error: entry?.error ?? "", retry: () => key && load(key) };
}
