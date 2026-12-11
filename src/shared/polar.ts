const round = (value: number): number => Math.round(value * 100) / 100;

/** Điểm cách `center` một khoảng `radius`, góc tính theo chiều kim đồng hồ từ đỉnh. */
export function polar(center: number, degrees: number, radius: number): [number, number] {
  const radians = (degrees * Math.PI) / 180;
  return [round(center + radius * Math.sin(radians)), round(center - radius * Math.cos(radians))];
}
