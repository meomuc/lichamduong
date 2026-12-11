import { tierOf } from "./goodDays";
import { GoodShape } from "./marks";
import { useSkin } from "./useSkin";

/** Hình đặc: ba hạng cao nhất; hình rỗng: các hạng còn lại. Hình theo theme. */
export function GoodMark({ rating, size = 10, className }: { rating: string; size?: number; className?: string }) {
  return <GoodShape shape={useSkin().marks.good} isTop={tierOf(rating) === "top"} size={size} className={className} />;
}
