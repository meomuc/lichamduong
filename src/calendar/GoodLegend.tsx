import { RotateCw } from "lucide-react";
import { BadShape, GoodShape } from "../shared/marks";
import { useSkin } from "../shared/useSkin";

type Props = { state: "loading" | "error" | "ready"; error: string; onRetry: () => void };

/** Dấu ngày xấu tính trên máy nên luôn có, kể cả khi mất mạng. */
function BadKey() {
  const marks = useSkin().marks;
  return (
    <span className="flex items-center gap-1" title="Tam Nương, Nguyệt Kỵ">
      <BadShape shape={marks.bad} size={10} className="text-red" /> Ngày xấu
    </span>
  );
}

/** Chú giải dấu ngày tốt, xấu, kiêm trạng thái tải. */
export function GoodLegend({ state, error, onRetry }: Props) {
  const marks = useSkin().marks;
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
        <GoodShape shape={marks.good} isTop className="text-gold" /> Ngày rất đẹp
      </span>
      <span className="flex items-center gap-1">
        <GoodShape shape={marks.good} isTop={false} className="text-gold" /> Ngày tốt
      </span>
      <BadKey />
    </p>
  );
}
