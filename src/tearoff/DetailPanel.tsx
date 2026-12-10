import { Check, Compass, X } from "lucide-react";
import type { ReactNode } from "react";
import type { DayDetail, Star } from "../shared/types";

function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex gap-2 border-b border-line py-1">
      <dt className="w-24 shrink-0 text-muted">{label}</dt>
      <dd className="m-0 flex-1">{children}</dd>
    </div>
  );
}

function ActivityList({ title, items, isGood }: { title: string; items: string[]; isGood: boolean }) {
  const Icon = isGood ? Check : X;
  return (
    <div className="rounded-lg bg-surface p-2">
      <h3 className={`m-0 flex items-center gap-1 text-[13px] font-bold ${isGood ? "text-green" : "text-red"}`}>
        <Icon size={14} aria-hidden /> {title}
      </h3>
      <p className="m-0 text-[11px] leading-4">{items.length ? items.join(" · ") : "Không có"}</p>
    </div>
  );
}

function Stars({ title, stars, color }: { title: string; stars: Star[]; color: string }) {
  return (
    <div>
      <h4 className={`m-0 mt-1 text-[11px] font-bold ${color}`}>{title}</h4>
      <ul className="m-0 list-none p-0 text-[11px] leading-4">
        {stars.map((star) => (
          <li key={star.name}>
            <b>{star.name}</b>: <span className="text-muted">{star.note}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

export function DetailPanel({ detail }: { detail: DayDetail }) {
  const isHoangDao = detail.dayKind.includes("Hoàng Đạo");
  return (
    <div className="flex flex-col gap-2">
      <div className="flex flex-col items-center gap-1 text-center">
        <span className={`rounded-full border px-3 py-0.5 font-bold ${isHoangDao ? "border-gold text-gold" : "border-ink text-ink"}`}>{detail.dayKind}</span>
        <p className="m-0 text-[11px] text-muted">{detail.verdict}</p>
      </div>
      <dl className="m-0">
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
        <Row label="Giờ hoàng đạo">
          <span className="text-gold">{detail.luckyHours}</span>
        </Row>
        <Row label="Xuất hành">
          <span className="flex items-start gap-1">
            <Compass size={14} className="mt-0.5 shrink-0 text-navy" aria-hidden />
            <span>
              Tài lộc: <b>{detail.wealthDirection}</b> · Hỷ thần (nhân duyên): <b>{detail.loveDirection}</b> · Tránh: {detail.badDirection}
            </span>
          </span>
        </Row>
        <Row label="Tuổi xung ngày">{detail.dayConflicts}</Row>
        <Row label="Tuổi xung tháng">{detail.monthConflicts}</Row>
      </dl>
      <ActivityList title="Nên làm" items={detail.shouldDo} isGood />
      <ActivityList title="Nên tránh" items={[...detail.avoid, ...detail.limit]} isGood={false} />
      <details>
        <summary className="cursor-pointer font-semibold">Điểm từng việc (thang 5)</summary>
        <ul className="m-0 list-none p-0 text-[11px] leading-5">
          {detail.activities.map((a) => (
            <li key={a.name} className="flex justify-between gap-2 border-b border-line">
              <span>{a.name}</span>
              <b className={a.score >= 2.5 ? "text-green" : "text-red"}>{a.score}</b>
            </li>
          ))}
        </ul>
      </details>
      <details>
        <summary className="cursor-pointer font-semibold">Sao tốt / sao xấu</summary>
        <Stars title="Sao tốt" stars={detail.goodStars} color="text-green" />
        <Stars title="Sao xấu" stars={detail.badStars} color="text-red" />
      </details>
      <p className="m-0 text-center text-[11px] text-muted">Nguồn: xemngay.com</p>
    </div>
  );
}
