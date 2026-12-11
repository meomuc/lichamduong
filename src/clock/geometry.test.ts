import { describe, expect, it } from "vitest";
import { HAND_PERIODS, handPhases, moonPath, point, refreshDelay, timeText } from "./geometry";

const noon = new Date(2026, 11, 11, 12, 0, 0, 0);

describe("clock geometry", () => {
  it("places points clockwise from the top of the dial", () => {
    expect(point(0, 100)).toEqual([160, 60]);
    expect(point(90, 100)).toEqual([260, 160]);
  });

  it("starts each hand animation where the hand is now", () => {
    const phases = handPhases(new Date(2026, 11, 11, 15, 20, 30, 500));
    expect(phases.second).toBe(30_500);
    expect(phases.minute).toBe(20 * 60_000 + 30_500);
    expect(phases.hour).toBe(3 * 3_600_000 + 20 * 60_000 + 30_500);
    expect(handPhases(noon)).toEqual({ hour: 0, minute: 0, second: 0 });
    expect(HAND_PERIODS).toEqual({ hour: 43_200_000, minute: 3_600_000, second: 60_000 });
  });

  it("writes the time with two digits", () => {
    expect(timeText(new Date(2026, 0, 1, 4, 5, 6))).toBe("04:05:06");
  });

  it("lights the right side of a waxing moon and the left of a waning one", () => {
    // Cờ quét của cung ngoài (1 = qua bên phải) và của đường ranh sáng tối.
    const sweeps = (age: number) => [...moonPath(age, 0, 0, 10).matchAll(/A[\d.]+ 10 0 0 ([01])/g)].map((m) => Number(m[1]));
    expect(sweeps(3)).toEqual([1, 0]);
    expect(sweeps(11)).toEqual([1, 1]);
    expect(sweeps(19)).toEqual([0, 0]);
    expect(sweeps(27)).toEqual([0, 1]);
  });

  it("asks again just after the next change, and never spins", () => {
    expect(refreshDelay(3000)).toBe(3_000_500);
    expect(refreshDelay(0)).toBe(1_000);
    expect(refreshDelay(Number.NaN)).toBe(60_000);
  });
});
