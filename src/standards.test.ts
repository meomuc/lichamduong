// Quy tắc máy kiểm được, xem CODING_STANDARDS.md.
import { describe, expect, it } from "vitest";

const sources = import.meta.glob("./**/*.tsx", { query: "?raw", import: "default", eager: true }) as Record<string, string>;
const usesNativeDate = (code: string): boolean => /type=\{?["']date["']/.test(code);

describe("source rules", () => {
  it("takes dates as day/month/year, never through the browser's date box", () => {
    expect(usesNativeDate('<input type="date" />')).toBe(true);
    expect(Object.keys(sources).length).toBeGreaterThan(10);
    expect(Object.entries(sources).filter(([, code]) => usesNativeDate(code)).map(([file]) => file)).toEqual([]);
  });
});

// ADR 0004: app vẽ bằng CPU, nên chuyển động lặp phải nhỏ và được liệt kê ở đây.
const motion = import.meta.glob(["./**/*.{ts,tsx,css,svg}", "!./**/*.test.{ts,tsx}"], {
  query: "?raw",
  import: "default",
  eager: true,
}) as Record<string, string>;

const ALLOWED_MOTION = [
  "./clock/Hands.tsx", // kim giây, lớp chỉ rộng bằng cây kim
  "./tearoff/App.tsx", // vòng xoay nhỏ, chỉ quay khi đang tải
];
const keepsMoving = (code: string): boolean =>
  /\.animate\(|\banimate-(spin|ping|pulse|bounce)\b|\binfinite\b|repeatCount=["']indefinite/.test(code);

describe("motion rules", () => {
  it("lets nothing repaint continuously outside the listed places", () => {
    expect(["a.animate(x)", 'class="animate-pulse"', "animation: x 1s infinite", '<animate repeatCount="indefinite"/>'].map(keepsMoving)).toEqual([true, true, true, true]);
    expect(keepsMoving("animation: alarm-pulse 1s ease-out 3;")).toBe(false);
    expect(motion["./shared/styles.css"]).toContain("@keyframes");
    const moving = Object.entries(motion).filter(([, code]) => keepsMoving(code)).map(([file]) => file);
    expect(moving.sort()).toEqual(ALLOWED_MOTION);
  });
});
