import { invoke } from "@tauri-apps/api/core";
import { Minus, Pin, PinOff } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";

type Props = {
  title: string;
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
    <div className="flex h-full flex-col overflow-hidden rounded-[14px] border border-line bg-paper">
      <header data-tauri-drag-region className="flex h-9 shrink-0 cursor-move items-center gap-1 border-b border-line bg-surface pr-1 pl-3">
        <span data-tauri-drag-region className="flex-1 truncate font-serif text-[15px] font-bold">
          {title}
        </span>
        <button type="button" className="icon-btn" aria-label={pinLabel} title={pinLabel} aria-pressed={isPinned} onClick={togglePin}>
          {isPinned ? <PinOff size={16} /> : <Pin size={16} />}
        </button>
        <button type="button" className="icon-btn" aria-label="Ẩn widget" title="Ẩn xuống khay hệ thống" onClick={() => invoke("hide_widget").catch((e) => setError(String(e)))}>
          <Minus size={16} />
        </button>
      </header>
      {error && (
        <p role="alert" className="m-0 bg-surface px-3 py-1 text-[11px] text-red">
          {error}
        </p>
      )}
      <main className="flex min-h-0 flex-1 flex-col">{children}</main>
    </div>
  );
}
