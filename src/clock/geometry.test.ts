import { describe, expect, it } from "vitest";
import { BAGUA_RINGS, branchTurn, HAND_PERIODS, handAngles, handPhases, SECOND_EASING, hourPeriod, moonPath, point, pointedSector, refreshDelay, timeText, trigramLines, wheelAngle } from "./geometry";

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

  it.each([0, 2, 8, 12, 15, 22, 23.5])("points the zodiac face's hour hand at the double hour at %sh", (hours) => {
    const now = new Date(2026, 11, 11, Math.floor(hours), (hours % 1) * 60);
    const period = hourPeriod("zodiac");
    const angle = (handPhases(now, period).hour / period) * 360;
    // Canh Tý bắt đầu lúc 23 giờ, mỗi canh hai giờ, mỗi chi một cung 30°.
    expect(Math.round(angle / 30) % 12).toBe(Math.floor((now.getHours() + 1) / 2) % 12);
  });

  it("keeps the twelve-hour dial on every other face", () => {
    expect([hourPeriod("minimal"), hourPeriod("luopan")]).toEqual([HAND_PERIODS.hour, HAND_PERIODS.hour]);
  });

  it("sets the hour and minute hands in half-degree steps, so they repaint only when they visibly move", () => {
    expect(handAngles(new Date(2026, 11, 11, 15, 20, 30))).toEqual({ hour: 100, minute: 123 });
    expect(handAngles(new Date(2026, 11, 11, 8, 0, 0), hourPeriod("zodiac"))).toEqual({ hour: 120, minute: 0 });
  });

  it("moves the second hand sixty times a second: smooth to the eye, not once per screen refresh", () => {
    expect(SECOND_EASING).toBe("steps(3600, end)");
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

  it("draws trigrams from the bottom line up", () => {
    expect(trigramLines(1)).toEqual([true, true, true]);
    expect(trigramLines(4)).toEqual([true, false, false]);
    expect(trigramLines(8)).toEqual([false, false, false]);
  });

  it("orders the eight trigrams for both arrangements", () => {
    for (const ring of Object.values(BAGUA_RINGS)) expect([...ring].sort()).toEqual([1, 2, 3, 4, 5, 6, 7, 8]);
    // Tiên Thiên: hai quái đối diện bù nhau (Càn–Khôn, Ly–Khảm…).
    for (let i = 0; i < 4; i++) expect(BAGUA_RINGS.early[i] + BAGUA_RINGS.early[i + 4]).toBe(9);
    // Hậu Thiên: Ly ở trên, Khảm ở dưới.
    expect([BAGUA_RINGS.later[0], BAGUA_RINGS.later[4]]).toEqual([3, 6]);
  });

  it("points at the sector under the hour hand", () => {
    expect(pointedSector(new Date(2026, 0, 1, 0, 0))).toBe(0);
    expect(pointedSector(new Date(2026, 0, 1, 22, 10))).toBe(7);
    expect(pointedSector(new Date(2026, 0, 1, 3, 0))).toBe(2);
  });

  it("turns the branch ring so the current double hour is on top", () => {
    // Chi thứ i vẽ ở góc i×30°; lúc 10h, Tỵ (150°) phải về đỉnh.
    expect(150 + branchTurn(new Date(2026, 0, 1, 10, 0))).toBe(0);
    expect(branchTurn(new Date(2026, 0, 1, 12, 30))).toBe(-187.5);
  });
});

describe("the dharma wheel", () => {
  it("advances three degrees each second, a turn in two minutes", () => {
    const at = (second: number) => wheelAngle(new Date(2026, 11, 11, 9, 0, second, 400), true);
    expect(at(1) - at(0)).toBe(3);
    expect(wheelAngle(new Date(2026, 11, 11, 9, 2, 0), true)).toBe(at(0));
  });

  it("rests when it should not move", () => {
    expect(wheelAngle(new Date(2026, 11, 11, 9, 0, 37), false)).toBe(0);
  });
});
