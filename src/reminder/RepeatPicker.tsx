import { CalendarOff, Moon, Sun } from "lucide-react";
import type { Repeat } from "../shared/types";
import { REPEAT_LABELS } from "./form";

const OPTIONS = [
  { value: "none", icon: CalendarOff },
  { value: "solarYearly", icon: Sun },
  { value: "lunarYearly", icon: Moon },
] as const;

/** Ba nút liền chọn kiểu lặp; tên hiện khi rê chuột và được đọc bởi trình đọc màn hình. */
export function RepeatPicker({ value, onChange }: { value: Repeat; onChange: (value: Repeat) => void }) {
  return (
    <fieldset className="m-0 flex h-8 shrink-0 items-center gap-0.5 rounded-md border border-edge bg-field px-0.5">
      <legend className="sr-only">Lặp lại</legend>
      {OPTIONS.map(({ value: option, icon: Icon }) => (
        <label
          key={option}
          title={REPEAT_LABELS[option]}
          className="flex size-6 cursor-pointer items-center justify-center rounded-sm text-muted hover:bg-line has-checked:bg-accent has-checked:text-on-accent has-focus-visible:outline-2 has-focus-visible:outline-accent"
        >
          <input type="radio" name="repeat" className="sr-only" aria-label={REPEAT_LABELS[option]} checked={value === option} onChange={() => onChange(option)} />
          <Icon size={14} aria-hidden />
        </label>
      ))}
    </fieldset>
  );
}
