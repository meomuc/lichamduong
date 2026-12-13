// Đếm và in kết quả kiểm tra chung cho các kịch bản e2e native.
export const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

let failed = 0;
export const failures = () => failed;
export function check(name, ok, extra = "") {
  if (!ok) failed += 1;
  console.log(`${ok ? "PASS" : "FAIL"} ${name} ${extra}`);
}

// Ngày tháng tính theo lúc chạy, viết đúng như app hiện: không kịch bản nào ghi cứng "hôm nay".
const WEEKDAYS = ["Chủ Nhật", "Thứ Hai", "Thứ Ba", "Thứ Tư", "Thứ Năm", "Thứ Sáu", "Thứ Bảy"];
export const two = (n) => String(n).padStart(2, "0");
export const addDays = (date, days) => new Date(date.getFullYear(), date.getMonth(), date.getDate() + days);
export const dayMonth = (date) => `${two(date.getDate())}/${two(date.getMonth() + 1)}`;
export const dayLabel = (date) => `${WEEKDAYS[date.getDay()]}, ${dayMonth(date)}/${date.getFullYear()}`;
