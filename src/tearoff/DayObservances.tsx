import { useState } from "react";
import type { Observance, ObservanceGroup, Shown } from "../shared/types";

const SHOWN = 2;

/** Các ngày thuộc nhóm đang bật cho Tờ lịch. */
export function onSheet(items: Observance[], shown: Record<ObservanceGroup, Shown> | null): Observance[] {
  return shown ? items.filter((item) => shown[item.group].sheet) : [];
}

/** Tên ngắn của ngày lễ dưới số ngày; bấm vào để đọc tên đầy đủ. */
export function DayObservances({ items }: { items: Observance[] }) {
  const [openId, setOpenId] = useState<string | null>(null);
  if (items.length === 0) return null;
  const rest = items.slice(SHOWN);

  return (
    <ul aria-label="Ngày lễ và kỷ niệm" className="m-0 flex list-none flex-col items-center px-3 pt-0 pb-1 text-center">
      {items.slice(0, SHOWN).map((item, index) => (
        <li key={item.id} className="max-w-full">
          <button
            type="button"
            aria-expanded={openId === item.id}
            title={`${item.name}. ${item.description}`}
            onClick={() => setOpenId(openId === item.id ? null : item.id)}
            className={`min-h-6 cursor-pointer rounded-sm border-0 bg-transparent px-2 font-bold hover:bg-surface ${item.dayOff ? "text-red" : "text-ink"}`}
          >
            {item.dayOff && <span className="mr-1.5 text-meta tracking-wide uppercase">Nghỉ lễ ·</span>}
            {item.short}
          </button>
          {index === SHOWN - 1 && rest.length > 0 && (
            <span className="text-meta text-muted" title={rest.map((other) => other.name).join(", ")}>
              +{rest.length}
            </span>
          )}
          {openId === item.id && (
            <p className="m-0 pb-1 text-meta text-muted">
              {item.name}. {item.description}
            </p>
          )}
        </li>
      ))}
    </ul>
  );
}
