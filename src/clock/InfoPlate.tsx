import { RotateCw } from "lucide-react";
import type { ClockInfo, Element } from "../shared/types";
import { HexagramLines } from "./Glyphs";

export const ELEMENT_NAMES: Record<Element, string> = { wood: "Mộc", fire: "Hỏa", earth: "Thổ", metal: "Kim", water: "Thủy" };

type Props = { info: ClockInfo | null; now: Date; error: string; onRetry: () => void };

function Details({ info, now }: { info: ClockInfo; now: Date }) {
  const { hour, hexagram, lunar, moon } = info;
  const weekday = now.toLocaleDateString("vi-VN", { weekday: "long" });
  return (
    <>
      <p className="m-0 flex items-baseline justify-between gap-2 text-title font-semibold">
        <span>
          Giờ {hour.canChi} · {hour.lucky ? "Hoàng Đạo" : "Hắc Đạo"}
        </span>
        <span className="text-meta text-(--clock-accent)" title={`Hành của giờ. Ngày: ${info.dayNapAm}`}>
          {ELEMENT_NAMES[hour.element]}
        </span>
      </p>
      <div className="my-1.5 flex items-center gap-3 border-y border-(--clock-line) py-1.5">
        <HexagramLines lines={hexagram.lines} movingLine={hexagram.movingLine} />
        <p className="m-0 min-w-0" title={`Quẻ ${hexagram.number}, lập theo Mai Hoa Dịch Số`}>
          <b className="block truncate font-serif text-day font-bold">{hexagram.name}</b>
          <span className="block truncate text-body text-(--clock-muted)">{hexagram.meaning}</span>
        </p>
      </div>
      <p className="m-0 text-meta text-(--clock-muted)">
        {weekday} {now.getDate()}/{now.getMonth() + 1} · Âm {lunar.day}/{lunar.month}
        {lunar.leap ? " nhuận" : ""} {info.yearCanChi} · Ngày {info.dayCanChi} · {info.solarTerm} · {moon.name}
      </p>
    </>
  );
}

/** Lớp thông tin bổ trợ dưới mặt đồng hồ. */
export function InfoPlate({ info, now, error, onRetry }: Props) {
  return (
    <section aria-label="Thông tin phong thủy" className="min-h-0 flex-1 overflow-hidden rounded-lg border border-(--clock-rim) bg-(--clock-dial) px-3 py-1.5 text-(--clock-ink) shadow-widget">
      {info ? (
        <Details info={info} now={now} />
      ) : error ? (
        <div role="alert" className="text-body">
          <p className="m-0 mb-2">Không tính được thông tin: {error}</p>
          <button type="button" onClick={onRetry} className="flex min-h-6 items-center gap-1 rounded-md border border-(--clock-rim) px-2">
            <RotateCw size={14} aria-hidden /> Thử lại
          </button>
        </div>
      ) : (
        <div aria-label="Đang tính" role="status" className="space-y-2 pt-1">
          {["w-3/4", "w-full", "w-2/3"].map((width) => (
            <div key={width} className={`h-4 rounded-sm bg-(--clock-line) ${width}`} />
          ))}
        </div>
      )}
    </section>
  );
}
