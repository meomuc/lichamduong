import { invoke } from "@tauri-apps/api/core";
import { Minus, Pin } from "lucide-react";
import { useState, type MouseEvent, type ReactNode } from "react";
import { useFitHeight } from "./useFitHeight";
import { useWidgetConfig } from "./useWidgetConfig";

type Props = {
  /** Nội dung đầu widget; chuỗi sẽ thành tiêu đề kéo được. */
  title: ReactNode;
  children: ReactNode;
  /** Đầu widget thành gáy lịch xé: tiêu đề chỉ còn cho trình đọc màn hình. */
  binding?: boolean;
};

export function WidgetFrame({ title, children, binding = false }: Props) {
  const { key, widget, hovered } = useWidgetConfig();
  const [error, setError] = useState("");

  const isAuto = widget?.autoHeight ?? false;
  const card = useFitHeight(isAuto);
  const isPinned = widget?.layer === "top";
  // Khóa vị trí: bỏ vùng kéo.
  const drag = widget?.locked ? undefined : true;
  const opacity = widget ? ((hovered ? widget.hoverOpacity : null) ?? widget.opacity) / 100 : 1;

  const run = (command: string, args?: Record<string, unknown>) =>
    invoke(command, args).then(
      () => setError(""),
      (e) => setError(String(e)),
    );

  const togglePin = () => run("update_config", { patch: { widgets: { [key]: { layer: isPinned ? "normal" : "top" } } } });

  const openMenu = (event: MouseEvent) => {
    // Ô nhập giữ menu sao chép/dán của hệ thống.
    if (event.target instanceof Element && event.target.closest("input, textarea")) return;
    event.preventDefault();
    void run("show_widget_menu");
  };

  const pinLabel = isPinned ? "Bỏ ghim" : "Ghim trên cùng";

  return (
    // Lề 8px trong suốt để bóng đổ không bị cắt.
    <div className="h-full p-2" style={{ opacity }} onContextMenu={openMenu}>
      <div
        ref={card}
        data-auto-height={isAuto || undefined}
        className={`widget-card flex flex-col overflow-hidden rounded-lg bg-paper shadow-widget ${isAuto ? "max-h-full" : "h-full"}`}
      >
        <header
          data-tauri-drag-region={drag}
          className={`${binding ? "widget-binding bg-surface" : "widget-header ruled border-b border-line bg-header"} flex h-10 shrink-0 items-center gap-1 pr-2 pl-3 ${drag ? "cursor-move" : ""}`}
        >
          {binding ? (
            <>
              <h1 className="sr-only">{title}</h1>
              {/* Ghim bấm gáy; không nhận chuột để cả thanh vẫn kéo được. */}
              <div aria-hidden className="pointer-events-none flex flex-1 justify-center gap-12 pl-14">
                <span className="h-1 w-8 rounded-full bg-edge" />
                <span className="h-1 w-8 rounded-full bg-edge" />
              </div>
            </>
          ) : typeof title === "string" ? (
            <h1 data-tauri-drag-region={drag} className="m-0 min-w-0 flex-1 truncate font-serif text-title font-bold">
              {title}
            </h1>
          ) : (
            <>
              {title}
              <span data-tauri-drag-region={drag} className="h-full flex-1" />
            </>
          )}
          <button
            type="button"
            className={`icon-btn ${isPinned ? "bg-accent text-on-accent" : ""}`}
            aria-label={pinLabel}
            title={pinLabel}
            aria-pressed={isPinned}
            onClick={togglePin}
          >
            <Pin size={14} />
          </button>
          <button type="button" className="icon-btn" aria-label="Ẩn widget" title="Ẩn xuống khay hệ thống" onClick={() => run("hide_widget")}>
            <Minus size={16} />
          </button>
        </header>
        {error && (
          <p role="alert" className="m-0 bg-surface px-3 py-1 text-meta text-red">
            {error}
          </p>
        )}
        {/* Chiều cao tự động: thân giữ cỡ tự nhiên, quá màn hình thì cuộn. */}
        <main className={isAuto ? "min-h-0 overflow-y-auto" : "flex min-h-0 flex-1 flex-col"}>
          <div className={isAuto ? "flex flex-col" : "contents"}>{children}</div>
        </main>
      </div>
    </div>
  );
}
