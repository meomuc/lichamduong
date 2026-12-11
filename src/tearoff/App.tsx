import { RotateCw } from "lucide-react";
import { useState } from "react";
import { parts } from "../shared/dates";
import { ErrorNote } from "../shared/ErrorNote";
import { FoldSummary } from "../shared/FoldSummary";
import { monthKey } from "../shared/goodDays";
import { useGoodDays } from "../shared/useGoodDays";
import { useSelection } from "../shared/useSelection";
import { useObservanceSettings } from "../shared/useObservanceSettings";
import { useSkin } from "../shared/useSkin";
import { WidgetFrame } from "../shared/WidgetFrame";
import { AgeDays } from "./AgeDays";
import { BestDays } from "./BestDays";
import { BlocSheet } from "./BlocSheet";
import { onSheet } from "./DayObservances";
import { ClassicSheet } from "./ClassicSheet";
import { TaoistSheet } from "./TaoistSheet";
import { VajraSheet } from "./VajraSheet";
import { YinYangSheet } from "./YinYangSheet";
import { ZenSheet } from "./ZenSheet";
import { DetailPanel } from "./DetailPanel";
import { readOpen, saveOpen } from "./openState";
import { useDayDetail } from "./useDayDetail";

const SHEETS = { classic: ClassicSheet, bloc: BlocSheet, taoist: TaoistSheet, vajrayana: VajraSheet, yinyang: YinYangSheet, zen: ZenSheet };

export function App() {
  const skin = useSkin();
  const isBloc = skin.sheet === "bloc";
  const { selection, error: selectionError, select } = useSelection();
  const date = selection?.info.date ?? "";
  const { detail, error, isLoading, isRefreshing, refresh } = useDayDetail(date);
  const [isOpen, setOpen] = useState(() => readOpen(localStorage));
  const good = useGoodDays(date && !isOpen ? [monthKey(date)] : []);
  const observances = useObservanceSettings();

  if (!selection) {
    return (
      <WidgetFrame title="Tờ lịch" binding={isBloc}>
        <div className="flex flex-1 flex-col gap-2 p-3">
          {selectionError ? <ErrorNote message={selectionError} /> : <div className="skeleton flex-1" aria-label="Đang tải" />}
        </div>
      </WidgetFrame>
    );
  }

  const { info } = selection;
  const { year, month } = parts(date);
  const Sheet = SHEETS[skin.sheet];
  // Nút làm mới tải lại phần đang hiển thị.
  const reload = isOpen ? refresh : good.refresh;
  const isReloading = isOpen ? isRefreshing : good.isPending;

  return (
    <WidgetFrame title={`Tháng ${month} · ${year}`} binding={isBloc}>
      {/* Mép gáy lịch của theme Mặc định. */}
      {skin.id === "modern" && (
        <div className="flex h-3 shrink-0 items-center justify-around bg-band" aria-hidden>
          {Array.from({ length: 8 }, (_, i) => (
            <span key={i} className="size-1 rounded-full bg-paper" />
          ))}
        </div>
      )}
      <div className="min-h-0 flex-1 overflow-y-auto pb-3">
        <div className={isBloc ? undefined : "px-3"}>
          <Sheet info={{ ...info, observances: onSheet(info.observances, observances) }} onSelect={select} />
        </div>
        <div className="px-3">
        <div className="relative">
          <details
            open={isOpen}
            onToggle={(event) => {
              const open = event.currentTarget.open;
              setOpen(open);
              saveOpen(localStorage, open);
            }}
          >
            <FoldSummary className="mb-1 pr-8 font-serif text-title font-bold">
              <h2 className="m-0 inline text-title">Phong thủy</h2>
            </FoldSummary>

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
        <AgeDays date={date} today={selection.today} onSelect={select} />
        {!isOpen && <BestDays date={date} today={selection.today} days={[...good.days.values()]} state={good.state} error={good.error} onRetry={good.retry} onSelect={select} />}
        </div>
      </div>
    </WidgetFrame>
  );
}
