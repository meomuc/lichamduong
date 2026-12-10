import { useId, type ReactNode } from "react";

/** Nhóm các dòng cài đặt, phân cách bằng đường kẻ (kiểu Windows 11). */
export function Group({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="mb-4">
      <h2 className="m-0 mb-1 text-body font-semibold">{title}</h2>
      <div className="divide-y divide-line rounded-md border border-line bg-surface">{children}</div>
    </section>
  );
}

type RowProps = {
  label: string;
  hint?: string;
  /** id của điều khiển để nhãn bấm được. */
  htmlFor?: string;
  children: ReactNode;
};

export function Row({ label, hint, htmlFor, children }: RowProps) {
  return (
    <div className="flex min-h-12 flex-wrap items-center justify-between gap-x-4 gap-y-2 px-3 py-2">
      <div className="min-w-40 flex-1">
        <label htmlFor={htmlFor} className="block">
          {label}
        </label>
        {hint && <p className="m-0 text-meta text-muted">{hint}</p>}
      </div>
      {children}
    </div>
  );
}

type ToggleProps = { label: string; hint?: string; checked: boolean; onChange: (checked: boolean) => void };

export function Toggle({ label, hint, checked, onChange }: ToggleProps) {
  const id = useId();
  return (
    <Row label={label} hint={hint} htmlFor={id}>
      <span className="flex items-center gap-2">
        <span aria-hidden className="w-8 text-right text-meta text-muted">
          {checked ? "Bật" : "Tắt"}
        </span>
        <button
          id={id}
          type="button"
          role="switch"
          aria-checked={checked}
          onClick={() => onChange(!checked)}
          className={`flex h-6 w-10 shrink-0 items-center rounded-full border px-1 ${checked ? "justify-end border-accent bg-accent" : "justify-start border-edge bg-field"}`}
        >
          <span className={`size-4 rounded-full ${checked ? "bg-on-accent" : "bg-edge"}`} />
        </button>
      </span>
    </Row>
  );
}

type SliderProps = {
  label: string;
  hint?: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  unit: string;
  onChange: (value: number) => void;
};

export function Slider({ label, hint, value, min, max, step = 1, unit, onChange }: SliderProps) {
  const id = useId();
  return (
    <Row label={label} hint={hint} htmlFor={id}>
      <span className="flex items-center gap-2">
        <input id={id} type="range" className="w-40 accent-accent" min={min} max={max} step={step} value={value} onChange={(e) => onChange(Number(e.target.value))} />
        <output htmlFor={id} className="w-12 text-right tabular-nums">
          {value}
          {unit}
        </output>
      </span>
    </Row>
  );
}

type SegmentedProps<T extends string> = {
  label: string;
  value: T;
  options: readonly { value: T; label: string }[];
  onChange: (value: T) => void;
};

export function Segmented<T extends string>({ label, value, options, onChange }: SegmentedProps<T>) {
  const name = useId();
  return (
    <fieldset className="m-0 inline-flex flex-wrap gap-1 rounded-md border border-edge bg-field p-0.5">
      <legend className="sr-only">{label}</legend>
      {options.map((option) => (
        <label
          key={option.value}
          className="cursor-pointer rounded-sm px-3 py-0.5 has-checked:bg-accent has-checked:font-semibold has-checked:text-on-accent has-focus-visible:outline-2 has-focus-visible:outline-accent"
        >
          <input type="radio" className="sr-only" name={name} checked={option.value === value} onChange={() => onChange(option.value)} />
          {option.label}
        </label>
      ))}
    </fieldset>
  );
}
