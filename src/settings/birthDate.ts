export const EARLIEST_BIRTH = "1900-01-01";

/** Ô ngày phát cả giá trị đang gõ dở (năm 0001, 0198...): chỉ lưu ngày đã hợp lệ. */
export const isBirthDate = (value: string, today: string): boolean =>
  /^\d{4}-\d{2}-\d{2}$/.test(value) && value >= EARLIEST_BIRTH && value <= today;
