import type { ReactNode } from "react";
import { FoldSummary } from "../shared/FoldSummary";
import { BadShape, GoodShape } from "../shared/marks";
import type { DayDetail, Star } from "../shared/types";
import { useSkin } from "../shared/useSkin";

function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex gap-2 border-t border-line py-1">
      <dt className="w-20 shrink-0 text-muted">{label}</dt>
      <dd className="m-0 min-w-0 flex-1">{children}</dd>
    </div>
  );
}

function ActivityList({ title, items, isGood }: { title: string; items: string[]; isGood: boolean }) {
  const marks = useSkin().marks;
  return (
    <div>
      <h3 className={`m-0 flex items-center gap-1.5 font-serif text-body font-bold ${isGood ? "text-green" : "text-red"}`}>
        {/* Cùng dấu với ngày tốt, ngày xấu trên lịch. */}
        {isGood ? <GoodShape shape={marks.good} isTop size={12} /> : <BadShape shape={marks.bad} size={12} />} {title}
      </h3>
      <p className="m-0 text-meta">{items.length ? items.join(" · ") : "Không có"}</p>
    </div>
  );
}

function Stars({ title, stars, color }: { title: string; stars: Star[]; color: string }) {
  return (
    <div>
      <h4 className={`m-0 pt-1 text-meta font-bold ${color}`}>{title}</h4>
      <ul className="m-0 list-none p-0 text-meta">
        {stars.map((star) => (
          <li key={star.name}>
            <b>{star.name}</b>: <span className="text-muted">{star.note}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

/** Thứ tự theo nhu cầu liếc nhanh: đánh giá ngày, việc nên làm/tránh, giờ tốt, rồi chi tiết. */
export function DetailPanel({ detail }: { detail: DayDetail }) {
  const isHoangDao = detail.dayKind.includes("Hoàng Đạo");
  return (
    <div className="flex flex-col gap-2">
      <div>
        <p className={`m-0 font-bold ${isHoangDao ? "text-gold" : "text-ink"}`}>{detail.dayKind}</p>
        <p className="m-0 text-meta text-muted">{detail.verdict}</p>
      </div>
      <ActivityList title="Nên làm" items={detail.shouldDo} isGood />
      <ActivityList title="Nên tránh" items={[...detail.avoid, ...detail.limit]} isGood={false} />
      <dl className="m-0">
        <Row label="Giờ tốt">
          <span className="text-gold">{detail.luckyHours}</span>
        </Row>
        <Row label="Xuất hành">
          Tài lộc <b>{detail.wealthDirection}</b> · Hỷ thần (nhân duyên) <b>{detail.loveDirection}</b> · Tránh {detail.badDirection}
        </Row>
        <Row label="Xung ngày">{detail.dayConflicts}</Row>
        <Row label="Xung tháng">{detail.monthConflicts}</Row>
        <Row label="Trực">
          <span title={detail.dutyNote}>{detail.duty}</span>
        </Row>
        <Row label="Nạp âm">{detail.napAm}</Row>
        <Row label="Tiết khí">
          {detail.solarTerm} ({detail.season})
        </Row>
        <Row label="Sao">
          {detail.mansion} · hành {detail.mansionElement} · {detail.mansionAnimal}
        </Row>
      </dl>
      <details>
        <FoldSummary className="font-semibold">Điểm từng việc (thang 5)</FoldSummary>
        <ul className="m-0 list-none p-0 text-meta">
          {detail.activities.map((a) => (
            <li key={a.name} className="flex justify-between gap-2 border-t border-line py-0.5">
              <span>{a.name}</span>
              <b className={a.score >= 2.5 ? "text-green" : "text-red"}>{a.score}</b>
            </li>
          ))}
        </ul>
      </details>
      <details>
        <FoldSummary className="font-semibold">Sao tốt / sao xấu</FoldSummary>
        <Stars title="Sao tốt" stars={detail.goodStars} color="text-green" />
        <Stars title="Sao xấu" stars={detail.badStars} color="text-red" />
      </details>
      <p className="m-0 text-center text-meta text-muted">Nguồn: xemngay.com</p>
    </div>
  );
}
