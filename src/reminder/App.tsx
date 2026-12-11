import { invoke } from "@tauri-apps/api/core";
import { Check, Moon, Pencil, Plus, Sun, Trash2, Undo2, X, Repeat } from "lucide-react";
import { useEffect, useRef, useState, type FormEvent } from "react";
import { formatDate, weekdayName } from "../shared/dates";
import { ErrorNote } from "../shared/ErrorNote";
import { SectionShape } from "../shared/marks";
import { BellGlyph } from "../shared/glyphs";
import { useSkin } from "../shared/useSkin";
import type { Agenda, ReminderItem, UpcomingObservance } from "../shared/types";
import { useObservanceSettings } from "../shared/useObservanceSettings";
import { useRemindersVersion, useSelection, useTauriEvent } from "../shared/useSelection";
import { WidgetFrame } from "../shared/WidgetFrame";
import { CYCLES, hasCalendarChoice, repeatParts, warningsFor, REPEAT_LABELS, draftAfterDateChange, draftFor, dueLabel, emptyDraft, normalizeTime, toInput, validateDraft, warningSummary, type Draft } from "./form";
import { ObservanceList, ReminderTabs, tabsFor, type TabId } from "./Observances";
import { RepeatPicker } from "./RepeatPicker";
import { WarningPicker } from "./WarningPicker";

/** Số mục sắp tới hiện sẵn; phần còn lại mở bằng nút. */
const UPCOMING_SHOWN = 5;

function useAgenda(today: string) {
  const version = useRemindersVersion();
  const [agenda, setAgenda] = useState<Agenda | null>(null);
  const [error, setError] = useState("");
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    if (!today) return;
    let active = true;
    invoke<Agenda>("get_agenda").then(
      (next) => {
        if (!active) return;
        setAgenda(next);
        setError("");
      },
      (e) => active && setError(String(e)),
    );
    return () => {
      active = false;
    };
  }, [today, version, attempt]);

  return { agenda, error, retry: () => setAttempt((a) => a + 1) };
}

type ItemProps = {
  item: ReminderItem;
  /** Có giá trị thì hiện ngày của lần hẹn (mục sắp tới). */
  today?: string;
  onEdit: () => void;
  onError: (message: string) => void;
};

