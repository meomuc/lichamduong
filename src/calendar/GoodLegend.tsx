import { RotateCw, Star } from "lucide-react";

type Props = { state: "loading" | "error" | "ready"; error: string; onRetry: () => void };

/** Chú giải dấu ngày tốt, kiêm trạng thái tải. */
export function GoodLegend({ state, error, onRetry }: Props) {
  if (state === "error") {
    return (
      <p role="alert" className="m-0 flex shrink-0 items-center justify-center gap-1 pt-1 text-meta text-muted" title={error}>
        Chưa tải được ngày tốt
        <button type="button" className="icon-btn" aria-label="Thử tải lại ngày tốt" title="Thử lại" onClick={onRetry}>
          <RotateCw size={12} />
        </button>
      </p>
    );
  }
  if (state === "loading") {
    return <p className="m-0 shrink-0 pt-1 text-center text-meta text-muted">Đang tải ngày tốt…</p>;
  }
  return (
    <p className="m-0 flex shrink-0 items-center justify-center gap-3 pt-1 text-meta text-muted" title="Theo xemngay.com">
      <span className="flex items-center gap-1">
        <Star size={10} className="text-gold" fill="currentColor" aria-hidden /> Ngày rất đẹp
      </span>
      <span className="flex items-center gap-1">
        <Star size={10} className="text-gold" strokeWidth={2.5} aria-hidden /> Ngày tốt
      </span>
    </p>
  );
}
