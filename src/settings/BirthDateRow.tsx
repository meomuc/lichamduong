import { useEffect, useId, useState } from "react";
import { isoOf } from "../shared/dates";
import { formatBirthDate, parseBirthDate } from "./birthDate";
import { Row } from "./controls";

type Props = { value: string | null; onChange: (value: string | null) => void };

export function BirthDateRow({ value, onChange }: Props) {
  const id = useId();
  const [draft, setDraft] = useState(() => formatBirthDate(value));
  const [isInvalid, setInvalid] = useState(false);
  useEffect(() => {
    // Đang gõ "5/6/1985" thì giữ nguyên chữ người dùng.
    setDraft((current) => (value && parseBirthDate(current, value) === value ? current : formatBirthDate(value)));
  }, [value]);
  const now = new Date();
  const today = isoOf(now.getFullYear(), now.getMonth() + 1, now.getDate());

  return (
    <Row label="Ngày sinh (dương lịch)" hint="Được gửi tới xemngay.com để tra ngày hợp tuổi; lưu trên máy này." htmlFor={id}>
      <span className="flex flex-col items-end gap-1">
        <span className="flex items-center gap-2">
          <input
            id={id}
            type="text"
            inputMode="numeric"
            className={`field w-32 ${isInvalid ? "border-red" : ""}`}
            placeholder="ngày/tháng/năm"
            maxLength={10}
            value={draft}
            aria-invalid={isInvalid}
            onChange={(event) => {
              setDraft(event.target.value);
              setInvalid(false);
              const next = parseBirthDate(event.target.value, today);
              if (next) onChange(next);
            }}
            onBlur={() => setInvalid(draft.trim() !== "" && !parseBirthDate(draft, today))}
          />
          <button
            type="button"
            className="btn"
            disabled={!value}
            onClick={() => {
              setDraft("");
              setInvalid(false);
              onChange(null);
            }}
          >
            Xóa
          </button>
        </span>
        {isInvalid && (
          <span role="alert" className="text-meta text-red">
            Nhập dạng ngày/tháng/năm, ví dụ 15/06/1985.
          </span>
        )}
      </span>
    </Row>
  );
}
