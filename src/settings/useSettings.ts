import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useMemo, useState } from "react";
import type { Config, ConfigView } from "../shared/types";
import { useTauriEvent } from "../shared/useSelection";
import { latestSender, merge, type Patch } from "./latest";

/**
 * Cấu hình cho cửa sổ Cài đặt. Điều khiển đổi ngay trên màn hình, sau đó đối
 * chiếu lại với backend khi đã gửi xong.
 */
export function useSettings() {
  const [view, setView] = useState<ConfigView | null>(null);
  const [error, setError] = useState("");

  const refresh = useCallback(() => {
    invoke<ConfigView>("get_config").then(setView, (e) => setError(String(e)));
  }, []);

  const sender = useMemo(
    () =>
      latestSender(
        (patch) => invoke("update_config", { patch }),
        (failure) => {
          setError(failure);
          refresh();
        },
      ),
    [refresh],
  );

  useEffect(refresh, [refresh]);

  useTauriEvent<Config>("config-changed", (config) => {
    // Đang gửi dở thì giá trị trên màn hình mới hơn.
    if (!sender.busy()) setView((current) => current && { ...current, config });
  });

  const change = (patch: Patch) => {
    setView((current) => current && { ...current, config: merge(current.config, patch) });
    sender.push(patch);
  };

  const run = (command: string, args?: Record<string, unknown>) => {
    invoke(command, args).then(
      () => {
        setError("");
        refresh();
      },
      (e) => {
        setError(String(e));
        refresh();
      },
    );
  };

  return { view, error, change, run, refresh };
}
