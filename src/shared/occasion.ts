/** Những ngày được đóng ấn: Rằm, Mùng 1 và ngày bắt đầu tiết khí. */

export const TERMS_HAN: Record<string, string> = {
  "Xuân Phân": "春分", "Thanh Minh": "清明", "Cốc Vũ": "穀雨", "Lập Hạ": "立夏", "Tiểu Mãn": "小滿", "Mang Chủng": "芒種",
  "Hạ Chí": "夏至", "Tiểu Thử": "小暑", "Đại Thử": "大暑", "Lập Thu": "立秋", "Xử Thử": "處暑", "Bạch Lộ": "白露",
  "Thu Phân": "秋分", "Hàn Lộ": "寒露", "Sương Giáng": "霜降", "Lập Đông": "立冬", "Tiểu Tuyết": "小雪", "Đại Tuyết": "大雪",
  "Đông Chí": "冬至", "Tiểu Hàn": "小寒", "Đại Hàn": "大寒", "Lập Xuân": "立春", "Vũ Thủy": "雨水", "Kinh Trập": "驚蟄",
};

export type Occasion = { han: string; label: string };

/** `termStart` là tên tiết khí nếu ngày này mở đầu tiết. */
export function occasionOf(lunarDay: number, termStart: string | null): Occasion | null {
  if (lunarDay === 15) return { han: "望", label: "Ngày Rằm" };
  if (lunarDay === 1) return { han: "朔", label: "Mùng 1" };
  return termStart ? { han: TERMS_HAN[termStart] ?? "節", label: `Tiết ${termStart}` } : null;
}
