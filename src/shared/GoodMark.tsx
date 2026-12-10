import { Star } from "lucide-react";
import { tierOf } from "./goodDays";

/** Sao đặc: ba hạng cao nhất; sao rỗng: các hạng còn lại. Phân biệt bằng hình. */
export function GoodMark({ rating, size = 10, className }: { rating: string; size?: number; className?: string }) {
  return <Star size={size} className={className} fill={tierOf(rating) === "top" ? "currentColor" : "none"} strokeWidth={2.5} aria-hidden />;
}
