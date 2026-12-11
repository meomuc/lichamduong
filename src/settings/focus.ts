import type { WidgetKey } from "../shared/types";

/** Chỗ Cài đặt cần mở, theo giá trị Rust gửi sang (`focus_target` trong settings.rs). */
export type Focus = { tab: "widget"; widget: WidgetKey } | { tab: "about"; coffee: boolean };

const WIDGETS: WidgetKey[] = ["calendar", "tearoff", "reminder", "clock"];

export function parseFocus(value: string | null): Focus | null {
  const widget = WIDGETS.find((key) => key === value);
  if (widget) return { tab: "widget", widget };
  if (value === "about" || value === "donate") return { tab: "about", coffee: value === "donate" };
  return null;
}
