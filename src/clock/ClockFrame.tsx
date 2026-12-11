import { invoke } from "@tauri-apps/api/core";
import { useState, type MouseEvent, type ReactNode } from "react";
import type { ClockSettings, WidgetConfig } from "../shared/types";
import { useFitHeight } from "../shared/useFitHeight";
import { useWidgetConfig } from "../shared/useWidgetConfig";

type Props = {
  /** `drag` là giá trị cho `data-tauri-drag-region`; khóa vị trí thì không có. */
  children: (drag: true | undefined, settings: ClockSettings | null, widget: WidgetConfig | null) => ReactNode;
};

/** Khung không viền của đồng hồ: nền trong suốt, độ đậm, menu chuột phải, cao theo nội dung. */
export function ClockFrame({ children }: Props) {
  const { widget, hovered, clock } = useWidgetConfig();
  const [error, setError] = useState("");
  // Đợi đọc xong cấu hình để cửa sổ không co rồi lại giãn lúc mở.
  const card = useFitHeight(clock !== null);
  const opacity = widget ? ((hovered ? widget.hoverOpacity : null) ?? widget.opacity) / 100 : 1;
  const drag = widget?.locked ? undefined : true;

  const openMenu = (event: MouseEvent) => {
    // Ô nhập và thanh trượt giữ menu của hệ thống.
    if (event.target instanceof Element && event.target.closest("input")) return;
    event.preventDefault();
    invoke("show_widget_menu").then(
      () => setError(""),
      (e) => setError(String(e)),
    );
  };

  return (
    // Lề 8px trong suốt để bóng đổ không bị cắt.
    <main ref={card} className="flex h-full flex-col gap-2 p-2" style={{ opacity }} onContextMenu={openMenu}>
      {children(drag, clock, widget)}
      {error && (
        <p role="alert" className="m-0 rounded-md bg-paper px-2 py-1 text-meta text-red">
          {error}
        </p>
      )}
    </main>
  );
}
