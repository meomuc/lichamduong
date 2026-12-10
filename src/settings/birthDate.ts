import { isoOf } from "../shared/dates";

const EARLIEST_BIRTH = "1900-01-01";

/**
 * Đọc "ngày/tháng/năm". Trả `YYYY-MM-DD`, hoặc `null` khi đang gõ dở, ngày không có thật,
 * trước 1900 hay sau hôm nay. Không dùng ô ngày của trình duyệt vì nó hiện tháng trước ngày.
 */
export function parseBirthDate(text: string, today: string): string | null {
  const match = /^(\d{1,2})\/(\d{1,2})\/(\d{4})$/.exec(text.trim());
  if (!match) return null;
  const [day, month, year] = match.slice(1).map(Number);
  const date = new Date(Date.UTC(year, month - 1, day));
  if (date.getUTCDate() !== day || date.getUTCMonth() !== month - 1) return null;
  const iso = isoOf(year, month, day);
  return iso >= EARLIEST_BIRTH && iso <= today ? iso : null;
}

export const formatBirthDate = (iso: string | null): string => (iso ? iso.split("-").reverse().join("/") : "");
