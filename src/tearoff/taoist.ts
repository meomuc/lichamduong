/** Chữ cho tờ lịch Đạo Giáo. */
import { BRANCHES, BRANCHES_HAN } from "../clock/geometry";


export type LuckyHour = { name: string; han: string; range: string };

/** Tách chuỗi dạng `Tý (23-1)` của Rust. */
export function luckyHour(text: string): LuckyHour {
  const match = text.match(/^(\S+) \((\d+)-(\d+)\)$/);
  if (!match) return { name: text, han: "", range: "" };
  const [, name, from, to] = match;
  return { name, han: BRANCHES_HAN.charAt(BRANCHES.indexOf(name)), range: `${from}–${to}h` };
}
