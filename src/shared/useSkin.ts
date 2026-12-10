import { useSyncExternalStore } from "react";
import { getTheme, type ThemeDefinition } from "./themes";

function watch(onChange: () => void): () => void {
  const observer = new MutationObserver(onChange);
  observer.observe(document.documentElement, { attributeFilter: ["data-skin"] });
  return () => observer.disconnect();
}

/** Theme đang áp lên cửa sổ này (Theme Engine ghi vào `data-skin`). */
export function useSkin(): ThemeDefinition {
  const id = useSyncExternalStore(watch, () => document.documentElement.dataset.skin ?? "modern");
  return getTheme(id);
}
