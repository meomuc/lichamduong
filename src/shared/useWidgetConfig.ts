import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";
import { applyTheme } from "./theme";
import type { ClockSettings, Config, ConfigView, WidgetConfig, WidgetKey } from "./types";
import { useTauriEvent } from "./useSelection";

/** Cấu hình của widget đang hiển thị; áp theme và theo dõi hover. */
export function useWidgetConfig(): { key: WidgetKey; widget: WidgetConfig | null; hovered: boolean; clock: ClockSettings | null } {
  const key = getCurrentWindow().label.replace("widget-", "") as WidgetKey;
  const [config, setConfig] = useState<Config | null>(null);
  const [hovered, setHovered] = useState(false);

  useTauriEvent<Config>("config-changed", setConfig);

  useEffect(() => {
    invoke<ConfigView>("get_config").then(
      (view) => setConfig((current) => current ?? view.config),
      // Không đọc được thì giữ giao diện mặc định trong styles.css.
      () => {},
    );
    // Chỉ nghe sự kiện gửi riêng cho cửa sổ này.
    const unlisten = getCurrentWindow().listen<boolean>("hover", (event) => setHovered(event.payload));
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, []);

  const { theme, accent, skin } = config?.appearance ?? {};
  const widget = config?.widgets[key] ?? null;
  const { background = null, textColor = null, fontScale = 100 } = widget ?? {};
  useEffect(() => {
    if (theme && accent) applyTheme(theme, accent, { background, textColor }, skin);
  }, [theme, accent, skin, background, textColor]);

  useEffect(() => {
    document.documentElement.style.setProperty("--font-scale", String(fontScale / 100));
  }, [fontScale]);

  return { key, widget, hovered, clock: config?.clock ?? null };
}
