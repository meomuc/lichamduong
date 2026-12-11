/**
 * Bộ biểu tượng nét đơn của theme Thiền, khung 24×24. Độ dày nét tính bằng pixel
 * (`non-scaling-stroke`) nên phóng to vẫn mảnh. Trang trí thuần túy: ẩn với trình đọc màn hình.
 */
import type { ReactNode } from "react";

export type ZenIconProps = {
  size?: number | string;
  color?: string;
  strokeWidth?: number;
  className?: string;
  /** Tô đặc phần thân, cho hạng cao nhất. */
  filled?: boolean;
};

function Frame({ size = 16, color = "currentColor", strokeWidth = 1.25, className, filled, children }: ZenIconProps & { children: ReactNode }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      className={className}
      fill={filled ? color : "none"}
      stroke={color}
      strokeWidth={strokeWidth}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {children}
    </svg>
  );
}

const THIN = { vectorEffect: "non-scaling-stroke" } as const;

/** Tám hướng của nan hoa, bắt đầu từ đỉnh. */
const SPOKES = Array.from({ length: 8 }, (_, i) => i * 45);

/** Pháp luân tám nan. */
export function DharmaWheel(props: ZenIconProps) {
  return (
    <Frame {...props} filled={false}>
      <circle {...THIN} cx="12" cy="12" r="9" />
      <circle {...THIN} cx="12" cy="12" r="2.4" />
      {SPOKES.map((angle) => (
        <line key={angle} {...THIN} x1="12" y1="9.6" x2="12" y2="1" transform={`rotate(${angle} 12 12)`} />
      ))}
    </Frame>
  );
}

/** Hoa sen nở: cánh giữa, hai cánh bên và hai cánh ngoài. */
export function Lotus(props: ZenIconProps) {
  return (
    <Frame {...props}>
      <path {...THIN} d="M12 4C14.8 7 15.8 10 15 13C14.4 15.4 13.3 17 12 18C10.7 17 9.6 15.4 9 13C8.2 10 9.2 7 12 4Z" />
      <path {...THIN} d="M9 13C7.2 10.6 5.6 9.6 4 9.4C4 14 6.8 17.6 12 18" />
      <path {...THIN} d="M15 13C16.8 10.6 18.4 9.6 20 9.4C20 14 17.2 17.6 12 18" />
      <path {...THIN} d="M5.4 14.4C4.2 14.1 3.1 14.2 2 14.6C3.6 18 7 19.6 12 18C17 19.6 20.4 18 22 14.6C20.9 14.2 19.8 14.1 18.6 14.4" />
    </Frame>
  );
}

/** Búp sen trên cuống. */
export function LotusBud(props: ZenIconProps) {
  return (
    <Frame {...props}>
      <path {...THIN} d="M12 2.5C16 6.5 17.5 10 16.4 12.8C15.6 14.8 14 16 12 16C10 16 8.4 14.8 7.6 12.8C6.5 10 8 6.5 12 2.5Z" />
      <path {...THIN} d="M12 16V22M7.6 12.8C8.6 14.2 10 15.4 12 16C14 15.4 15.4 14.2 16.4 12.8" />
    </Frame>
  );
}

/** Nút thắt vô tận, giản lược thành hai vòng đan chéo. */
export function EndlessKnot(props: ZenIconProps) {
  return (
    <Frame {...props} filled={false}>
      <g transform="rotate(45 12 12)">
        <rect {...THIN} x="3.5" y="8" width="17" height="8" rx="2" />
        <rect {...THIN} x="8" y="3.5" width="8" height="17" rx="2" />
        <rect {...THIN} x="10.7" y="10.7" width="2.6" height="2.6" />
      </g>
    </Frame>
  );
}

/** Ensō: vòng tròn một nét cọ, để hở. */
export function Enso(props: ZenIconProps) {
  return (
    <Frame {...props} filled={false}>
      <path {...THIN} d="M16.5 3.8C20.4 6 22.5 10 21.6 14.4C20.6 19 16.4 21.8 11.6 21.5C6.4 21.2 2.6 17.2 2.5 12.2C2.4 7 6.6 2.8 11.8 2.6" />
      <path {...THIN} d="M11.8 2.6C12.8 2.5 13.6 2.6 14.4 2.9" opacity="0.5" />
    </Frame>
  );
}

/** Lá bồ-đề: hình tim, đuôi lá kéo dài. */
export function BodhiLeaf(props: ZenIconProps) {
  return (
    <Frame {...props}>
      <path {...THIN} d="M12 7C13.6 4 17.2 3 19.4 5C22 7.6 21 12 17.6 14.4C14.8 16.4 12.6 18 12 23C11.4 18 9.2 16.4 6.4 14.4C3 12 2 7.6 4.6 5C6.8 3 10.4 4 12 7Z" />
      <path {...THIN} d="M12 2V17" fill="none" />
    </Frame>
  );
}

/** Chuông chùa nhỏ. */
export function TempleBell(props: ZenIconProps) {
  return (
    <Frame {...props}>
      <path {...THIN} d="M6.5 17C7.5 14 6.8 11.5 7.8 9C8.6 7 10 6 12 6C14 6 15.4 7 16.2 9C17.2 11.5 16.5 14 17.5 17Z" />
      <path {...THIN} d="M4.5 17H19.5M12 6V3M10.4 20.5C11.2 21.4 12.8 21.4 13.6 20.5" />
    </Frame>
  );
}
