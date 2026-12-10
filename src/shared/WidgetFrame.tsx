import { invoke } from "@tauri-apps/api/core";
import { Minus, Pin } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";

type Props = {
  /** Nội dung đầu widget; chuỗi sẽ thành tiêu đề kéo được. */
  title: ReactNode;
  children: ReactNode;
};

export function WidgetFrame({ title, children }: Props) {
  const [isPinned, setPinned] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    invoke<boolean>("get_pinned").then(setPinned, () => setPinned(false));
  }, []);

  const togglePin = () => {
    const next = !isPinned;
    invoke("set_pinned", { pinned: next }).then(
      () => {
        setPinned(next);
        setError("");
      },
      (e) => setError(String(e)),
    );
  };

  const pinLabel = isPinned ? "Bỏ ghim" : "Ghim trên cùng";

  return (
    // Lề 8px trong suốt để bóng đổ không bị cắt.
    <div className="h-full p-2">
      <div className="flex h-full flex-col overflow-hidden rounded-lg bg-paper shadow-widget">
        <header data-tauri-drag-region className="flex h-10 shrink-0 cursor-move items-center gap-1 border-b border-line bg-surface pr-2 pl-3">
          {typeof title === "string" ? (
            <h1 data-tauri-drag-region className="m-0 min-w-0 flex-1 truncate font-serif text-title font-bold">
              {title}
            </h1>
          ) : (
            <>
              {title}
              <span data-tauri-drag-region className="h-full flex-1" />
            </>
          )}
          <button
            type="button"
            className={`icon-btn ${isPinned ? "bg-navy text-white" : ""}`}
            aria-label={pinLabel}
            title={pinLabel}
            aria-pressed={isPinned}
            onClick={togglePin}
          >
            <Pin size={14} />
          </button>
          <button type="button" className="icon-btn" aria-label="Ẩn widget" title="Ẩn xuống khay hệ thống" onClick={() => invoke("hide_widget").catch((e) => setError(String(e)))}>
            <Minus size={16} />
          </button>
        </header>
        {error && (
          <p role="alert" className="m-0 bg-surface px-3 py-1 text-meta text-red">
            {error}
          </p>
        )}
        <main className="flex min-h-0 flex-1 flex-col">{children}</main>
      </div>
    </div>
  );
}
