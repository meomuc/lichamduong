/** Ngày xấu theo kiêng kỵ dân gian, tính từ ngày âm nên không cần mạng. */

const TAM_NUONG = [3, 7, 13, 18, 22, 27];
const NGUYET_KY = [5, 14, 23];

export type BadDay = "Tam Nương" | "Nguyệt Kỵ";

export function badDayOf(lunarDay: number): BadDay | null {
  if (TAM_NUONG.includes(lunarDay)) return "Tam Nương";
  return NGUYET_KY.includes(lunarDay) ? "Nguyệt Kỵ" : null;
}
