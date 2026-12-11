import { invoke } from "@tauri-apps/api/core";
import { AlarmClockOff, Clock } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { formatDate, weekdayName } from "../shared/dates";
import { BellGlyph } from "../shared/glyphs";
import { applyTheme } from "../shared/theme";
import type { ConfigView } from "../shared/types";
import { useTauriEvent } from "../shared/useSelection";
import { useSkin } from "../shared/useSkin";

type AlarmItem = { id: string; date: string; offset: number; lead: string; title: string; time: string; note: string; lunarDay: number; lunarMonth: number; lunarLeap: boolean };

/** Khóa nút lúc mới hiện để phím đang gõ dở không tắt nhầm. */
const GRACE_MS = 1000;

const dismiss = (id: string) => invoke("dismiss_alarm", { id });

const when = (item: AlarmItem) => `${weekdayName(item.date)}, ${formatDate(item.date)} · âm ${item.lunarDay}/${item.lunarMonth}${item.lunarLeap ? " nhuận" : ""}`;

const keyOf = (item: AlarmItem) => `${item.id}-${item.date}-${item.time}-${item.offset}`;

function useAlarm() {
  const [items, setItems] = useState<AlarmItem[]>([]);
  useTauriEvent<AlarmItem[]>("alarm-changed", setItems);
  useEffect(() => {
    invoke<AlarmItem[]>("get_alarm").then(setItems, () => {});
    invoke<ConfigView>("get_config").then(
      // Cửa sổ báo cần đọc rõ nên không dùng chế độ trong mờ.
      ({ config: { appearance } }) => applyTheme(appearance.theme === "glass" ? "light" : appearance.theme, appearance.accent, undefined, appearance.skin),
      () => {},
    );
  }, []);
  return items;
}

function Single({ item }: { item: AlarmItem }) {
  return (
    <div className="text-center">
      <p className="m-0 font-serif text-display font-bold text-accent tabular-nums">{item.time}</p>
      <h1 id="alarm-title" className="m-0 font-serif text-day font-bold break-words">
        {item.title}
      </h1>
      {item.lead && <p className="m-0 mt-1 font-semibold first-letter:uppercase">{item.lead}</p>}
      <p className="m-0 mt-1 text-muted">{when(item)}</p>
      {item.note && <p className="m-0 mt-3 max-h-40 overflow-y-auto border-t border-line pt-3 text-left break-words whitespace-pre-wrap">{item.note}</p>}
    </div>
  );
}

function Several({ items, locked }: { items: AlarmItem[]; locked: boolean }) {
  return (
    <>
      <h1 id="alarm-title" className="m-0 font-serif text-day font-bold">
        {items.length} nhắc nhở
      </h1>
      <ul className="m-0 mt-2 max-h-[50vh] list-none overflow-y-auto p-0">
        {items.map((item) => (
          <li key={keyOf(item)} className="flex items-center gap-3 border-t border-line py-2">
            <b className="font-serif text-day text-accent tabular-nums">{item.time}</b>
            <span className="min-w-0 flex-1">
              <span className="block font-semibold break-words">{item.title}</span>
              {item.lead && <span className="block text-meta first-letter:uppercase">{item.lead}</span>}
              {item.note && <span className="block text-meta break-words text-muted">{item.note}</span>}
            </span>
            <button type="button" className="btn btn-sm" aria-label={`Tắt: ${item.title}`} disabled={locked} onClick={() => void dismiss(item.id)}>
              Tắt
            </button>
          </li>
        ))}
      </ul>
    </>
  );
}

export function App() {
  const items = useAlarm();
  const { glyphs } = useSkin();
  const isPrimary = new URLSearchParams(location.search).get("primary") === "1";
  // Mỗi lịch mới hiện đều khóa nút lại một nhịp.
  const [seen, setSeen] = useState<ReadonlySet<string>>(new Set());
  const locked = items.some((item) => !seen.has(keyOf(item)));
  const main = useRef<HTMLButtonElement>(null);
  const hasItems = items.length > 0;

  useEffect(() => {
    if (!hasItems) return;
    // Báo cho Rust biết đã có nút để tắt; thiếu tín hiệu này cửa sổ tự đóng.
    if (isPrimary) invoke("alarm_ready").catch(() => {});
  }, [hasItems, isPrimary]);

  useEffect(() => {
    if (!locked) return;
    const timer = setTimeout(() => setSeen(new Set(items.map(keyOf))), GRACE_MS);
    return () => clearTimeout(timer);
  }, [items, locked]);

  useEffect(() => {
    if (!locked) main.current?.focus();
  }, [locked]);

  if (!hasItems) return null;

  return (
    <div className="flex h-full items-center justify-center bg-[rgb(8_12_24/0.72)] p-4" onContextMenu={(e) => e.preventDefault()}>
      <div role="alertdialog" aria-modal="true" aria-labelledby="alarm-title" className="alarm-card w-full max-w-md rounded-lg bg-paper p-6 shadow-widget">
        <p className="m-0 mb-2 flex items-center justify-center gap-2 font-semibold text-muted">
          <BellGlyph set={glyphs} size={16} ringing /> {items.every((item) => item.lead) ? "Sắp đến giờ" : "Đến giờ nhắc"}
        </p>
        {!isPrimary ? (
          <p id="alarm-title" className="m-0 text-center">
            Chi tiết nhắc nhở ở màn hình chính.
          </p>
        ) : items.length === 1 ? (
          <Single item={items[0]} />
        ) : (
          <Several items={items} locked={locked} />
        )}
        <div className="mt-6 flex flex-wrap justify-center gap-2">
          <button type="button" className="btn h-10" disabled={locked} onClick={() => void invoke("snooze_alarm")}>
            <Clock size={16} aria-hidden /> Nhắc lại sau 5 phút
          </button>
          <button ref={main} type="button" className="btn btn-primary h-10 min-w-32" disabled={locked} onClick={() => items.forEach((item) => void dismiss(item.id))}>
            <AlarmClockOff size={16} aria-hidden /> {items.length === 1 ? "Tắt" : "Tắt tất cả"}
          </button>
        </div>
      </div>
    </div>
  );
}
