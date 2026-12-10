import { describe, expect, it } from "vitest";
import { readOpen, saveOpen } from "./openState";

function memory() {
  const values = new Map<string, string>();
  return { getItem: (key: string) => values.get(key) ?? null, setItem: (key: string, value: string) => void values.set(key, value) };
}

describe("feng shui section state", () => {
  it("starts open and remembers being collapsed", () => {
    const storage = memory();
    expect(readOpen(storage)).toBe(true);
    saveOpen(storage, false);
    expect(readOpen(storage)).toBe(false);
    saveOpen(storage, true);
    expect(readOpen(storage)).toBe(true);
  });

  it("remembers the age section on its own", () => {
    const storage = memory();
    saveOpen(storage, false, "age");
    expect([readOpen(storage, "age"), readOpen(storage, "bestDays")]).toEqual([false, true]);
  });

  it("remembers the good days list separately", () => {
    const storage = memory();
    saveOpen(storage, false, "bestDays");
    expect([readOpen(storage, "bestDays"), readOpen(storage)]).toEqual([false, true]);
  });
});
