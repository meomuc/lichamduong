import { polar } from "../shared/polar";

/** Mặt đồng hồ vẽ trong khung 320×320. */
export const SIZE = 320;
export const CENTER = SIZE / 2;
const SYNODIC_MONTH = 29.530588853;
export const BRANCHES = ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"];
/** Chữ Hán của 12 chi, cùng thứ tự. */
export const BRANCHES_HAN = "子丑寅卯辰巳午未申酉戌亥";

const round = (value: number): number => Math.round(value * 100) / 100;

/** Điểm cách tâm mặt đồng hồ `radius`. */
export const point = (degrees: number, radius: number): [number, number] => polar(CENTER, degrees, radius);

export function arcPath(from: number, to: number, radius: number): string {
  const [x1, y1] = point(from, radius);
  const [x2, y2] = point(to, radius);
  return `M${x1} ${y1}A${radius} ${radius} 0 ${to - from > 180 ? 1 : 0} 1 ${x2} ${y2}`;
}

/** Thời gian quay một vòng của từng kim (ms). */
export const HAND_PERIODS = { hour: 43_200_000, minute: 3_600_000, second: 60_000 };
export type Hand = keyof typeof HAND_PERIODS;

/** Mặt Con giáp có 12 chi trên một vòng nên kim giờ quay một vòng một ngày để chỉ đúng canh. */
export const hourPeriod = (face: string): number => (face === "zodiac" ? 2 * HAND_PERIODS.hour : HAND_PERIODS.hour);

/** Mỗi kim đã đi được bao nhiêu ms trong vòng hiện tại. */
export function handPhases(now: Date, hourMs: number = HAND_PERIODS.hour): Record<Hand, number> {
  const sinceMidnight = ((now.getHours() * 60 + now.getMinutes()) * 60 + now.getSeconds()) * 1000 + now.getMilliseconds();
  return {
    hour: sinceMidnight % hourMs,
    minute: sinceMidnight % HAND_PERIODS.minute,
    second: sinceMidnight % HAND_PERIODS.second,
  };
}

/** 60 nhịp mỗi giây: mắt thấy trôi liền mà không phải vẽ theo tần số quét của màn hình. */
export const SECOND_EASING = "steps(3600, end)";

/** Góc kim giờ và phút, làm tròn nửa độ để chỉ vẽ lại khi mắt thấy được kim dời. */
export function handAngles(now: Date, hourMs: number = HAND_PERIODS.hour): { hour: number; minute: number } {
  const phases = handPhases(now, hourMs);
  const angle = (phase: number, period: number) => Math.floor((phase / period) * 720) / 2;
  return { hour: angle(phases.hour, hourMs), minute: angle(phases.minute, HAND_PERIODS.minute) };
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

/** Thứ tự 8 quái theo chiều kim đồng hồ từ đỉnh, đánh số Tiên Thiên (1 Càn … 8 Khôn). */
export const BAGUA_RINGS = {
  early: [1, 5, 6, 7, 8, 4, 3, 2],
  later: [3, 8, 2, 1, 6, 7, 4, 5],
};

/** Ba hào của một quái, từ dưới lên; cùng quy ước với `fengshui/hexagram.rs`. */
export function trigramLines(number: number): [boolean, boolean, boolean] {
  const bits = 8 - number;
  return [(bits & 4) !== 0, (bits & 2) !== 0, (bits & 1) !== 0];
}

/** Cung 45° mà kim giờ đang chỉ. */
export function pointedSector(now: Date): number {
  const degrees = ((now.getHours() % 12) * 60 + now.getMinutes()) / 2;
  return Math.round(degrees / 45) % 8;
}

/** Góc quay vòng 12 chi: một vòng mỗi 24 giờ, Tý ở đỉnh lúc nửa đêm. */
export function branchTurn(now: Date): number {
  return 0 - (now.getHours() + now.getMinutes() / 60) * 15;
}

/**
 * Góc vành Pháp luân: mỗi giây một nấc 3°, hết một vòng sau 120 giây. Đặt theo nấc
 * thay vì hoạt ảnh liên tục vì app vẽ bằng CPU (ADR 0004).
 */
export function wheelAngle(now: Date, moving: boolean): number {
  return moving ? (Math.floor(now.getTime() / 1000) % 120) * 3 : 0;
}
