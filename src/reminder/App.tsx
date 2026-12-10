import { invoke } from "@tauri-apps/api/core";
import { CalendarPlus, Pencil, Repeat as RepeatIcon, Trash2 } from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import { formatDate, weekdayName } from "../shared/dates";
import { ErrorNote } from "../shared/ErrorNote";
import type { Repeat, ReminderItem } from "../shared/types";
import { useRemindersVersion, useSelection } from "../shared/useSelection";
import { WidgetFrame } from "../shared/WidgetFrame";
import { REPEAT_LABELS, draftAfterDateChange, draftFor, emptyDraft, normalizeTime, toInput, validateDraft, type Draft } from "./form";

type Loaded = { date: string; items: ReminderItem[] };

function useReminders(date: string) {
  const version = useRemindersVersion();
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [error, setError] = useState("");
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    if (!date) return;
    let active = true;
    invoke<ReminderItem[]>("list_reminders", { date }).then(
      (items) => {
        if (!active) return;
        setLoaded({ date, items });
        setError("");
      },
      (e) => active && setError(String(e)),
    );
    return () => {
      active = false;
    };
  }, [date, version, attempt]);

  return { items: loaded?.date === date ? loaded.items : null, error, retry: () => setAttempt((a) => a + 1) };
}

type ItemProps = {
  item: ReminderItem;
  date: string;
  onEdit: () => void;
  onError: (message: string) => void;
};

function ReminderRow({ item, date, onEdit, onError }: ItemProps) {
  const [isConfirming, setConfirming] = useState(false);
  const call = (command: string, args: Record<string, unknown>) => {
    invoke(command, args).then(
      () => onError(""),
      (e) => onError(String(e)),
    );
  };

  return (
    <li className="flex items-start gap-2 border-b border-line py-2">
      <input
        type="checkbox"
        className="mt-0.5 size-4 shrink-0 cursor-pointer accent-accent"
        checked={item.done}
        aria-label={`Đánh dấu hoàn thành: ${item.title}`}
        onChange={(e) => call("set_reminder_done", { id: item.id, date, done: e.target.checked })}
      />
      <div className="min-w-0 flex-1">
        <p className={`m-0 break-words ${item.done ? "text-muted line-through" : ""}`}>
          <b className="mr-1 text-accent tabular-nums">{item.time}</b>
          {item.title}
        </p>
        {item.note && <p className="m-0 text-meta break-words whitespace-pre-wrap text-muted">{item.note}</p>}
        {item.repeat !== "none" && (
          <p className="m-0 flex items-center gap-1 text-meta text-gold">
            <RepeatIcon size={12} aria-hidden /> {REPEAT_LABELS[item.repeat]}
          </p>
        )}
        {isConfirming && (
          <div className="mt-1 flex items-center gap-2">
            <span className="text-meta text-red">{item.repeat === "none" ? "Xóa nhắc nhở này?" : "Xóa cả chuỗi lặp?"}</span>
            <button type="button" className="btn btn-sm border-red text-red" onClick={() => call("delete_reminder", { id: item.id })}>
              Xóa
            </button>
            <button type="button" className="btn btn-sm" onClick={() => setConfirming(false)}>
              Giữ lại
            </button>
          </div>
        )}
      </div>
      <button type="button" className="icon-btn" aria-label={`Sửa: ${item.title}`} title="Sửa" onClick={onEdit}>
        <Pencil size={14} />
      </button>
      <button type="button" className="icon-btn" aria-label={`Xóa: ${item.title}`} title="Xóa" onClick={() => setConfirming(true)}>
        <Trash2 size={14} />
      </button>
    </li>
  );
}

