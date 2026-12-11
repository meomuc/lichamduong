import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import type { BaguaOrder, ClockFace, ClockSettings } from "../shared/types";

const FACES: { value: ClockFace; label: string }[] = [
  { value: "theme", label: "Theo theme" },
  { value: "ink", label: "Mực" },
  { value: "elements", label: "Ngũ Hành" },
  { value: "bagua", label: "Bát Quái" },
  { value: "luopan", label: "La Kinh" },
  { value: "mandala", label: "Mandala" },
  { value: "zodiac", label: "Con giáp" },
  { value: "dharma", label: "Pháp luân" },
];
const ON_OFF = [
  { value: "on", label: "Bật" },
  { value: "off", label: "Tắt" },
] as const;
const BAGUA: { value: BaguaOrder; label: string }[] = [
  { value: "early", label: "Tiên Thiên" },
  { value: "later", label: "Hậu Thiên" },
];

type ChoiceProps<T extends string> = { name: string; legend: string; value: T; options: readonly { value: T; label: string }[]; onChange: (value: T) => void; wide?: boolean };

/** `wide`: hàng lựa chọn quá dài để đứng cạnh tên, nên chiếm cả bề ngang. */
function Choice<T extends string>({ name, legend, value, options, onChange, wide = false }: ChoiceProps<T>) {
  return (
    <fieldset className="m-0 flex items-center justify-between gap-2 border-0 p-0">
      <legend className="sr-only">{legend}</legend>
      {!wide && <span aria-hidden className="shrink-0">{legend}</span>}
      <span className={`flex overflow-hidden rounded-md border border-(--clock-rim) ${wide ? "w-full flex-wrap" : ""}`}>
        {options.map((option) => (
          <label key={option.value} className={`cursor-pointer ${wide ? "flex-auto" : ""}`}>
            <input type="radio" name={name} value={option.value} checked={option.value === value} onChange={() => onChange(option.value)} className="peer sr-only" />
            <span className="flex min-h-6 items-center justify-center px-1.5 whitespace-nowrap peer-checked:bg-(--clock-accent) peer-checked:font-semibold peer-checked:text-(--clock-seal-ink) peer-focus-visible:outline-2 peer-focus-visible:-outline-offset-2 peer-focus-visible:outline-(--clock-ink)">
              {option.label}
            </span>
          </label>
        ))}
      </span>
    </fieldset>
  );
}

type Props = { settings: ClockSettings; opacity: number; onClose: () => void };

/** Cài đặt nhanh, nằm dưới mặt đồng hồ nên không che nó; cửa sổ tự cao thêm. */
export function QuickDrawer({ settings, opacity, onClose }: Props) {
  const panel = useRef<HTMLElement>(null);
  const [draft, setDraft] = useState(opacity);
  const [error, setError] = useState("");

  useEffect(() => setDraft(opacity), [opacity]);
  useEffect(() => panel.current?.querySelector<HTMLInputElement>("input:checked")?.focus(), []);

  const save = (patch: Record<string, unknown>) =>
    invoke("update_config", { patch }).then(
      () => setError(""),
      (e) => setError(String(e)),
    );
  const close = (event: KeyboardEvent) => {
    if (event.key === "Escape") onClose();
  };

  return (
    <section ref={panel} aria-label="Cài đặt nhanh" onKeyDown={close} className="flex flex-col gap-1.5 rounded-lg border border-(--clock-rim) bg-(--clock-dial) px-3 py-1.5 text-meta text-(--clock-ink) shadow-widget">
      <Choice wide name="face" legend="Mặt đồng hồ" value={settings.face} options={FACES} onChange={(face) => save({ clock: { face } })} />
      <Choice name="info" legend="Thông tin phong thủy" value={settings.showInfo ? "on" : "off"} options={ON_OFF} onChange={(value) => save({ clock: { showInfo: value === "on" } })} />
      <Choice name="second" legend="Kim giây" value={settings.secondHand ? "on" : "off"} options={ON_OFF} onChange={(value) => save({ clock: { secondHand: value === "on" } })} />
      <Choice name="bagua" legend="Bát Quái" value={settings.bagua} options={BAGUA} onChange={(bagua) => save({ clock: { bagua } })} />
      <label className="flex min-h-6 items-center justify-between gap-2">
        <span className="shrink-0 tabular-nums">Độ đậm {draft}%</span>
        <input
          type="range"
          min={10}
          max={100}
          step={5}
          value={draft}
          onChange={(event) => {
            const value = Number(event.target.value);
            setDraft(value);
            save({ widgets: { clock: { opacity: value } } });
          }}
          className="min-w-0 flex-1 accent-(--clock-accent)"
        />
      </label>
      {error && (
        <p role="alert" className="m-0 truncate text-(--clock-accent)" title={error}>
          {error}
        </p>
      )}
    </section>
  );
}
