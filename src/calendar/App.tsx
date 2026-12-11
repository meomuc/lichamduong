import { invoke } from "@tauri-apps/api/core";
import { ChevronLeft, ChevronRight } from "lucide-react";
import { useEffect, useState } from "react";
import { MAX_DATE, MIN_DATE, clampDate, formatDate, isoOf, monthGrid, parts, shiftView, weekDays, type ViewMode } from "../shared/dates";
import { badDayOf } from "../shared/badDays";
import { ErrorNote } from "../shared/ErrorNote";
import { monthKey, monthsOf, type GoodDay } from "../shared/goodDays";
import { GoodMark } from "../shared/GoodMark";
import type { CalendarDay, DayInfo } from "../shared/types";
import { useGoodDays } from "../shared/useGoodDays";
import { useRemindersVersion, useSelection } from "../shared/useSelection";
import { WidgetFrame } from "../shared/WidgetFrame";
import { GoodLegend } from "./GoodLegend";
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

function DaySummary({ info, good }: { info: DayInfo; good?: GoodDay }) {
  const { lunar } = info;
  return (
    <footer className="ruled shrink-0 border-t border-line bg-surface px-3 py-2 text-meta">
      <p className="m-0 text-body font-semibold">
        {formatDate(info.date)} · Âm {lunar.day}/{lunar.month}
        {lunar.leap ? " (nhuận)" : ""} {info.yearCanChi}
        {info.holiday && <span className="text-red"> · {info.holiday}</span>}
        {badDayOf(lunar.day) && <span className="text-red"> · Ngày {badDayOf(lunar.day)}</span>}
      </p>
      {good && (
        <p className="m-0 flex items-center gap-1 font-semibold text-gold">
          <GoodMark rating={good.rating} size={12} />
          {good.rating} · Trực {good.duty} · {good.kind}
        </p>
      )}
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
  // Chế độ Năm không đánh dấu để khỏi tải 12 trang. Tháng của ngày đang chọn
  // cũng cần cho phần tóm tắt dưới lịch.
  const shownMonths = !anchor || mode === "year" ? [] : mode === "month" ? [monthKey(anchor)] : monthsOf(weekDays(anchor));
  const good = useGoodDays(selected && mode !== "year" ? [...new Set([...shownMonths, monthKey(selected)])] : shownMonths);

  const goToday = () => {
    if (!selection) return;
    setAnchor(selection.today);
    select(selection.today);
  };

  return (
    <WidgetFrame
      title={
        <div role="tablist" aria-label="Chế độ xem" className="flex gap-1">
          {MODES.map((m) => (
            <button
              key={m.id}
              type="button"
              role="tab"
              aria-selected={mode === m.id}
              className={`h-6 rounded-md px-3 font-serif font-bold ${mode === m.id ? "bg-accent text-on-accent" : "text-muted hover:bg-line hover:text-ink"}`}
              onClick={() => setMode(m.id)}
            >
              {m.label}
            </button>
          ))}
        </div>
      }
    >
      <div className="flex h-10 shrink-0 items-center gap-1 px-2">
        <button type="button" className="icon-btn" aria-label="Lùi" title="Lùi" disabled={!anchor || start <= MIN_DATE} onClick={() => setAnchor(shiftView(mode, anchor, -1))}>
          <ChevronLeft size={16} />
        </button>
        <button type="button" className="icon-btn" aria-label="Tiến" title="Tiến" disabled={!anchor || end >= MAX_DATE} onClick={() => setAnchor(shiftView(mode, anchor, 1))}>
          <ChevronRight size={16} />
        </button>
        <h2 className="m-0 min-w-0 flex-1 truncate pl-1 font-serif text-title font-bold" aria-live="polite">
          {anchor && titleFor(mode, anchor)}
        </h2>
        <button type="button" className="btn btn-sm" onClick={goToday} disabled={!selection}>
          Hôm nay
        </button>
      </div>
      <div className="flex min-h-0 flex-1 flex-col px-2 pb-2">
        {(error || selectionError) && <ErrorNote message={error || selectionError} onRetry={retry} />}
        {!selection || !days ? (
          !error && <div className="skeleton flex-1" aria-label="Đang tải lịch" />
        ) : mode === "month" ? (
          <MonthView anchor={anchor} selected={selected} today={selection.today} days={days} good={good.days} onSelect={select} />
        ) : mode === "week" ? (
          <WeekView anchor={anchor} selected={selected} today={selection.today} days={days} good={good.days} onSelect={select} />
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
        {mode !== "year" && <GoodLegend state={good.state} error={good.error} onRetry={good.retry} />}
      </div>
      {selection && mode !== "year" && <DaySummary info={selection.info} good={good.days.get(selected)} />}
    </WidgetFrame>
  );
}
