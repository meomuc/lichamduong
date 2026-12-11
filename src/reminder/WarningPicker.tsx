import { Bell } from "lucide-react";
import type { Repeat } from "../shared/types";
import { toggleWarning, warningChoices } from "./form";

/** Chọn một hoặc nhiều mức báo trước giờ hẹn. */
export function WarningPicker({ value, repeat, onChange }: { value: number[]; repeat: Repeat; onChange: (value: number[]) => void }) {
  return (
    <fieldset className="m-0 flex items-start gap-2 border-0 p-0">
      <legend className="sr-only">Báo trước</legend>
      <span className="flex h-6 shrink-0 items-center text-muted" title="Báo trước (chọn được nhiều mức)">
        <Bell size={14} aria-hidden />
      </span>
      <div className="grid flex-1 grid-cols-3 gap-1">
        {warningChoices(value, repeat).map((choice) => (
          <label
            key={choice.value}
            className="flex h-6 cursor-pointer items-center justify-center rounded-full border border-edge bg-field text-meta whitespace-nowrap text-muted tabular-nums hover:bg-line has-checked:border-accent has-checked:bg-accent has-checked:text-on-accent has-focus-visible:outline-2 has-focus-visible:outline-offset-1 has-focus-visible:outline-accent"
          >
            <input type="checkbox" className="sr-only" checked={value.includes(choice.value)} onChange={() => onChange(toggleWarning(value, choice.value))} />
            {choice.label}
          </label>
        ))}
      </div>
    </fieldset>
  );
}
