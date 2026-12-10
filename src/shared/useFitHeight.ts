import { invoke } from "@tauri-apps/api/core";
import { useLayoutEffect, useRef } from "react";

/** Lề trong suốt trên và dưới thẻ (`p-2`). */
const GUTTERS = 16;

/**
 * Báo chiều cao tự nhiên của thẻ cho Rust. `parts` là các khối xếp dọc không bị
 * cửa sổ ép (phần thân nằm trong vùng cuộn), nên đổi cỡ cửa sổ không làm số đo
 * đổi theo và không sinh vòng lặp.
 */
export function useFitHeight(enabled: boolean) {
  const card = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    const root = card.current;
    if (!enabled || !root) return;
    let sent = 0;
    const parts = () => Array.from(root.children, (child) => (child.tagName === "MAIN" ? (child.firstElementChild ?? child) : child));
    const measure = () => {
      // Dư 1px để làm tròn pixel không làm hiện thanh cuộn.
      const height = Math.ceil(parts().reduce((sum, part) => sum + part.getBoundingClientRect().height, 0)) + GUTTERS + 1;
      if (height === sent) return;
      sent = height;
      invoke("fit_height", { height }).catch(() => {
        sent = 0;
      });
    };
    const sizes = new ResizeObserver(measure);
    const observe = () => {
      sizes.disconnect();
      parts().forEach((part) => sizes.observe(part));
      measure();
    };
    // Dòng báo lỗi có thể hiện ra hoặc biến mất.
    const children = new MutationObserver(observe);
    children.observe(root, { childList: true });
    observe();
    return () => {
      sizes.disconnect();
      children.disconnect();
    };
  }, [enabled]);

  return card;
}
