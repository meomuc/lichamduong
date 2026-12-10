import { RotateCw, Star, X } from "lucide-react";

type Props = { state: "loading" | "error" | "ready"; error: string; onRetry: () => void };

/** Dấu ngày xấu tính trên máy nên luôn có, kể cả khi mất mạng. */
function BadKey() {
  return (
    <span className="flex items-center gap-1" title="Tam Nương, Nguyệt Kỵ">
      <X size={10} className="text-red" strokeWidth={3} aria-hidden /> Ngày xấu
    </span>
  );
}

/** Chú giải dấu ngày tốt, xấu, kiêm trạng thái tải. */
export function GoodLegend({ state, error, onRetry }: Props) {
  if (state === "error") {
    return (
      <p role="alert" className="m-0 flex shrink-0 items-center justify-center gap-1 pt-1 text-meta text-muted" title={error}>
        <BadKey />
        <span>· Chưa tải được ngày tốt</span>
        <button type="button" className="icon-btn" aria-label="Thử tải lại ngày tốt" title="Thử lại" onClick={onRetry}>
          <RotateCw size={12} />
        </button>
      </p>
    );
  }
  if (state === "loading") {
    return (
      <p className="m-0 flex shrink-0 items-center justify-center gap-3 pt-1 text-meta text-muted">
        <BadKey /> Đang tải ngày tốt…
      </p>
    );
  }
  return (
    <p className="m-0 flex shrink-0 items-center justify-center gap-3 pt-1 text-meta text-muted" title="Theo xemngay.com">
      <span className="flex items-center gap-1">
        <Star size={10} className="text-gold" fill="currentColor" aria-hidden /> Ngày rất đẹp
      </span>
      <span className="flex items-center gap-1">
        <Star size={10} className="text-gold" strokeWidth={2.5} aria-hidden /> Ngày tốt
      </span>
      <BadKey />
    </p>
  );
}
