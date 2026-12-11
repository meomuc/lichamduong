import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { Config, ConfigView, ObservanceGroup, Shown } from "./types";
import { useTauriEvent } from "./useSelection";

/** Nhóm ngày lễ nào hiện ở đâu; `null` khi chưa đọc được cài đặt. */
export function useObservanceSettings(): Record<ObservanceGroup, Shown> | null {
  const [shown, setShown] = useState<Record<ObservanceGroup, Shown> | null>(null);

  useTauriEvent<Config>("config-changed", (config) => setShown(config.general.observances));

  useEffect(() => {
    invoke<ConfigView>("get_config").then(
      (view) => setShown((current) => current ?? view.config.general.observances),
      // Không đọc được thì chỉ thiếu phần ngày lễ, lịch vẫn dùng được.
      () => {},
    );
  }, []);

  return shown;
}