export function App() {
  const { selection, error: selectionError } = useSelection();
  const date = selection?.info.date ?? "";
  const { items, error, retry } = useReminders(date);
  const [draft, setDraft] = useState<Draft>(emptyDraft);
  const [formError, setFormError] = useState("");
  const [isSaving, setSaving] = useState(false);

  const [draftDate, setDraftDate] = useState("");
  if (date !== draftDate) {
    setDraftDate(date);
    setFormError("");
    setDraft(draftAfterDateChange(draft));
  }

  const change = (patch: Partial<Draft>) => setDraft((old) => ({ ...old, ...patch }));

  const submit = (event: FormEvent) => {
    event.preventDefault();
    const invalid = validateDraft(draft);
    if (invalid || !date) {
      setFormError(invalid ?? "");
      return;
    }
    setSaving(true);
    const input = toInput(draft, date);
    const request = draft.editing ? invoke("update_reminder", { id: draft.editing.id, input }) : invoke("add_reminder", { input });
    request
      .then(
        () => {
          setDraft(emptyDraft);
          setFormError("");
        },
        (e) => setFormError(String(e)),
      )
      .finally(() => setSaving(false));
  };

  const info = selection?.info;
  // Ghi chú chỉ mở ra khi đã bắt đầu nhập, để danh sách có thêm chỗ.
  const showNote = draft.editing !== null || draft.title !== "" || draft.note !== "";

  return (
    <WidgetFrame title={info ? `${weekdayName(info.date)}, ${formatDate(info.date)}` : "Nhắc nhở"}>
      {info && (
        <p className="m-0 shrink-0 px-3 pt-2 text-meta text-muted">
          Âm lịch {info.lunar.day}/{info.lunar.month}
          {info.lunar.leap ? " nhuận" : ""} năm {info.yearCanChi}
        </p>
      )}

      <form className="flex shrink-0 flex-col gap-2 border-b border-line px-3 pt-1 pb-3" onSubmit={submit} noValidate>
        <input className="field" aria-label="Tiêu đề sự kiện" placeholder="Thêm nhắc nhở cho ngày này…" maxLength={120} value={draft.title} onChange={(e) => change({ title: e.target.value })} />
        <div className="flex gap-2">
          <input
            className="field w-16 shrink-0 tabular-nums"
            aria-label="Giờ nhắc (HH:MM)"
            placeholder="HH:MM"
            maxLength={5}
            value={draft.time}
            onChange={(e) => change({ time: e.target.value })}
            onBlur={() => change({ time: normalizeTime(draft.time) ?? draft.time })}
          />
          <select className="field min-w-0 flex-1" aria-label="Lặp lại" value={draft.repeat} onChange={(e) => change({ repeat: e.target.value as Repeat })}>
            {Object.entries(REPEAT_LABELS).map(([value, label]) => (
              <option key={value} value={value}>
                {label}
              </option>
            ))}
          </select>
          <button type="submit" className="btn btn-primary shrink-0" disabled={!date || isSaving}>
            <CalendarPlus size={14} aria-hidden /> {draft.editing ? "Lưu" : "Thêm"}
          </button>
        </div>
        {showNote && <textarea className="field h-14 resize-none py-1" aria-label="Ghi chú" placeholder="Ghi chú" maxLength={1000} value={draft.note} onChange={(e) => change({ note: e.target.value })} />}
        {draft.editing && (
          <button type="button" className="btn btn-sm self-start" onClick={() => setDraft(emptyDraft)}>
            Hủy sửa
          </button>
        )}
        {formError && (
          <p role="alert" className="m-0 text-red">
            {formError}
          </p>
        )}
      </form>

      <div className="min-h-0 flex-1 overflow-y-auto px-3 pb-2">
        {(error || selectionError) && <ErrorNote message={error || selectionError} onRetry={retry} />}
        {!items ? (
          !error && <div className="skeleton h-12" aria-label="Đang tải danh sách" />
        ) : items.length === 0 ? (
          <p className="m-0 py-3 text-center text-muted">Chưa có nhắc nhở cho ngày này.</p>
        ) : (
          <ul className="m-0 list-none p-0">
            {items.map((item) => (
              <ReminderRow key={item.id} item={item} date={date} onEdit={() => setDraft(draftFor(item))} onError={setFormError} />
            ))}
          </ul>
        )}
      </div>
    </WidgetFrame>
  );
}
