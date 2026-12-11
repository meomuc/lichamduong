import { useState, type KeyboardEvent } from "react";
import { formatDate, weekdayName } from "../shared/dates";
import type { ObservanceGroup, Shown, UpcomingObservance } from "../shared/types";
import { dueLabel } from "./form";

export type TabId = "personal" | ObservanceGroup;
export type Tab = { id: TabId; label: string };

const TABS: Tab[] = [
  { id: "personal", label: "Cá nhân" },
  { id: "traditional", label: "Truyền thống" },
  { id: "modern", label: "Kỷ niệm" },
];

export function tabsFor(shown: Record<ObservanceGroup, Shown> | null): Tab[] {
  return TABS.filter((tab) => tab.id === "personal" || shown?.[tab.id].list);
}

/** Tab kế tiếp theo phím bấm; `null` nếu phím không dùng cho thanh tab. */
export function stepTab(tabs: Tab[], current: TabId, key: string): TabId | null {
  const at = tabs.findIndex((tab) => tab.id === current);
  const to = { ArrowRight: at + 1, ArrowLeft: at - 1, Home: 0, End: tabs.length - 1 }[key];
  return to === undefined ? null : tabs[(to + tabs.length) % tabs.length].id;
}

export function ReminderTabs({ tabs, current, onSelect }: { tabs: Tab[]; current: TabId; onSelect: (id: TabId) => void }) {
  const move = (event: KeyboardEvent<HTMLDivElement>) => {
    const next = stepTab(tabs, current, event.key);
    if (!next) return;
    event.preventDefault();
    onSelect(next);
    event.currentTarget.querySelector<HTMLButtonElement>(`#tab-${next}`)?.focus();
  };
  return (
    <div role="tablist" aria-label="Loại nhắc nhở" className="ruled-below sticky top-0 z-10 flex shrink-0 border-b border-line bg-paper px-2" onKeyDown={move}>
      {tabs.map((tab) => (
        <button
          key={tab.id}
          id={`tab-${tab.id}`}
          type="button"
          role="tab"
          aria-selected={tab.id === current}
          aria-controls="reminder-panel"
          tabIndex={tab.id === current ? 0 : -1}
          onClick={() => onSelect(tab.id)}
          className={`min-h-8 min-w-0 flex-auto cursor-pointer border-0 border-b-2 bg-transparent px-1 font-serif font-bold whitespace-nowrap ${tab.id === current ? "border-accent text-ink" : "border-transparent text-muted hover:text-ink"}`}
        >
          {tab.label}
        </button>
      ))}
    </div>
  );
}

/** Số ngày hiện sẵn, để chuyển tab không làm widget cao hết màn hình. */
const SHOWN = 6;

type ListProps = { items: UpcomingObservance[]; today: string; onSelect: (date: string) => void };

/** Ngày lễ sắp tới của một nhóm, chỉ đọc; bấm để chọn ngày đó trên lịch. */
export function ObservanceList({ items, today, onSelect }: ListProps) {
  const [isAll, setAll] = useState(false);
  const shown = isAll ? items : items.slice(0, SHOWN);
  return (
    <>
      <ul className="m-0 list-none p-0">
        {shown.map((item) => (
          <li key={item.id} className="ruled border-b border-line">
            <button
              type="button"
              title={`${item.name}. ${item.description}`}
              onClick={() => onSelect(item.date)}
              className="flex w-full cursor-pointer items-start gap-2 border-0 bg-transparent py-2 text-left hover:bg-surface"
            >
              <b className={`w-11 shrink-0 font-serif tabular-nums ${item.dayOff ? "text-red" : "text-accent"}`}>{formatDate(item.date).slice(0, 5)}</b>
              <span className="min-w-0 flex-1">
                <span className="block break-words">
                  {item.short}
                  {item.dayOff && <span className="ml-1.5 text-meta font-bold whitespace-nowrap text-red">Nghỉ lễ</span>}
                </span>
                <span className="flex flex-wrap justify-between gap-x-2 text-meta text-muted tabular-nums">
                  <span>
                    {weekdayName(item.date)} · âm {item.lunar.day}/{item.lunar.month}
                  </span>
                  <span>{item.date === today ? "Hôm nay" : dueLabel(today, item.date)}</span>
                </span>
              </span>
            </button>
          </li>
        ))}
      </ul>
      {items.length > SHOWN && (
        <button type="button" className="btn btn-sm mt-2" aria-expanded={isAll} onClick={() => setAll(!isAll)}>
          {isAll ? "Thu gọn" : `Xem thêm ${items.length - SHOWN} ngày`}
        </button>
      )}
    </>
  );
}
