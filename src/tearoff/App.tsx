import { ChevronLeft, ChevronRight, RotateCw } from "lucide-react";
import { useState } from "react";
import { MAX_DATE, MIN_DATE, addDays, isSunday, parts, weekdayName } from "../shared/dates";
import { ErrorNote } from "../shared/ErrorNote";
import { monthKey } from "../shared/goodDays";
import { useGoodDays } from "../shared/useGoodDays";
import { useSelection } from "../shared/useSelection";
import { WidgetFrame } from "../shared/WidgetFrame";
import { BestDays } from "./BestDays";
import { DetailPanel } from "./DetailPanel";
import { readOpen, saveOpen } from "./openState";
import { quoteFor } from "./quotes";
import { useDayDetail } from "./useDayDetail";

export function App() {
  const { selection, error: selectionError, select } = useSelection();
  const date = selection?.info.date ?? "";
  const { detail, error, isLoading, isRefreshing, refresh } = useDayDetail(date);
  const [isOpen, setOpen] = useState(() => readOpen(localStorage));
  const good = useGoodDays(date && !isOpen ? [monthKey(date)] : []);

  if (!selection) {
    return (
      <WidgetFrame title="Tờ lịch">
        <div className="flex flex-1 flex-col gap-2 p-3">
          {selectionError ? <ErrorNote message={selectionError} /> : <div className="skeleton flex-1" aria-label="Đang tải" />}
        </div>
      </WidgetFrame>
    );
  }

  const { info } = selection;
  const { year, month, day } = parts(date);
  const dayColor = isSunday(date) || info.holiday ? "text-red" : "text-accent";
  const { lunar } = info;
  // Nút làm mới tải lại phần đang hiển thị.
  const reload = isOpen ? refresh : good.refresh;
  const isReloading = isOpen ? isRefreshing : good.state === "loading";

  return (
    <WidgetFrame title={`Tháng ${month} · ${year}`}>
      {/* Mép gáy lịch bloc */}
      <div className="flex h-3 shrink-0 items-center justify-around bg-band" aria-hidden>
        {Array.from({ length: 8 }, (_, i) => (
          <span key={i} className="size-1 rounded-full bg-paper" />
        ))}
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto px-3 pb-3">
        <p className={`m-0 pt-2 text-center font-serif text-title font-bold ${dayColor}`}>{weekdayName(date)}</p>
        <div className="flex items-center justify-between">
          <button type="button" className="icon-btn size-8" aria-label="Ngày trước" title="Ngày trước" disabled={date <= MIN_DATE} onClick={() => select(addDays(date, -1))}>
            <ChevronLeft size={20} />
          </button>
          <time dateTime={date} className={`font-serif text-display font-bold ${dayColor}`}>
            {day}
          </time>
          <button type="button" className="icon-btn size-8" aria-label="Ngày sau" title="Ngày sau" disabled={date >= MAX_DATE} onClick={() => select(addDays(date, 1))}>
            <ChevronRight size={20} />
          </button>
        </div>
        {info.holiday && <p className="m-0 text-center font-bold text-red">{info.holiday}</p>}

        <section aria-label="Âm lịch" className="border-y border-line py-2 text-center">
          <p className="m-0 font-serif text-title font-bold">
            Ngày {lunar.day} tháng {lunar.month}
            {lunar.leap ? " nhuận" : ""} âm lịch
          </p>
          <p className="m-0 text-meta text-muted">
            Ngày {info.dayCanChi} · Tháng {info.monthCanChi} · Năm {info.yearCanChi}
          </p>
        </section>
        <p className="m-0 px-2 py-2 text-center font-serif text-muted italic">“{quoteFor(date)}”</p>

        <div className="relative">
          <details
            open={isOpen}
            onToggle={(event) => {
              const open = event.currentTarget.open;
              setOpen(open);
              saveOpen(localStorage, open);
            }}
          >
            <summary className="mb-1 pr-8 font-serif text-title font-bold">
              <h2 className="m-0 inline text-title">Phong thủy</h2>
            </summary>

            {selectionError && <ErrorNote message={selectionError} />}
            {error && (
              <div className="mb-2">
                <ErrorNote message={error} onRetry={refresh} />
              </div>
            )}
            {detail ? (
              <DetailPanel detail={detail} />
            ) : isLoading ? (
              <div className="flex flex-col gap-2" aria-label="Đang tải dữ liệu phong thủy">
                <div className="skeleton h-6" />
                <div className="skeleton h-12" />
                <div className="skeleton h-24" />
              </div>
            ) : (
              // Mất mạng: vẫn hiện phần tính được offline.
              <p className="m-0 rounded-md bg-surface p-2">
                Tiết khí: {info.solarTerm}
                <br />
                Giờ hoàng đạo: {info.luckyHours.join(", ")}
              </p>
            )}
          </details>
          {/* Nằm ngoài summary để bấm làm mới không gập mục. */}
          <button
            type="button"
            className="icon-btn absolute top-0 right-0"
            aria-label="Tải lại dữ liệu từ xemngay.com"
            title="Làm mới dữ liệu"
            disabled={isReloading}
            onClick={reload}
          >
            <RotateCw size={14} className={isReloading ? "animate-spin motion-reduce:animate-none" : undefined} />
          </button>
        </div>
        {!isOpen && <BestDays date={date} today={selection.today} days={[...good.days.values()]} state={good.state} error={good.error} onRetry={good.retry} onSelect={select} />}
      </div>
    </WidgetFrame>
  );
}
