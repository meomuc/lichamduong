import type { ReactNode } from "react";
import { SectionShape } from "./marks";
import { useSkin } from "./useSkin";

/** Dòng tiêu đề của mục gập được: dấu thu gọn theo theme thay cho tam giác của trình duyệt. */
export function FoldSummary({ children, className = "" }: { children: ReactNode; className?: string }) {
  return (
    <summary className={`fold-summary flex items-center gap-1.5 ${className}`}>
      <SectionShape shape={useSkin().marks.section} isFold />
      {children}
    </summary>
  );
}
