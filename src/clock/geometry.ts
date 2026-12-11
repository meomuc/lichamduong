/** Mặt đồng hồ vẽ trong khung 320×320. */
export const SIZE = 320;
export const CENTER = SIZE / 2;
const SYNODIC_MONTH = 29.530588853;
export const BRANCHES = ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"];

const round = (value: number): number => Math.round(value * 100) / 100;

/** Điểm cách tâm `radius`, góc tính theo chiều kim đồng hồ từ đỉnh. */
export function point(degrees: number, radius: number): [number, number] {
  const radians = (degrees * Math.PI) / 180;
  return [round(CENTER + radius * Math.sin(radians)), round(CENTER - radius * Math.cos(radians))];
}

export function arcPath(from: number, to: number, radius: number): string {
  const [x1, y1] = point(from, radius);
  const [x2, y2] = point(to, radius);
  return `M${x1} ${y1}A${radius} ${radius} 0 ${to - from > 180 ? 1 : 0} 1 ${x2} ${y2}`;
}

/** Thời gian quay một vòng của từng kim (ms). */
export const HAND_PERIODS = { hour: 43_200_000, minute: 3_600_000, second: 60_000 };
export type Hand = keyof typeof HAND_PERIODS;

/** Mỗi kim đã đi được bao nhiêu ms trong vòng hiện tại. */
export function handPhases(now: Date): Record<Hand, number> {
  const sinceMidnight = ((now.getHours() * 60 + now.getMinutes()) * 60 + now.getSeconds()) * 1000 + now.getMilliseconds();
  return {
    hour: sinceMidnight % HAND_PERIODS.hour,
    minute: sinceMidnight % HAND_PERIODS.minute,
    second: sinceMidnight % HAND_PERIODS.second,
  };
}

export function timeText(now: Date): string {
  return [now.getHours(), now.getMinutes(), now.getSeconds()].map((part) => String(part).padStart(2, "0")).join(":");
}

/** Phần sáng của Mặt Trăng; `age` là số ngày từ đầu tháng âm. */
export function moonPath(age: number, x: number, y: number, radius: number): string {
  const angle = (2 * Math.PI * age) / SYNODIC_MONTH;
  const waxing = age < SYNODIC_MONTH / 2;
  const isCrescent = Math.cos(angle) > 0;
  const outer = waxing ? 1 : 0;
  // Đường ranh phồng về cùng phía sáng khi trăng khuyết mỏng, ngược lại khi gần tròn.
  const edge = isCrescent === waxing ? 0 : 1;
  const width = round(radius * Math.abs(Math.cos(angle)));
  return `M${x} ${y - radius}A${radius} ${radius} 0 0 ${outer} ${x} ${y + radius}A${width} ${radius} 0 0 ${edge} ${x} ${y - radius}Z`;
}

/** Chờ tới ngay sau mốc đổi dữ liệu kế tiếp. */
export function refreshDelay(seconds: number): number {
  if (!Number.isFinite(seconds)) return 60_000;
  return seconds > 0 ? seconds * 1000 + 500 : 1000;
}
