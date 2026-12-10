import { invoke } from "@tauri-apps/api/core";
import { ChevronLeft, ChevronRight } from "lucide-react";
import { useEffect, useState } from "react";
import { MAX_DATE, MIN_DATE, clampDate, formatDate, isoOf, monthGrid, parts, shiftView, weekDays, type ViewMode } from "../shared/dates";
import { ErrorNote } from "../shared/ErrorNote";
import type { CalendarDay, DayInfo } from "../shared/types";
import { useRemindersVersion, useSelection } from "../shared/useSelection";
import { WidgetFrame } from "../shared/WidgetFrame";
import { MonthView } from "./MonthView";
import { WeekView } from "./WeekView";
import { YearView } from "./YearView";

const MODES: { id: ViewMode; label: string }[] = [
  { id: "week", label: "Tuần" },
  { id: "month", label: "Tháng" },
  { id: "year", label: "Năm" },
];

function rangeFor(mode: ViewMode, anchor: string): [string, string] {
  const { year } = parts(anchor);
  if (mode === "year") return [isoOf(year, 1, 1), isoOf(year, 12, 31)];
  const days = mode === "week" ? weekDays(anchor) : monthGrid(anchor);
  return [clampDate(days[0]), clampDate(days[days.length - 1])];
}

function titleFor(mode: ViewMode, anchor: string): string {
  const { year, month } = parts(anchor);
  if (mode === "year") return `Năm ${year}`;
  if (mode === "month") return `Tháng ${month}, ${year}`;
  const days = weekDays(anchor);
  return `${formatDate(days[0]).slice(0, 5)} – ${formatDate(days[6])}`;
}

type Loaded = { key: string; days: Map<string, CalendarDay> };

function useCalendarDays(start: string, end: string) {
  const version = useRemindersVersion();
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [error, setError] = useState("");
  const [attempt, setAttempt] = useState(0);
  const key = `${start}:${end}`;

  useEffect(() => {
    let active = true;
    invoke<CalendarDay[]>("get_calendar", { start, end }).then(
      (list) => {
        if (!active) return;
        setLoaded({ key, days: new Map(list.map((d) => [d.date, d])) });
        setError("");
      },
      (e) => active && setError(String(e)),
    );
    return () => {
      active = false;
    };
  }, [start, end, key, version, attempt]);

  return { days: loaded?.key === key ? loaded.days : null, error, retry: () => setAttempt((a) => a + 1) };
}

function DaySummary({ info }: { info: DayInfo }) {
  const { lunar } = info;
  return (
    <footer className="shrink-0 border-t border-line bg-surface px-3 py-2 text-[11px] leading-4">
      <p className="m-0 text-[13px] font-semibold">
        {formatDate(info.date)} · Âm {lunar.day}/{lunar.month}
        {lunar.leap ? " (nhuận)" : ""} {info.yearCanChi}
        {info.holiday && <span className="text-red"> · {info.holiday}</span>}
      </p>
      <p className="m-0 text-muted">
        Ngày {info.dayCanChi} · Tháng {info.monthCanChi} · Tiết {info.solarTerm}
      </p>
      <p className="m-0 truncate text-gold" title={info.luckyHours.join(", ")}>
        Giờ hoàng đạo: {info.luckyHours.map((h) => h.split(" ")[0]).join(", ")}
      </p>
    </footer>
  );
}

export function App() {
  const { selection, error: selectionError, select } = useSelection();
  const [mode, setMode] = useState<ViewMode>("month");
  const [anchor, setAnchor] = useState("");
  const selected = selection?.info.date ?? "";

  // Ngày chọn đổi (kể cả từ widget khác) thì lịch lật tới đó.
  const [followed, setFollowed] = useState(0);
  if (selection && (selection.revision !== followed || !anchor)) {
    setFollowed(selection.revision);
    setAnchor(selected);
  }

  const [start, end] = rangeFor(mode, anchor || MIN_DATE);
  const { days, error, retry } = useCalendarDays(start, end);

  const goToday = () => {
    if (!selection) return;
    setAnchor(selection.today);
    select(selection.today);
  };

  return (
    <WidgetFrame title="Lịch Âm Dương">
      <div className="flex shrink-0 items-center gap-2 px-3 pt-2">
        <div role="tablist" aria-label="Chế độ xem" className="flex rounded-lg border border-line bg-surface p-0.5">
          {MODES.map((m) => (
            <button
              key={m.id}
              type="button"
              role="tab"
              aria-selected={mode === m.id}
              className={`rounded-md px-3 py-1 font-medium transition-colors duration-150 ${mode === m.id ? "bg-navy text-white" : "text-muted hover:text-ink"}`}
              onClick={() => setMode(m.id)}
            >
              {m.label}
            </button>
          ))}
        </div>
        <button type="button" className="btn ml-auto h-7" onClick={goToday} disabled={!selection}>
          Hôm nay
        </button>
      </div>
      <div className="flex shrink-0 items-center justify-between px-2 py-1">
        <button type="button" className="icon-btn" aria-label="Lùi" title="Lùi" disabled={!anchor || start <= MIN_DATE} onClick={() => setAnchor(shiftView(mode, anchor, -1))}>
          <ChevronLeft size={18} />
        </button>
        <h2 className="m-0 font-serif text-[15px] font-bold" aria-live="polite">
          {anchor && titleFor(mode, anchor)}
        </h2>
        <button type="button" className="icon-btn" aria-label="Tiến" title="Tiến" disabled={!anchor || end >= MAX_DATE} onClick={() => setAnchor(shiftView(mode, anchor, 1))}>
          <ChevronRight size={18} />
        </button>
      </div>
      <div className="flex min-h-0 flex-1 flex-col px-2 pb-2">
        {(error || selectionError) && <ErrorNote message={error || selectionError} onRetry={retry} />}
        {!selection || !days ? (
          !error && <div className="skeleton flex-1" aria-label="Đang tải lịch" />
        ) : mode === "month" ? (
          <MonthView anchor={anchor} selected={selected} today={selection.today} days={days} onSelect={select} />
        ) : mode === "week" ? (
          <WeekView anchor={anchor} selected={selected} today={selection.today} days={days} onSelect={select} />
        ) : (
          <YearView
            anchor={anchor}
            today={selection.today}
            days={days}
            onOpenMonth={(date) => {
              setAnchor(date);
              setMode("month");
            }}
          />
        )}
      </div>
      {selection && mode !== "year" && <DaySummary info={selection.info} />}
    </WidgetFrame>
  );
}