function ReminderRow({ item, today, onEdit, onError }: ItemProps) {
  const [isConfirming, setConfirming] = useState(false);
  const { marks, glyphs } = useSkin();
  const call = (command: string, args: Record<string, unknown>) => {
    invoke(command, args).then(
      () => onError(""),
      (e) => onError(String(e)),
    );
  };

  const [cycle, calendar] = repeatParts(item.repeat);
  const RepeatMark = !hasCalendarChoice(cycle) ? Repeat : calendar === "lunar" ? Moon : Sun;
  const warnings = warningSummary(item.warnings);

  return (
    <li className="ruled flex items-start gap-2 border-b border-line py-2">
      <label className="-mx-1 flex size-6 shrink-0 cursor-pointer items-center justify-center">
        <input
          type="checkbox"
          className={`check check-${marks.check}`}
          checked={item.done}
          aria-label={`Đánh dấu hoàn thành: ${item.title}`}
          onChange={(e) => call("set_reminder_done", { id: item.id, date: item.occurs, done: e.target.checked })}
        />
      </label>
      <div className="min-w-0 flex-1">
        <p className={`m-0 break-words ${item.done ? "text-muted line-through" : ""}`}>
          <b className="mr-1 text-accent tabular-nums">{item.time}</b>
          {item.repeat !== "none" && (
            <span role="img" aria-label={REPEAT_LABELS[item.repeat]} title={REPEAT_LABELS[item.repeat]} className="mr-1 inline-flex items-center gap-0.5 align-[-2px] text-meta text-gold">
              <RepeatMark size={13} aria-hidden />
              {CYCLES.find((c) => c.value === cycle)?.short}
            </span>
          )}
          {item.title}
        </p>
        {warnings && (
          <p className="m-0 flex items-center gap-1 text-meta text-muted">
            <BellGlyph set={glyphs} size={11} className="shrink-0" />
            <span className="sr-only">Báo trước: </span>
            {warnings}
          </p>
        )}
        {today && (
          <p className="m-0 text-meta text-muted">
            {weekdayName(item.occurs)}, {formatDate(item.occurs)} · {dueLabel(today, item.occurs)}
          </p>
        )}
        {item.note && <p className="m-0 text-meta break-words whitespace-pre-wrap text-muted">{item.note}</p>}
        {isConfirming && (
          <div className="mt-1 flex items-center gap-2">
            <span className="text-meta text-red">{item.repeat === "none" ? "Xóa nhắc nhở này?" : "Xóa cả chuỗi lặp?"}</span>
            <button type="button" className="btn btn-sm border-red text-red" aria-label="Xóa" title="Xóa" onClick={() => call("delete_reminder", { id: item.id })}>
              <Trash2 size={14} aria-hidden />
            </button>
            <button type="button" className="btn btn-sm" aria-label="Giữ lại" title="Giữ lại" onClick={() => setConfirming(false)}>
              <Undo2 size={14} aria-hidden />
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

type SectionProps = {
  title: string;
  items: ReminderItem[];
  empty: string;
  today?: string;
  onEdit: (item: ReminderItem) => void;
  onError: (message: string) => void;
};

function Section({ title, items, empty, today, onEdit, onError }: SectionProps) {
  const [isAll, setAll] = useState(false);
  // Chỉ danh sách sắp tới mới dài vô hạn nên mới gập.
  const shown = today && !isAll ? items.slice(0, UPCOMING_SHOWN) : items;
  const hidden = items.length - shown.length;
  const marks = useSkin().marks;
  return (
    <section className="pt-2">
      <h2 className="ruled-below m-0 flex items-center gap-1.5 font-serif text-title font-bold">
        <SectionShape shape={marks.section} isFold={false} />
        {title}
        {items.length > 0 && <span className="font-sans text-meta font-normal text-muted tabular-nums">{items.length}</span>}
      </h2>
      {items.length === 0 ? (
        <p className="m-0 py-2 text-muted">{empty}</p>
      ) : (
        <ul className="m-0 list-none p-0">
          {shown.map((item) => (
            <ReminderRow key={item.id} item={item} today={today} onEdit={() => onEdit(item)} onError={onError} />
          ))}
        </ul>
      )}
      {today && items.length > UPCOMING_SHOWN && (
        <button type="button" className="btn btn-sm mt-2" aria-expanded={isAll} onClick={() => setAll(!isAll)}>
          {isAll ? "Thu gọn" : `Xem thêm ${hidden} mục`}
        </button>
      )}
    </section>
  );
}

/** Ngày lễ sắp tới; tính lại khi sang ngày mới. */
function useUpcoming(today: string) {
  const [items, setItems] = useState<UpcomingObservance[] | null>(null);
  const [error, setError] = useState("");
  useEffect(() => {
    if (!today) return;
    invoke<UpcomingObservance[]>("get_observances").then(
      (next) => {
        setItems(next);
        setError("");
      },
      (e) => setError(String(e)),
    );
  }, [today]);
  return { items, error };
}

const TAB_KEY = "reminder-tab";

export function App() {
  const { selection, error: selectionError, select } = useSelection();
  const date = selection?.info.date ?? "";
  const today = selection?.today ?? "";
  const { agenda, error, retry } = useAgenda(today);
  const upcoming = useUpcoming(today);
  const tabs = tabsFor(useObservanceSettings());
  const [savedTab, setSavedTab] = useState(() => localStorage.getItem(TAB_KEY));
  // Tab đã nhớ có thể vừa bị tắt trong Cài đặt.
  const tab = tabs.find((t) => t.id === savedTab)?.id ?? "personal";
  const openTab = (id: TabId) => {
    localStorage.setItem(TAB_KEY, id);
    setSavedTab(id);
  };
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

  // "Thêm nhắc nhở…" từ menu khay.
  const titleInput = useRef<HTMLInputElement>(null);
  const [wantsNew, setWantsNew] = useState(false);
  const startNew = () => {
    setDraft(emptyDraft);
    openTab("personal");
    setWantsNew(true);
  };
  useTauriEvent("new-appointment", startNew);
  // Khay gọi "Thêm nhắc nhở…" lúc widget đang tắt: cửa sổ vừa tạo phải tự hỏi.
  useEffect(() => {
    invoke<boolean>("take_new_reminder").then(
      (wanted) => wanted && startNew(),
      () => {},
    );
    // Chỉ hỏi một lần khi mở.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  // Ô nhập chỉ có ở tab Cá nhân nên đợi tab mở xong mới đặt con trỏ.
  useEffect(() => {
    if (!wantsNew) return;
    titleInput.current?.focus();
    setWantsNew(false);
  }, [wantsNew]);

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
  const marks = useSkin().marks;
  // Ghi chú chỉ mở ra khi đã bắt đầu nhập, để danh sách có thêm chỗ.
  const showNote = draft.editing !== null || draft.title !== "" || draft.note !== "";

  return (
    <WidgetFrame title="Nhắc nhở">
      {tabs.length > 1 && <ReminderTabs tabs={tabs} current={tab} onSelect={openTab} />}
      <div id="reminder-panel" role={tabs.length > 1 ? "tabpanel" : undefined} aria-labelledby={tabs.length > 1 ? `tab-${tab}` : undefined} className="flex min-h-0 flex-1 flex-col">
        {tab === "personal" ? (
          <>
          {info && (
            <p className="m-0 shrink-0 px-3 pt-2 text-meta text-muted">
              {draft.editing ? (
                `Đang sửa nhắc nhở ngày ${formatDate(draft.editing.occurs)}`
              ) : (
                <>
                  Thêm cho <b className="text-ink">{weekdayName(info.date)}, {formatDate(info.date)}</b> · âm {info.lunar.day}/{info.lunar.month}
                  {info.lunar.leap ? " nhuận" : ""}
                </>
              )}
            </p>
          )}

          <form className="ruled flex shrink-0 flex-col gap-2 border-b border-line px-3 pt-1 pb-3" onSubmit={submit} noValidate>
            <div className="flex gap-2">
              <input ref={titleInput} className="field min-w-0 flex-1" aria-label="Tiêu đề sự kiện" placeholder="Thêm nhắc nhở…" maxLength={120} value={draft.title} onChange={(e) => change({ title: e.target.value })} />
              {draft.editing && (
                <button type="button" className="btn w-8 shrink-0 px-0" aria-label="Hủy sửa" title="Hủy sửa" onClick={() => setDraft(emptyDraft)}>
                  <X size={16} aria-hidden />
                </button>
              )}
              <button
                type="submit"
                className={`btn add-${marks.add} w-10 shrink-0 px-0`}
                aria-label={draft.editing ? "Lưu" : "Thêm"}
                title={draft.editing ? "Lưu thay đổi" : "Thêm nhắc nhở"}
                disabled={!date || isSaving}
              >
                {draft.editing ? <Check size={16} aria-hidden /> : <Plus size={16} aria-hidden />}
              </button>
            </div>
            <div className="flex flex-wrap gap-2">
              <input
                className="field w-16 shrink-0 tabular-nums"
                aria-label="Giờ nhắc (HH:MM)"
                placeholder="HH:MM"
                maxLength={5}
                value={draft.time}
                onChange={(e) => change({ time: e.target.value })}
                onBlur={() => change({ time: normalizeTime(draft.time) ?? draft.time })}
              />
              <RepeatPicker key={draft.editing?.id ?? "new"} value={draft.repeat} onChange={(repeat) => change({ repeat })} />
            </div>
            {showNote && (
              <>
                <WarningPicker value={warningsFor(draft.repeat, draft.warnings)} repeat={draft.repeat} onChange={(warnings) => change({ warnings })} />
                <textarea className="field h-14 resize-none py-1" aria-label="Ghi chú" placeholder="Ghi chú" maxLength={1000} value={draft.note} onChange={(e) => change({ note: e.target.value })} />
              </>
            )}
            {formError && (
              <p role="alert" className="m-0 text-red">
                {formError}
              </p>
            )}
          </form>

          <div className="min-h-0 flex-1 overflow-y-auto px-3 pb-2">
            {(error || selectionError) && <ErrorNote message={error || selectionError} onRetry={retry} />}
            {!agenda ? (
              !error && <div className="skeleton mt-2 h-12" aria-label="Đang tải danh sách" />
            ) : (
              <>
                <Section title="Hôm nay" items={agenda.today} empty="Hôm nay không có nhắc nhở." onEdit={(item) => setDraft(draftFor(item))} onError={setFormError} />
                <Section title="Sắp tới" items={agenda.upcoming} today={today} empty="Chưa có nhắc nhở sắp tới." onEdit={(item) => setDraft(draftFor(item))} onError={setFormError} />
              </>
            )}
          </div>
          </>
        ) : (
          <div className="min-h-0 flex-1 overflow-y-auto px-3 pb-2">
            {(upcoming.error || selectionError) && <ErrorNote message={upcoming.error || selectionError} />}
            {upcoming.items ? (
              <ObservanceList key={tab} items={upcoming.items.filter((item) => item.group === tab)} today={today} onSelect={select} />
            ) : (
              !upcoming.error && <div className="skeleton mt-2 h-12" aria-label="Đang tải danh sách" />
            )}
          </div>
        )}
      </div>
    </WidgetFrame>
  );
}
