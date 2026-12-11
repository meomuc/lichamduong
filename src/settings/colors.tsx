import { useEffect, useId, useState } from "react";
import { Row } from "./controls";

/** `color`: màu vẽ trên nút khi khác giá trị lưu. */
export type Swatch = { value: string; label: string; color?: string };

type SwatchesProps = { options: Swatch[]; value: string | null; onPick: (color: string) => void };

export function Swatches({ options, value, onPick }: SwatchesProps) {
  return (
    <span className="flex flex-wrap gap-2">
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          className={`size-6 rounded-full border border-edge ${option.value === value ? "outline-2 outline-offset-2 outline-ink" : ""}`}
          style={{ backgroundColor: option.color ?? option.value }}
          aria-label={option.label}
          aria-pressed={option.value === value}
          title={option.label}
          onClick={() => onPick(option.value)}
        />
      ))}
    </span>
  );
}

type HexInputProps = { id: string; value: string; onCommit: (color: string) => void };

/** Ô nhập mã `#rrggbb`; chỉ gửi đi khi đúng dạng. */
export function HexInput({ id, value, onCommit }: HexInputProps) {
  const [text, setText] = useState(value);
  useEffect(() => setText(value), [value]);
  const valid = text === "" || /^#[0-9a-f]{6}$/i.test(text);
  const commit = () => {
    if (valid && text !== "" && text.toLowerCase() !== value) onCommit(text.toLowerCase());
  };
  return (
    <input
      id={id}
      className="field w-24 font-mono"
      value={text}
      maxLength={7}
      placeholder="#rrggbb"
      spellCheck={false}
      aria-invalid={!valid}
      title={valid ? "Mã màu dạng #rrggbb" : "Mã màu cần đúng dạng #rrggbb"}
      onChange={(e) => setText(e.target.value.trim())}
      onBlur={commit}
      onKeyDown={(e) => e.key === "Enter" && commit()}
    />
  );
}

type ColorSettingProps = {
  label: string;
  hint?: string;
  value: string | null;
  options: Swatch[];
  onChange: (color: string | null) => void;
};

/** Một màu có thể theo theme: nút mặc định, màu gợi ý, bảng chọn và mã màu. */
export function ColorSetting({ label, hint, value, options, onChange }: ColorSettingProps) {
  const id = useId();
  return (
    <Row label={label} hint={hint} htmlFor={id}>
      <span className="flex w-full flex-wrap items-center gap-2">
        <button type="button" className={`btn btn-sm ${value === null ? "btn-primary" : ""}`} aria-pressed={value === null} onClick={() => onChange(null)}>
          Theo theme
        </button>
        <Swatches options={options} value={value} onPick={onChange} />
        <input
          type="color"
          className="h-6 w-8 cursor-pointer rounded-sm border border-edge bg-field p-0.5"
          value={value ?? "#808080"}
          aria-label={`${label}: mở bảng chọn màu`}
          title="Mở bảng chọn màu"
          onChange={(e) => onChange(e.target.value)}
        />
        <HexInput id={id} value={value ?? ""} onCommit={onChange} />
      </span>
    </Row>
  );
}
