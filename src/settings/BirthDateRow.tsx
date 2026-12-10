import { useEffect, useId, useState } from "react";
import { isoOf } from "../shared/dates";
import { EARLIEST_BIRTH, isBirthDate } from "./birthDate";
import { Row } from "./controls";

type Props = { value: string | null; onChange: (value: string | null) => void };

export function BirthDateRow({ value, onChange }: Props) {
  const id = useId();
  const [draft, setDraft] = useState(value ?? "");
  useEffect(() => setDraft(value ?? ""), [value]);
  const now = new Date();
  const today = isoOf(now.getFullYear(), now.getMonth() + 1, now.getDate());

  return (
    <Row label="Ngày sinh (dương lịch)" hint="Được gửi tới xemngay.com để tra ngày hợp tuổi; lưu trên máy này." htmlFor={id}>
      <span className="flex items-center gap-2">
        <input
          id={id}
          type="date"
          className="field w-40"
          min={EARLIEST_BIRTH}
          max={today}
          value={draft}
          onChange={(event) => {
            const next = event.target.value;
            setDraft(next);
            if (isBirthDate(next, today)) onChange(next);
          }}
          onBlur={() => setDraft(value ?? "")}
        />
        <button
          type="button"
          className="btn"
          disabled={!value}
          onClick={() => {
            setDraft("");
            onChange(null);
          }}
        >
          Xóa
        </button>
      </span>
    </Row>
  );
}
