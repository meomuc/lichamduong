/** Chữ cho tờ lịch Âm Dương. */
import { BRANCHES } from "../clock/geometry";

/** Chi của ngày (chỉ số trong `BRANCHES`) và chi xung với nó, cách nhau nửa vòng. */
export function zodiac(canChi: string): { day: number; clash: number } | null {
  const day = BRANCHES.indexOf(canChi.split(" ")[1] ?? "");
  return day < 0 ? null : { day, clash: (day + 6) % 12 };
}
