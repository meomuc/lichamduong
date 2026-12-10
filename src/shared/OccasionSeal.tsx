import type { Occasion } from "./occasion";

/** Ấn chương vuông: chữ Hán trong khung đỏ, tên tiếng Việt bên dưới. */
export function OccasionSeal({ occasion }: { occasion: Occasion }) {
  return (
    <p className="m-0 flex flex-col items-end gap-0.5">
      <span aria-hidden lang="zh" className="flex size-[2.9em] items-center justify-center rounded-sm bg-band p-0.5 text-on-band">
        <span className="flex size-full items-center justify-center border border-on-band font-han text-title leading-none [writing-mode:vertical-rl]">{occasion.han}</span>
      </span>
      <span className="text-meta font-semibold whitespace-nowrap text-red">{occasion.label}</span>
    </p>
  );
}
