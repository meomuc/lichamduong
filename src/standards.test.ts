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
