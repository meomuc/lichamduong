import { useState } from "react";
import type { Repeat } from "../shared/types";
import { CYCLES, hasCalendarChoice, repeatOf, repeatParts, type CalendarKind, type Cycle } from "./form";

const CALENDARS: { value: CalendarKind; label: string; name: string }[] = [
  { value: "solar", label: "Dương", name: "Theo dương lịch" },
  { value: "lunar", label: "Âm", name: "Theo âm lịch" },
];

/** Chọn lặp bao lâu một lần; tháng và năm thì chọn thêm theo lịch dương hay âm. */
export function RepeatPicker({ value, onChange }: { value: Repeat; onChange: (value: Repeat) => void }) {
  const [cycle, shown] = repeatParts(value);
  // Ngày và tuần không phân âm dương: nhớ lựa chọn để lướt qua rồi quay lại không bị đổi.
  const [calendar, setCalendar] = useState(shown);
  if (hasCalendarChoice(cycle) && shown !== calendar) setCalendar(shown);
  return (
    <>
      <select className="field min-w-[8.75em] flex-1" aria-label="Lặp lại" value={cycle} onChange={(e) => onChange(repeatOf(e.target.value as Cycle, calendar))}>
        {CYCLES.map((c) => (
          <option key={c.value} value={c.value}>
            {c.label}
          </option>
        ))}
      </select>
      {hasCalendarChoice(cycle) && (
        <fieldset className="m-0 ml-auto flex h-8 shrink-0 items-center gap-0.5 rounded-md border border-edge bg-field px-0.5">
          <legend className="sr-only">Theo lịch</legend>
          {CALENDARS.map((c) => (
            <label
              key={c.value}
              title={c.name}
              className="flex h-6 cursor-pointer items-center rounded-sm px-1.5 text-meta text-muted hover:bg-line has-checked:bg-accent has-checked:text-on-accent has-focus-visible:outline-2 has-focus-visible:outline-accent"
            >
              <input type="radio" name="calendar" className="sr-only" value={c.value} aria-label={c.name} checked={calendar === c.value} onChange={() => onChange(repeatOf(cycle, c.value))} />
              {c.label}
            </label>
          ))}
        </fieldset>
      )}
    </>
  );
}
