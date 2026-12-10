/** Chữ cho tờ lịch Đạo Giáo. */

const CHI = ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"];
const CHI_HAN = "子丑寅卯辰巳午未申酉戌亥";

export type LuckyHour = { name: string; han: string; range: string };

/** Tách chuỗi dạng `Tý (23-1)` của Rust. */
export function luckyHour(text: string): LuckyHour {
  const match = text.match(/^(\S+) \((\d+)-(\d+)\)$/);
  if (!match) return { name: text, han: "", range: "" };
  const [, name, from, to] = match;
  return { name, han: CHI_HAN.charAt(CHI.indexOf(name)), range: `${from}–${to}h` };
}
