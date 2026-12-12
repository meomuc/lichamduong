// Đếm và in kết quả kiểm tra chung cho các kịch bản e2e native.
export const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

let failed = 0;
export const failures = () => failed;
export function check(name, ok, extra = "") {
  if (!ok) failed += 1;
  console.log(`${ok ? "PASS" : "FAIL"} ${name} ${extra}`);
}
