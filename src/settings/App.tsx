import { getCurrentWindow } from "@tauri-apps/api/window";
import { Info, LayoutGrid, Palette, SlidersHorizontal } from "lucide-react";
import { useEffect, useState } from "react";
import { accentShade, applyTheme } from "../shared/theme";
import { getTheme } from "../shared/themes";
import type { WidgetKey } from "../shared/types";
import { useTauriEvent } from "../shared/useSelection";
import { AboutPanel } from "./AboutPanel";
import { parseFocus } from "./focus";
import { AppearancePanel, GeneralPanel, WidgetPanel } from "./panels";
import { useSettings } from "./useSettings";

const TABS = [
  { id: "general", label: "Chung", icon: SlidersHorizontal },
  { id: "widget", label: "Từng widget", icon: LayoutGrid },
  { id: "appearance", label: "Giao diện", icon: Palette },
  { id: "about", label: "Giới thiệu", icon: Info },
] as const;

type Tab = (typeof TABS)[number]["id"];

export function App() {
  const initial = parseFocus(new URLSearchParams(location.search).get("focus"));
  const [tab, setTab] = useState<Tab>(initial?.tab ?? "general");
  const [selected, setSelected] = useState<WidgetKey>(initial?.tab === "widget" ? initial.widget : "calendar");
  const [coffee, setCoffee] = useState(initial?.tab === "about" && initial.coffee);
  const { view, error, change, run, refresh } = useSettings();

  useTauriEvent<string>("settings-focus", (value) => {
    const focus = parseFocus(value);
    if (!focus) return;
    setTab(focus.tab);
    if (focus.tab === "widget") setSelected(focus.widget);
    else setCoffee(focus.coffee);
  });

  const theme = view?.config.appearance.theme;
  const accent = view?.config.appearance.accent;
  const skin = view?.config.appearance.skin;
  useEffect(() => {
    if (!theme || !accent) return;
    // Cài đặt giữ kiểu Mặc định nhưng theo sáng/tối của theme đang chọn.
    const { modes } = getTheme(skin ?? "modern");
    const mode = modes.includes(theme) ? theme : modes[0];
    // Cửa sổ có khung thật nên không trong mờ.
    // Màu nhấn của theme đang dùng, đúng sắc sáng hay tối.
    applyTheme(mode === "glass" ? "light" : mode, accentShade(skin ?? "modern", mode, accent));
    getCurrentWindow()
      .setTheme(mode === "dark" ? "dark" : "light")
      .catch(() => {});
  }, [theme, accent, skin]);

  // Người dùng có thể vừa sửa file bên ngoài.
  useEffect(() => {
    window.addEventListener("focus", refresh);
    return () => window.removeEventListener("focus", refresh);
  }, [refresh]);

  const message = error || view?.error;

  return (
    <div className="flex h-full bg-paper">
      <nav aria-label="Nhóm cài đặt" className="flex w-44 shrink-0 flex-col gap-1 border-r border-line bg-surface p-2">
        {TABS.map(({ id, label, icon: Icon }) => (
          <button
            key={id}
            type="button"
            aria-current={tab === id ? "page" : undefined}
            onClick={() => setTab(id)}
            className={`flex h-8 items-center gap-2 rounded-md px-2 text-left ${tab === id ? "bg-accent font-semibold text-on-accent" : "hover:bg-line"}`}
          >
            <Icon size={16} aria-hidden /> {label}
          </button>
        ))}
      </nav>
      <main className="min-w-0 flex-1 overflow-y-auto px-6 py-4">
        <h1 className="m-0 mb-3 font-serif text-day font-bold">{TABS.find((t) => t.id === tab)?.label}</h1>
        {message && (
          <p role="alert" className="m-0 mb-3 rounded-md border border-red px-3 py-2 break-words text-red">
            {message}
          </p>
        )}
        {!view ? (
          <div className="skeleton h-32" aria-label="Đang tải" />
        ) : tab === "general" ? (
          <GeneralPanel
            view={view}
            change={change}
            onAutostart={(enabled) => run("set_autostart", { enabled })}
            onOpenFile={() => run("open_config_file")}
            onReload={() => run("reload_config")}
          />
        ) : tab === "widget" ? (
          <WidgetPanel config={view.config} selected={selected} onSelect={setSelected} change={change} />
        ) : tab === "appearance" ? (
          <AppearancePanel config={view.config} change={change} />
        ) : (
          <AboutPanel coffee={coffee} onCoffee={setCoffee} />
        )}
      </main>
    </div>
  );
}
