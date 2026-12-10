import { ChevronLeft, ChevronRight, RotateCw } from "lucide-react";
import { MAX_DATE, MIN_DATE, addDays, isSunday, parts, weekdayName } from "../shared/dates";
import { ErrorNote } from "../shared/ErrorNote";
import { useSelection } from "../shared/useSelection";
import { WidgetFrame } from "../shared/WidgetFrame";
import { DetailPanel } from "./DetailPanel";
import { quoteFor } from "./quotes";
import { useDayDetail } from "./useDayDetail";

export function App() {
  const { selection, error: selectionError, select } = useSelection();
  const date = selection?.info.date ?? "";
  const { detail, error, isLoading, isRefreshing, refresh } = useDayDetail(date);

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
  const dayColor = isSunday(date) || info.holiday ? "text-red" : "text-navy";
  const { lunar } = info;

  return (
    <WidgetFrame title="Tờ lịch">
      {/* Mép gáy lịch bloc */}
      <div className="flex shrink-0 justify-around border-b border-dashed border-line bg-red py-1" aria-hidden>
        {Array.from({ length: 8 }, (_, i) => (
          <span key={i} className="size-2 rounded-full bg-paper" />
        ))}
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto px-3 pb-3">
        <div className="flex items-baseline justify-between pt-2 font-serif font-bold">
          <span>Tháng {month}</span>
          <span className={dayColor}>{weekdayName(date)}</span>
          <span>{year}</span>
        </div>

        <div className="flex items-center justify-between">
          <button type="button" className="icon-btn" aria-label="Ngày trước" title="Ngày trước" disabled={date <= MIN_DATE} onClick={() => select(addDays(date, -1))}>
            <ChevronLeft size={22} />
          </button>
          <time dateTime={date} className={`font-serif text-[112px] leading-[1.05] font-bold ${dayColor}`}>
            {day}
          </time>
          <button type="button" className="icon-btn" aria-label="Ngày sau" title="Ngày sau" disabled={date >= MAX_DATE} onClick={() => select(addDays(date, 1))}>
            <ChevronRight size={22} />
          </button>
        </div>
        {info.holiday && <p className="m-0 text-center font-bold text-red">{info.holiday}</p>}
        <p className="mx-2 my-1 text-center font-serif text-muted italic">“{quoteFor(date)}”</p>

        <section aria-label="Âm lịch" className="my-2 rounded-lg border border-line bg-surface p-2 text-center">
          <p className="m-0 font-serif text-[15px] font-bold">
            Ngày {lunar.day} tháng {lunar.month}
            {lunar.leap ? " nhuận" : ""} (âm lịch)
          </p>
          <p className="m-0">
            Ngày {info.dayCanChi} · Tháng {info.monthCanChi} · Năm {info.yearCanChi}
          </p>
        </section>

        <div className="mb-2 flex items-center justify-between">
          <h2 className="m-0 font-serif text-[15px] font-bold">Phong thủy trong ngày</h2>
          <button type="button" className="icon-btn" aria-label="Tải lại dữ liệu từ xemngay.com" title="Làm mới dữ liệu" disabled={isRefreshing} onClick={refresh}>
            <RotateCw size={16} className={isRefreshing ? "animate-spin motion-reduce:animate-none" : undefined} />
          </button>
        </div>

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
            <div className="skeleton h-24" />
            <div className="skeleton h-12" />
          </div>
        ) : (
          // Mất mạng: vẫn hiện phần tính được offline.
          <p className="m-0 rounded-lg bg-surface p-2">
            Tiết khí: {info.solarTerm}
            <br />
            Giờ hoàng đạo: {info.luckyHours.join(", ")}
          </p>
        )}
      </div>
    </WidgetFrame>
  );
}
